//! Zweck:    Update-Dienst: sucht neue Versionen in den GitHub-Releases, lädt Paket und Prüfsumme,
//!           prüft, entpackt und tauscht die Programmdateien aus.
//! Hardware: Windows-PC
//! Autor:    Johann Gerner
//!
//! Ein Release braucht zwei Dateien (siehe tools/Release-Paket.ps1):
//!   gnss-vermessung-v1.2.3-win-x64.zip  und  gnss-vermessung-v1.2.3-win-x64.zip.sha256
//! Die Prüfsumme erkennt beschädigte Downloads, ersetzt aber keine Signatur.
//!
//! Windows erlaubt das Umbenennen einer laufenden EXE. Die alten Dateien wandern deshalb in den
//! Unterordner `_vorherige_Version`, die neuen werden an ihre Stelle kopiert, dann Neustart.

use crate::version;
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub const API_URL: &str = "https://api.github.com/repos/Jgerner01/gnss-vermessung/releases/latest";
/// Programmdatei, die im Paket vorhanden sein muss
pub const GUI_EXE: &str = "gnss-gui.exe";
pub const BACKUP_DIR: &str = "_vorherige_Version";
const MAX_SIZE: u64 = 300 * 1024 * 1024;
const SEARCH_TIMEOUT: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const CHECKSUM_LENGTH: usize = 64;
const BUFFER: usize = 64 * 1024;

/// Eine gefundene neuere Version.
#[derive(Debug, Clone, PartialEq)]
pub struct Info {
    pub tag: String,
    pub notes: String,
    pub zip_url: String,
    pub checksum_url: String,
    pub size: u64,
}

/// Version „1.2.3“ oder „v1.2.3“ als vergleichbare Zahlen.
pub fn parse_version(text: &str) -> Option<[u64; 3]> {
    let parts: Vec<u64> = text
        .trim()
        .trim_start_matches('v')
        .split('.')
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}

pub fn package_name(tag: &str) -> String {
    format!("{}-{tag}-win-x64.zip", crate::config::APP_NAME)
}

/// Nur https-Adressen auf github.com ohne Benutzerangabe und Port.
fn is_github_url(url: &str) -> bool {
    url.strip_prefix("https://")
        .is_some_and(|r| r.split(['/', '?', '#']).next() == Some("github.com"))
}

/// Wertet die Antwort aus; `None`, wenn nichts Neueres oder kein vollständiges Paket vorliegt.
pub fn read_release(json: &str, current: &str) -> Result<Option<Info>> {
    let root: serde_json::Value = serde_json::from_str(json).context("ungültige Antwort")?;
    if root["draft"].as_bool() == Some(true) || root["prerelease"].as_bool() == Some(true) {
        return Ok(None);
    }
    let tag = root["tag_name"]
        .as_str()
        .context("ungültige Antwort: tag_name fehlt")?
        .to_string();
    let current = parse_version(current).context("eigene Version nicht lesbar")?;
    if parse_version(&tag).is_none_or(|v| v <= current) {
        return Ok(None);
    }
    let zip = package_name(&tag);
    let assets = root["assets"]
        .as_array()
        .context("ungültige Antwort: assets fehlt")?;
    let find = |name: &str| assets.iter().find(|a| a["name"].as_str() == Some(name));
    let (Some(package), Some(checksum)) = (find(&zip), find(&format!("{zip}.sha256"))) else {
        return Ok(None);
    };
    let url = |a: &serde_json::Value| a["browser_download_url"].as_str().unwrap_or("").to_string();
    let info = Info {
        notes: root["body"].as_str().unwrap_or("").to_string(),
        zip_url: url(package),
        checksum_url: url(checksum),
        size: package["size"].as_u64().unwrap_or(0),
        tag,
    };
    let safe = is_github_url(&info.zip_url) && is_github_url(&info.checksum_url);
    Ok((safe && info.size > 0 && info.size <= MAX_SIZE).then_some(info))
}

fn agent(timeout: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(timeout)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .http_status_as_error(false)
        .user_agent(format!("{}/{}", crate::config::APP_NAME, version::VERSION))
        .build()
        .into()
}

fn get(agent: &ureq::Agent, url: &str) -> Result<ureq::http::Response<ureq::Body>> {
    let response = agent.get(url).call().context("Verbindung fehlgeschlagen")?;
    if !response.status().is_success() {
        bail!(
            "Der Server antwortete mit Status {}.",
            response.status().as_u16()
        );
    }
    Ok(response)
}

/// Sucht auf GitHub nach einer neueren Version; ohne Release ergibt sich `None`.
pub fn search(current: &str) -> Result<Option<Info>> {
    let mut response = agent(Some(SEARCH_TIMEOUT))
        .get(API_URL)
        .call()
        .context("Verbindung fehlgeschlagen")?;
    match response.status().as_u16() {
        404 => Ok(None),
        200..300 => read_release(
            &response
                .body_mut()
                .read_to_string()
                .context("Antwort nicht lesbar")?,
            current,
        ),
        s => bail!("GitHub antwortete mit Status {s}."),
    }
}

/// Ordner für heruntergeladene Updates.
pub fn download_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(crate::config::APP_NAME)
        .join("update")
}

pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect()
}

/// Lädt und prüft das Paket und liefert den entpackten Ordner. `progress` in Prozent.
pub fn download(info: &Info, dir: &Path, progress: &AtomicU64) -> Result<PathBuf> {
    let agent = agent(None);
    let text = get(&agent, &info.checksum_url)?
        .body_mut()
        .read_to_string()
        .context("Prüfsumme nicht lesbar")?;
    let expected = text.split_whitespace().next().unwrap_or("").to_string();
    if expected.len() != CHECKSUM_LENGTH {
        bail!("Die Prüfsummendatei des Updates ist ungültig.");
    }
    let mut source = get(&agent, &info.zip_url)?.into_body().into_reader();
    let mut data = Vec::new();
    let mut buffer = vec![0u8; BUFFER];
    loop {
        let n = source.read(&mut buffer).context("Download unterbrochen")?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..n]);
        if data.len() as u64 > info.size {
            bail!("Das Update ist größer als angekündigt.");
        }
        progress.store(data.len() as u64 * 100 / info.size, Ordering::Relaxed);
    }
    if data.len() as u64 != info.size {
        bail!("Das Update wurde nicht vollständig geladen.");
    }
    if !sha256_hex(&data).eq_ignore_ascii_case(&expected) {
        bail!("Die Prüfsumme des Updates stimmt nicht.");
    }
    let target = dir.join(&info.tag);
    if target.exists() {
        fs::remove_dir_all(&target).context("alter Update-Ordner nicht löschbar")?;
    }
    unpack(&data, &target)?;
    Ok(target)
}

/// Entpackt das Paket; Pfade außerhalb des Zielordners werden abgelehnt.
fn unpack(data: &[u8], target: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data))
        .context("Das Update-Paket ist ungültig.")?;
    fs::create_dir_all(target)?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .context("Das Update-Paket ist ungültig.")?;
        let Some(relative) = entry.enclosed_name() else {
            bail!("Das Update-Paket enthält einen unzulässigen Pfad.");
        };
        let path = target.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&path)?;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::File::create(&path)?;
        std::io::copy(&mut entry, &mut file)?;
        file.flush()?;
    }
    if !target.join(GUI_EXE).is_file() {
        bail!("Das Update enthält keine Programmdatei.");
    }
    Ok(())
}

/// Austauschbar sind nur ausgelieferte Programme, keine Entwicklungsbuilds im Zielordner von cargo.
pub fn is_installed(exe: &Path) -> bool {
    exe.file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case(GUI_EXE))
        && exe
            .parent()
            .is_some_and(|d| !d.join(".cargo-lock").exists())
}

/// Ersetzt die Dateien im Zielordner durch die des Pakets (nur oberste Ebene).
/// Bei einem Fehler wird der vorherige Stand wiederhergestellt.
pub fn apply(source: &Path, target: &Path) -> Result<()> {
    if !source.join(GUI_EXE).is_file() {
        bail!("Das Update enthält keine Programmdatei.");
    }
    let backup = target.join(BACKUP_DIR);
    if backup.exists() {
        fs::remove_dir_all(&backup)
            .context("alte Sicherung nicht löschbar (läuft die alte Version noch?)")?;
    }
    fs::create_dir_all(&backup).context("Programmordner ist nicht beschreibbar")?;
    let mut saved: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut copied: Vec<PathBuf> = Vec::new();
    let result = (|| -> Result<()> {
        for entry in fs::read_dir(source)? {
            let new = entry?.path();
            let Some(name) = new.file_name().filter(|_| new.is_file()) else {
                continue;
            };
            let old = target.join(name);
            if old.exists() {
                let copy = backup.join(name);
                fs::rename(&old, &copy)
                    .with_context(|| format!("{} nicht verschiebbar", old.display()))?;
                saved.push((old.clone(), copy));
            }
            copied.push(old.clone());
            fs::copy(&new, &old).with_context(|| format!("{} nicht schreibbar", old.display()))?;
        }
        Ok(())
    })();
    if result.is_err() {
        for file in &copied {
            let _ = fs::remove_file(file);
        }
        for (original, copy) in &saved {
            let _ = fs::rename(copy, original);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "https://github.com/Jgerner01/gnss-vermessung/releases/download/v1.2.3/x.zip";

    fn release(tag: &str, url: &str, size: u64) -> String {
        let zip = package_name(tag);
        format!(
            r#"{{"tag_name":"{tag}","body":"Neu","draft":false,"prerelease":false,"assets":[
            {{"name":"{zip}","browser_download_url":"{url}","size":{size}}},
            {{"name":"{zip}.sha256","browser_download_url":"{url}.sha256","size":90}}]}}"#
        )
    }

    #[test]
    fn finds_only_newer_safe_releases() {
        let json = release("v1.2.3", URL, 100);
        assert_eq!(read_release(&json, "0.3.0").unwrap().unwrap().tag, "v1.2.3");
        assert!(read_release(&json, "1.2.3").unwrap().is_none());
        assert!(
            read_release(&release("v1.10.0", URL, 100), "1.9.9")
                .unwrap()
                .is_some()
        );
        assert!(
            read_release(&json.replace("\"draft\":false", "\"draft\":true"), "0.1.0")
                .unwrap()
                .is_none()
        );
        for url in [
            "http://github.com/x.zip",
            "https://github.com.evil.example/x",
            "https://github.com@evil.example/x",
        ] {
            assert!(
                read_release(&release("v1.2.3", url, 100), "0.1.0")
                    .unwrap()
                    .is_none(),
                "{url}"
            );
        }
        assert!(
            read_release(&release("v1.2.3", URL, 0), "0.1.0")
                .unwrap()
                .is_none()
        );
        assert!(read_release("kein json", "0.1.0").is_err());
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("gnss-update-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn apply_keeps_backup_and_foreign_files() {
        let root = temp("apply");
        let (new, old) = (root.join("neu"), root.join("prog"));
        fs::create_dir_all(&new).unwrap();
        fs::create_dir_all(&old).unwrap();
        fs::write(new.join(GUI_EXE), "neu").unwrap();
        fs::write(old.join(GUI_EXE), "alt").unwrap();
        fs::write(old.join("eigene.txt"), "bleibt").unwrap();
        apply(&new, &old).unwrap();
        assert_eq!(fs::read_to_string(old.join(GUI_EXE)).unwrap(), "neu");
        assert_eq!(
            fs::read_to_string(old.join(BACKUP_DIR).join(GUI_EXE)).unwrap(),
            "alt"
        );
        assert_eq!(
            fs::read_to_string(old.join("eigene.txt")).unwrap(),
            "bleibt"
        );
        assert!(apply(&root.join("leer"), &old).is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn development_build_is_not_replaced() {
        let d = temp("dev");
        assert!(is_installed(&d.join(GUI_EXE)));
        fs::write(d.join(".cargo-lock"), "").unwrap();
        assert!(!is_installed(&d.join(GUI_EXE)));
        let _ = fs::remove_dir_all(d);
    }
}
