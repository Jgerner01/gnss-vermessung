//! Zweck:    Überwachung der Korrekturdaten (NTRIP/RTCM).
//! Hardware: simpleRTK2B (u-blox ZED-F9P), SAPOS HEPS
//! Autor:    Johann Gerner

use crate::app::Action;
use crate::widgets::*;
use eframe::egui::{self, Ui};
use gnss_vermessung::geo::{Geographic, geo_to_ecef};
use gnss_vermessung::model::{NtripPhase, State};
use std::collections::BTreeSet;

fn message_name(nr: u16) -> &'static str {
    match nr {
        1004 => "GPS L1/L2 Beobachtungen",
        1005 | 1006 => "Position der Referenzstation",
        1007 | 1008 | 1033 => "Antennen- und Empfängerbeschreibung",
        1012 => "GLONASS L1/L2 Beobachtungen",
        1013 => "Systemparameter",
        1021..=1027 => "Koordinatentransformation",
        1030 | 1031 => "Netz-Residuen",
        1032 => "Position physische Referenzstation",
        1074..=1077 => "GPS MSM",
        1084..=1087 => "GLONASS MSM",
        1094..=1097 => "Galileo MSM",
        1104..=1107 => "SBAS MSM",
        1114..=1117 => "QZSS MSM",
        1124..=1127 => "BeiDou MSM",
        1230 => "GLONASS Phasenbiase",
        _ => "",
    }
}

pub fn show(ui: &mut Ui, st: &State, running: bool, actions: &mut Vec<Action>) {
    let n = &st.ntrip;
    ui.horizontal(|ui| {
        if running {
            if ui.button("SAPOS trennen").clicked() {
                actions.push(Action::NtripStop);
            }
        } else if ui.button("SAPOS verbinden").clicked() {
            actions.push(Action::NtripStart);
        }
        let color = match n.phase {
            NtripPhase::Active => GOOD,
            NtripPhase::Error | NtripPhase::AuthError => BAD,
            NtripPhase::Off => STALE,
            _ => WARN,
        };
        ui.colored_label(color, format!("● {}", n.phase.label()));
    });
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let age = |t: Option<std::time::Instant>| t.map_or("–".into(), |t| format!("{} s", t.elapsed().as_secs()));
        // Abstand zur Referenzstation (bei VRS nahe null)
        let distance = n.scanner.station.zip(st.solution.as_ref()).map(|(a, s)| {
            let r = geo_to_ecef(&Geographic { lat: s.lat, lon: s.lon, h: s.h });
            (0..3).map(|i| (a[i] - r[i]).powi(2)).sum::<f64>().sqrt()
        });
        table(ui, "ntrip", &[
            ("Mountpoint", n.mountpoint.clone()),
            ("verbunden seit", age(n.connected_since)),
            ("Datenmenge", format!("{:.1} kB", n.bytes as f64 / 1024.0)),
            ("Datenrate", format!("{:.0} Byte/s", n.rate)),
            ("letzte Daten vor", age(n.last_data)),
            ("Neuverbindungen", n.reconnects.to_string()),
            ("Prüfsummenfehler", n.scanner.crc_errors.to_string()),
            ("Referenzstation, Abstand", distance.map_or("–".into(), |d| format!("{:.3} km", d / 1000.0))),
            ("letzter Fehler", n.last_error.clone().unwrap_or_else(|| "–".into())),
        ]);
        if n.phase == NtripPhase::Active && n.last_data.is_none_or(|t| t.elapsed().as_secs() > 10) {
            ui.colored_label(WARN, "Verbunden, aber seit mehr als 10 s keine Daten.");
        }
        ui.separator();
        let types: BTreeSet<u16> = n.scanner.counts.keys().chain(st.rtcm_feedback.keys()).copied().collect();
        ui.strong("RTCM-Nachrichten");
        egui::Grid::new("rtcm").num_columns(7).striped(true).spacing([18.0, 3.0]).show(ui, |ui| {
            for h in ["Nr.", "Inhalt", "empfangen", "zuletzt vor", "verwendet", "nicht verw.", "CRC-Fehler"] {
                ui.strong(h);
            }
            ui.end_row();
            for t in &types {
                ui.monospace(t.to_string());
                ui.label(message_name(*t));
                ui.monospace(n.scanner.counts.get(t).map_or(0, |c| *c).to_string());
                ui.monospace(age(n.scanner.last_seen.get(t).copied()));
                let f = st.rtcm_feedback.get(t).cloned().unwrap_or_default();
                for v in [f.used, f.unused, f.crc_errors] {
                    ui.monospace(v.to_string());
                }
                ui.end_row();
            }
        });
        ui.small("„verwendet“ ist die Rückmeldung des Empfängers (RXM-RTCM).");
        if types.iter().any(|t| matches!(t, 1021 | 1023)) {
            ui.colored_label(BLUE, "Der Strom enthält Transformationsnachrichten 1021/1023 (noch nicht ausgewertet).");
        }
        ui.separator();
        plot(ui, "Datenrate [Byte/s]", &[("Rate", BLUE, st.history.iter().map(|h| Some(h.rate)).collect())], 90.0);
        plot(ui, "Korrekturalter [s]", &[("Alter", WARN, st.history.iter().map(|h| h.age).collect())], 90.0);
        ui.separator();
        ui.small("Hinweis: NTRIP überträgt Benutzername und Passwort unverschlüsselt.");
    });
}
