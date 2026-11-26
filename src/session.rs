//! Runtime: serial reader thread (NMEA -> channel) and NTRIP thread (RTCM -> receiver),
//! including periodic GGA upload for VRS and automatic reconnect.

use anyhow::{Context, Result};
use gnss_vermessung::demux::{Demux, Item};
use gnss_vermessung::nmea::{self, Sentence};
use gnss_vermessung::ntrip::NtripConfig;
use gnss_vermessung::rtcm::RtcmScanner;
use serialport::SerialPort;
use std::io::{Read, Write};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub enum Event {
    Nmea(Sentence),
    Input(String),
}

#[derive(Default)]
pub struct NtripStatus {
    pub connected: bool,
    pub bytes: u64,
    pub last_data: Option<Instant>,
    pub msg_types: String,
    pub has_1021_1023: bool,
    pub last_error: Option<String>,
}

pub type SharedStatus = Arc<Mutex<NtripStatus>>;

pub fn open_serial(path: &str, baud: u32) -> Result<Box<dyn SerialPort>> {
    serialport::new(path, baud)
        .timeout(Duration::from_millis(200))
        .open()
        .with_context(|| format!("Schnittstelle {path} nicht zu öffnen"))
}

/// Reads NMEA lines from the receiver; stores the latest GGA for the caster.
pub fn spawn_serial_reader(
    mut port: Box<dyn SerialPort>,
    tx: Sender<Event>,
    last_gga: Arc<Mutex<Option<String>>>,
) {
    thread::spawn(move || {
        let mut buf = [0u8; 1024];
        // trennt NMEA von UBX-Binärdaten, die die Oberfläche eingeschaltet haben kann
        let mut demux = Demux::default();
        loop {
            match port.read(&mut buf) {
                Ok(n) => {
                    for item in demux.feed(&buf[..n]) {
                        let Item::Nmea(line) = item else { continue };
                        if let Ok(sent) = nmea::parse(&line) {
                            if let Sentence::Gga(g) = &sent {
                                *last_gga.lock().unwrap() = Some(g.raw.clone());
                            }
                            if tx.send(Event::Nmea(sent)).is_err() {
                                return;
                            }
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => {
                    eprintln!("Serielle Schnittstelle: {e}");
                    thread::sleep(Duration::from_secs(1));
                }
            }
        }
    });
}

/// Forwards RTCM from the caster to the receiver. Reconnects with backoff.
pub fn spawn_ntrip(
    cfg: NtripConfig,
    mut to_receiver: Box<dyn SerialPort>,
    last_gga: Arc<Mutex<Option<String>>>,
    status: SharedStatus,
    gga_interval: Duration,
) {
    thread::spawn(move || {
        let mut backoff = Duration::from_secs(2);
        loop {
            // VRS: wait for a valid position first
            let gga = loop {
                if let Some(g) = last_gga.lock().unwrap().clone() {
                    break g;
                }
                thread::sleep(Duration::from_millis(500));
            };
            let mut stream = match cfg.open(Some(&gga), &mut Vec::new()) {
                Ok(s) => s,
                Err(e) => {
                    let mut st = status.lock().unwrap();
                    st.connected = false;
                    st.last_error = Some(e.to_string());
                    drop(st);
                    thread::sleep(backoff);
                    backoff = (backoff * 2).min(Duration::from_secs(60));
                    continue;
                }
            };
            backoff = Duration::from_secs(2);
            {
                let mut st = status.lock().unwrap();
                st.connected = true;
                st.last_error = None;
            }
            let mut scanner = RtcmScanner::default();
            let mut last_upload = Instant::now();
            let mut buf = [0u8; 4096];
            let err = loop {
                match stream.read(&mut buf) {
                    Ok(0) => break "Verbindung vom Caster geschlossen".to_string(),
                    Ok(n) => {
                        if let Err(e) = to_receiver.write_all(&buf[..n]) {
                            break format!("Schreiben an Empfänger: {e}");
                        }
                        scanner.feed(&buf[..n]);
                        let mut st = status.lock().unwrap();
                        st.bytes += n as u64;
                        st.last_data = Some(Instant::now());
                        st.msg_types = scanner.summary();
                        st.has_1021_1023 = scanner.counts.contains_key(&1021)
                            || scanner.counts.contains_key(&1023);
                    }
                    Err(e) => break format!("Lesefehler: {e}"),
                }
                if last_upload.elapsed() >= gga_interval {
                    if let Some(g) = last_gga.lock().unwrap().clone()
                        && let Err(e) = stream.send_gga(&g)
                    {
                        break format!("GGA-Upload: {e}");
                    }
                    last_upload = Instant::now();
                }
            };
            let mut st = status.lock().unwrap();
            st.connected = false;
            st.last_error = Some(err);
            drop(st);
            thread::sleep(backoff);
        }
    });
}

pub fn spawn_stdin(tx: Sender<Event>) {
    thread::spawn(move || {
        let stdin = std::io::stdin();
        let mut l = String::new();
        while stdin.read_line(&mut l).map(|n| n > 0).unwrap_or(false) {
            if tx.send(Event::Input(l.trim().to_string())).is_err() {
                return;
            }
            l.clear();
        }
    });
}
