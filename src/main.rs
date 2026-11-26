//! gnss-vermessung – RTK-Punktbestimmung mit simpleRTK2B (u-blox ZED-F9P) und SAPOS HEPS.

mod menu;
mod session;

use anyhow::{Result, bail};
use clap::{Args, Parser, Subcommand};
use gnss_vermessung::height::{Grid, HeightModel};
use gnss_vermessung::nmea::{Gga, Gst, Sentence};
use gnss_vermessung::{geo, ntrip, survey, ubx};
use session::{Event, NtripStatus};
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use survey::{Criteria, Epoch};

#[derive(Parser)]
#[command(
    version = gnss_vermessung::version::FULL,
    author = gnss_vermessung::version::AUTHOR,
    about = "RTK-Vermessung mit simpleRTK2B (ZED-F9P) und SAPOS HEPS"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Args, Clone)]
struct NtripArgs {
    #[arg(long, default_value = "sapos-rtk.bayern.de")]
    caster: String,
    #[arg(long, default_value_t = 2101)]
    caster_port: u16,
    /// VRS_3_4G_BY = GPS+GLO+GAL+BDS (MSM), VRS_3_3G_BY = GPS+GLO+GAL
    #[arg(long, default_value = "VRS_3_4G_BY")]
    mountpoint: String,
    #[arg(long, env = "SAPOS_USER")]
    user: String,
    #[arg(long, env = "SAPOS_PASSWORD", hide_env_values = true)]
    password: String,
    /// NTRIP Rev1 statt Rev2
    #[arg(long)]
    rev1: bool,
    /// Intervall GGA-Upload an den Caster [s]
    #[arg(long, default_value_t = 10)]
    gga_interval: u64,
}

impl NtripArgs {
    fn config(&self) -> ntrip::NtripConfig {
        ntrip::NtripConfig {
            host: self.caster.clone(),
            port: self.caster_port,
            mountpoint: self.mountpoint.clone(),
            user: self.user.clone(),
            password: self.password.clone(),
            rev2: !self.rev1,
        }
    }
}

#[derive(Args, Clone)]
struct SerialArgs {
    /// z. B. /dev/ttyACM0 (Linux), COM5 (Windows)
    #[arg(short, long)]
    device: String,
    #[arg(long, default_value_t = 115_200)]
    baud: u32,
}

#[derive(Subcommand)]
enum Cmd {
    /// Sourcetable (Mountpoints) des Casters abrufen
    Sourcetable(NtripArgs),
    /// ZED-F9P für RTK-Vermessung konfigurieren (GGA+GST, HighPrec-NMEA, RTCM-Eingang)
    Config {
        #[command(flatten)]
        serial: SerialArgs,
        /// Ausgabeport am Empfänger: usb | uart1 | uart2
        #[arg(long, default_value = "usb")]
        port: String,
        /// Messrate [ms]
        #[arg(long, default_value_t = 1000)]
        rate: u16,
        /// zusätzlich im Flash/BBR speichern
        #[arg(long)]
        save: bool,
    },
    /// Live-Anzeige: Fix-Status, UTM32-Koordinaten, Korrekturdatenstrom
    Monitor {
        #[command(flatten)]
        serial: SerialArgs,
        #[command(flatten)]
        ntrip: NtripArgs,
    },
    /// Interaktive Punktaufnahme mit Mittelung, Export als CSV
    Survey {
        #[command(flatten)]
        serial: SerialArgs,
        #[command(flatten)]
        ntrip: NtripArgs,
        #[command(flatten)]
        meas: MeasArgs,
    },
    /// Einzelkoordinate umrechnen: ETRS89 geogr. -> UTM32
    Utm { lat: f64, lon: f64 },
}

#[derive(Args, Clone)]
struct MeasArgs {
    /// Ausgabedatei (Anhängen)
    #[arg(short, long, default_value = "punkte.csv")]
    out: PathBuf,
    /// Anzahl gemittelter Epochen
    #[arg(long, default_value_t = 30)]
    epochs: usize,
    /// Lotstabhöhe + Antennenoffset ARP->L1-Phasenzentrum [m]
    #[arg(long, default_value_t = 0.0)]
    antenna_height: f64,
    #[arg(long, default_value_t = 0.02)]
    max_sigma_2d: f64,
    #[arg(long, default_value_t = 0.04)]
    max_sigma_h: f64,
    /// max. Korrekturdatenalter [s]
    #[arg(long, default_value_t = 5.0)]
    max_age: f64,
    /// Quasigeoid-Gitter (lat lon zeta), z. B. aus GCG2016 abgeleitet
    #[arg(long)]
    geoid: Option<PathBuf>,
    /// konstante Höhenanomalie [m] statt Gitter
    #[arg(long, conflicts_with = "geoid")]
    zeta: Option<f64>,
    /// erste Punktnummer
    #[arg(long, default_value = "1")]
    start_pnr: String,
}

fn main() -> Result<()> {
    // ohne Parameter (Doppelklick) das Textmenü anzeigen
    if std::env::args_os().len() == 1 {
        return menu::run();
    }
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Sourcetable(n) => {
            for l in n.config().sourcetable()? {
                let f: Vec<&str> = l.split(';').collect();
                println!(
                    "{:<20} {:<12} {}",
                    f.get(1).unwrap_or(&""),
                    f.get(3).unwrap_or(&""),
                    f.get(6).unwrap_or(&"")
                );
            }
        }
        Cmd::Config {
            serial,
            port,
            rate,
            save,
        } => {
            let p = match port.as_str() {
                "usb" => ubx::Port::Usb,
                "uart1" => ubx::Port::Uart1,
                "uart2" => ubx::Port::Uart2,
                _ => bail!("Port: usb | uart1 | uart2"),
            };
            let layers = ubx::LAYER_RAM
                | if save {
                    ubx::LAYER_BBR | ubx::LAYER_FLASH
                } else {
                    0
                };
            let mut sp = session::open_serial(&serial.device, serial.baud)?;
            sp.write_all(&ubx::survey_config(p, rate, layers))?;
            sp.flush()?;
            println!(
                "CFG-VALSET gesendet ({} ms, Port {port}{}).",
                rate,
                if save { ", gespeichert" } else { "" }
            );
        }
        Cmd::Utm { lat, lon } => {
            let u = geo::geo_to_utm(&geo::Geographic { lat, lon, h: 0.0 }, 32);
            println!(
                "E {:.3}  N {:.3}  k {:.8}  γ {:.6}°",
                u.east_prefixed(),
                u.north,
                u.k,
                u.gamma
            );
        }
        Cmd::Monitor { serial, ntrip } => run(serial, ntrip, None)?,
        Cmd::Survey {
            serial,
            ntrip,
            meas,
        } => run(serial, ntrip, Some(meas))?,
    }
    Ok(())
}

fn status_line(g: &Gga, gst: Option<&Gst>, st: &NtripStatus) -> String {
    let u = geo::geo_to_utm(
        &geo::Geographic {
            lat: g.lat,
            lon: g.lon,
            h: 0.0,
        },
        32,
    );
    let sig = gst
        .filter(|s| s.utc == g.utc)
        .map(|s| {
            format!(
                "σ2D {:.3} σH {:.3}",
                s.sigma_lat.hypot(s.sigma_lon),
                s.sigma_alt
            )
        })
        .unwrap_or_else(|| "σ –".into());
    let corr = if st.connected {
        format!("NTRIP ok {:.0} kB", st.bytes as f64 / 1024.0)
    } else {
        format!(
            "NTRIP – {}",
            st.last_error.as_deref().unwrap_or("warte auf Position")
        )
    };
    format!(
        "{:<9} Sat {:>2} E {:.3} N {:.3} h {:.3}  {}  Alter {}  {}",
        g.quality.label(),
        g.sats,
        u.east_prefixed(),
        u.north,
        g.h_ell(),
        sig,
        g.age_corr.map(|a| format!("{a:.0}s")).unwrap_or("-".into()),
        corr
    )
}

fn run(serial: SerialArgs, ntrip: NtripArgs, meas: Option<MeasArgs>) -> Result<()> {
    let port = session::open_serial(&serial.device, serial.baud)?;
    let writer = port.try_clone()?;
    let (tx, rx) = mpsc::channel();
    let last_gga = Arc::new(Mutex::new(None));
    let status = Arc::new(Mutex::new(NtripStatus::default()));

    session::spawn_serial_reader(port, tx.clone(), last_gga.clone());
    session::spawn_ntrip(
        ntrip.config(),
        writer,
        last_gga,
        status.clone(),
        Duration::from_secs(ntrip.gga_interval),
    );

    let hm = match &meas {
        Some(MeasArgs { geoid: Some(p), .. }) => HeightModel::Grid(Grid::load(p)?),
        Some(MeasArgs { zeta: Some(z), .. }) => HeightModel::Constant(*z),
        _ => HeightModel::None,
    };
    let crit = meas.as_ref().map(|m| Criteria {
        epochs: m.epochs,
        max_sigma_2d: m.max_sigma_2d,
        max_sigma_h: m.max_sigma_h,
        max_age: m.max_age,
        antenna_height: m.antenna_height,
        zone: 32,
    });
    let mut pnr = meas
        .as_ref()
        .map(|m| m.start_pnr.clone())
        .unwrap_or_default();
    session::spawn_stdin(tx);
    if meas.is_some() {
        println!("Enter = Punkt {pnr} messen | <PNr> Enter = Punkt mit Nummer | q = Ende");
    } else {
        println!("Enter = Ende");
    }

    let mut last_gst: Option<Gst> = None;
    // GGA wartet hier, bis die GST-Meldung gleicher Zeit vorliegt
    let mut pending: Option<Gga> = None;
    let mut active: Option<(String, Vec<Epoch>, usize, Instant)> = None;
    let mut last_print = Instant::now() - Duration::from_secs(10);

    for ev in rx {
        let ready = match ev {
            // in der Live-Anzeige (ohne Messung) beendet jede Eingabe
            Event::Input(s) if s == "q" || meas.is_none() => break,
            Event::Input(s) => {
                if active.is_none() {
                    if !s.is_empty() {
                        pnr = s;
                    }
                    println!("\nMessung Punkt {pnr} …");
                    active = Some((pnr.clone(), Vec::new(), 0, Instant::now()));
                }
                None
            }
            Event::Nmea(Sentence::Gst(g)) => {
                let matched = pending.take_if(|p| p.utc == g.utc);
                last_gst = Some(g);
                matched
            }
            Event::Nmea(Sentence::Gga(g)) => {
                if last_gst.as_ref().is_some_and(|s| s.utc == g.utc) {
                    pending = None;
                    Some(g)
                } else {
                    // eine ältere, unbeantwortete GGA wird ohne GST ausgewertet
                    pending.replace(g)
                }
            }
            Event::Nmea(Sentence::Other) => None,
        };
        let Some(g) = ready else { continue };
        if let (Some((p, eps, rej, t0)), Some(c)) = (active.as_mut(), crit.as_ref()) {
            match survey::check_epoch(&g, last_gst.as_ref(), c) {
                None => eps.push(survey::to_epoch(&g, c)),
                Some(why) => {
                    *rej += 1;
                    print!("\r  verworfen: {why:<30}");
                }
            }
            print!("\r  {}/{} Epochen   ", eps.len(), c.epochs);
            std::io::stdout().flush().ok();
            if eps.len() >= c.epochs {
                let r = survey::evaluate(p, eps, *rej, &hm);
                survey::append_csv(&meas.as_ref().unwrap().out, &r)?;
                println!(
                    "\r{} E {:.3} N {:.3} h {:.3}{}  s {:.1}/{:.1}/{:.1} mm  ({} Ep., {} verw., {:.0} s)",
                    r.pnr,
                    r.east,
                    r.north,
                    r.h_ell,
                    r.h_dhhn.map(|h| format!(" H {h:.3}")).unwrap_or_default(),
                    r.sd_e * 1e3,
                    r.sd_n * 1e3,
                    r.sd_h * 1e3,
                    r.n,
                    r.rejected,
                    t0.elapsed().as_secs_f64()
                );
                pnr = survey::next_pnr(p);
                println!("Nächster Punkt: {pnr}");
                active = None;
            }
        } else if last_print.elapsed() >= Duration::from_millis(900) {
            let st = status.lock().unwrap();
            print!("\r{}   ", status_line(&g, last_gst.as_ref(), &st));
            std::io::stdout().flush().ok();
            last_print = Instant::now();
        }
    }
    Ok(())
}
