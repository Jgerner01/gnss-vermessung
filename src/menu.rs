//! Zweck:    Textmenü für den Start ohne Parameter (z. B. Doppelklick auf die exe).
//! Hardware: Windows-PC, simpleRTK2B (u-blox ZED-F9P)
//! Autor:    Johann Gerner
//!
//! Jeder Befehl läuft als eigener Prozess. Damit werden serielle Schnittstelle und
//! Hintergrund-Threads nach jedem Befehl sicher freigegeben.

use anyhow::Result;
use std::io::Write;
use std::process::Command;

const DEFAULT_RATE_MS: &str = "1000";
const DEFAULT_EPOCHS: &str = "30";
const DEFAULT_ANTENNA_HEIGHT_M: &str = "0.000";
const DEFAULT_OUT_FILE: &str = "punkte.csv";
const DEFAULT_START_PNR: &str = "1";

/// Eingaben, die während der Sitzung als Vorgabe erhalten bleiben.
#[derive(Default)]
struct Settings {
    device: String,
    user: String,
    password: String,
}

pub fn run() -> Result<()> {
    let mut settings = Settings {
        user: std::env::var("SAPOS_USER").unwrap_or_default(),
        password: std::env::var("SAPOS_PASSWORD").unwrap_or_default(),
        ..Settings::default()
    };

    loop {
        println!(
            "\n=== GNSS-Vermessung {} – {} ===",
            gnss_vermessung::version::FULL,
            gnss_vermessung::version::AUTHOR
        );
        println!("  1  Empfänger konfigurieren");
        println!("  2  Mountpoints abrufen (SAPOS)");
        println!("  3  Live-Anzeige");
        println!("  4  Punktaufnahme");
        println!("  5  Koordinate umrechnen (ETRS89 -> UTM32)");
        println!("  0  Ende");
        let Some(choice) = ask("Auswahl", "") else {
            break;
        };
        if choice == "0" {
            break;
        }
        let args = match choice.as_str() {
            "1" => config_args(&mut settings),
            "2" => sourcetable_args(&mut settings),
            "3" => monitor_args(&mut settings),
            "4" => survey_args(&mut settings),
            "5" => utm_args(),
            _ => {
                println!("Bitte 0 bis 5 eingeben.");
                continue;
            }
        };
        let Some(args) = args else { break };

        println!();
        // Zugangsdaten nur als Umgebungsvariablen übergeben, nicht in der Kommandozeile
        let status = Command::new(std::env::current_exe()?)
            .args(&args)
            .env("SAPOS_USER", &settings.user)
            .env("SAPOS_PASSWORD", &settings.password)
            .status()?;
        if !status.success() {
            println!("Befehl mit Fehler beendet.");
        }
        if ask("\nEnter = zurück zum Menü", "").is_none() {
            break;
        }
    }
    Ok(())
}

/// Fragt eine Eingabe ab; `None` bei Ende der Eingabe.
fn ask(prompt: &str, default: &str) -> Option<String> {
    if default.is_empty() {
        print!("{prompt}: ");
    } else {
        print!("{prompt} [{default}]: ");
    }
    std::io::stdout().flush().ok()?;
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).ok()? == 0 {
        return None;
    }
    let value = line.trim();
    Some(if value.is_empty() {
        default.to_string()
    } else {
        value.to_string()
    })
}

/// Wie `ask`, wiederholt die Frage aber, bis etwas eingegeben wurde.
fn ask_required(prompt: &str, default: &str) -> Option<String> {
    loop {
        let value = ask(prompt, default)?;
        if !value.is_empty() {
            return Some(value);
        }
    }
}

/// Zahleneingabe; ein Dezimalkomma wird in einen Punkt umgewandelt.
fn ask_number(prompt: &str, default: &str) -> Option<String> {
    Some(ask_required(prompt, default)?.replace(',', "."))
}

fn ask_device(s: &mut Settings) -> Option<String> {
    match serialport::available_ports() {
        Ok(ports) if !ports.is_empty() => {
            let names: Vec<String> = ports.into_iter().map(|p| p.port_name).collect();
            println!("Gefundene Schnittstellen: {}", names.join(", "));
            if s.device.is_empty() && names.len() == 1 {
                s.device = names[0].clone();
            }
        }
        _ => println!("Keine serielle Schnittstelle gefunden. Empfänger angeschlossen?"),
    }
    s.device = ask_required("Schnittstelle (z. B. COM5)", &s.device)?;
    Some(s.device.clone())
}

fn ask_credentials(s: &mut Settings) -> Option<()> {
    s.user = ask_required("SAPOS-Benutzer", &s.user)?;
    while s.password.is_empty() {
        print!("SAPOS-Passwort (Eingabe unsichtbar): ");
        std::io::stdout().flush().ok()?;
        s.password = rpassword::read_password().ok()?;
    }
    Some(())
}

fn config_args(s: &mut Settings) -> Option<Vec<String>> {
    let device = ask_device(s)?;
    let rate = ask_required("Messrate in ms", DEFAULT_RATE_MS)?;
    let save = ask("Dauerhaft im Empfänger speichern? (j/n)", "n")?;
    let mut args = vec![
        "config".into(),
        format!("--device={device}"),
        format!("--rate={rate}"),
    ];
    if save.eq_ignore_ascii_case("j") {
        args.push("--save".into());
    }
    Some(args)
}

fn sourcetable_args(s: &mut Settings) -> Option<Vec<String>> {
    ask_credentials(s)?;
    Some(vec!["sourcetable".into()])
}

fn monitor_args(s: &mut Settings) -> Option<Vec<String>> {
    let device = ask_device(s)?;
    ask_credentials(s)?;
    Some(vec!["monitor".into(), format!("--device={device}")])
}

fn survey_args(s: &mut Settings) -> Option<Vec<String>> {
    let device = ask_device(s)?;
    ask_credentials(s)?;
    let epochs = ask_required("Anzahl Epochen", DEFAULT_EPOCHS)?;
    let height = ask_number("Lotstab + Antennenoffset in m", DEFAULT_ANTENNA_HEIGHT_M)?;
    let start = ask_required("Erste Punktnummer", DEFAULT_START_PNR)?;
    let out = ask_required("Ausgabedatei", DEFAULT_OUT_FILE)?;
    let geoid = ask("Quasigeoid-Gitterdatei (Enter = keine)", "")?;
    // Anführungszeichen entstehen beim Hineinziehen einer Datei in das Fenster
    let geoid = geoid.trim_matches('"');

    let mut args = vec![
        "survey".into(),
        format!("--device={device}"),
        format!("--epochs={epochs}"),
        format!("--antenna-height={height}"),
        format!("--start-pnr={start}"),
        format!("--out={}", out.trim_matches('"')),
    ];
    if geoid.is_empty() {
        let zeta = ask("Konstante Höhenanomalie in m (Enter = keine)", "")?;
        if !zeta.is_empty() {
            args.push(format!("--zeta={}", zeta.replace(',', ".")));
        }
    } else {
        args.push(format!("--geoid={geoid}"));
    }
    if let Ok(dir) = std::env::current_dir() {
        println!("Arbeitsordner: {}", dir.display());
    }
    Some(args)
}

fn utm_args() -> Option<Vec<String>> {
    let lat = ask_number("Breite in Grad", "")?;
    let lon = ask_number("Länge in Grad", "")?;
    Some(vec!["utm".into(), "--".into(), lat, lon])
}
