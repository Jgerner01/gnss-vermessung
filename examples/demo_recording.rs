//! Zweck:    Erzeugt eine künstliche Aufzeichnung (UBX + NMEA) zum Ausprobieren der Oberfläche.
//! Hardware: keine
//! Autor:    Johann Gerner
//!
//! Aufruf:   cargo run --example demo_recording -- demo.ubx
//! Die Werte sind erfunden und dürfen nicht als Messung verwendet werden.

use gnss_vermessung::nmea::checksum;
use gnss_vermessung::ubx::frame;

const EPOCHS: u32 = 400;
/// Epochen ohne Korrekturen, danach Float, danach Fix
const AUTONOMOUS_EPOCHS: u32 = 90;
const FLOAT_EPOCHS: u32 = 105;
/// Versatz der unkorrigierten Lösung [m]
const AUTONOMOUS_OFFSET: (f64, f64) = (0.9, -1.3);
const LAT: f64 = 48.831_234_5;
const LON: f64 = 12.955_432_1;
const HEIGHT: f64 = 368.912;
const WEEK: u16 = 2446;
const START_TOW_MS: u32 = 4 * 86_400_000 + 43_200_000;
const LEAP_S: u8 = 18;

fn put(p: &mut [u8], at: usize, v: &[u8]) {
    p[at..at + v.len()].copy_from_slice(v);
}

/// kleine, reproduzierbare Streuung
fn noise(i: u32, k: u32) -> f64 {
    let x = (f64::from(i * 31 + k * 17) * 12.9898).sin() * 43_758.545_3;
    (x - x.floor()) - 0.5
}

/// (gnssId, svId, Azimut, Elevation)
fn satellites() -> Vec<(u8, u8, i16, i8)> {
    let mut out = Vec::new();
    for (g, count, first) in [(0u8, 10u8, 2u8), (6, 7, 1), (2, 8, 3), (3, 8, 19)] {
        for n in 0..count {
            let seed = u32::from(g) * 13 + u32::from(n) * 7;
            let azim = (seed * 53 + u32::from(n) * 29) % 360;
            let elev = 3 + (seed * 37 + 11) % 82;
            out.push((g, first + n * 2, azim as i16, elev as i8));
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "demo.ubx".into());
    let mut data = Vec::new();
    let mut version = vec![0u8; 100];
    put(&mut version, 0, b"DEMO (erfunden)");
    put(&mut version, 30, b"00190000");
    put(&mut version, 40, b"FWVER=HPG DEMO");
    data.extend(frame(0x0A, 0x04, &version));
    let sats = satellites();

    for i in 0..EPOCHS {
        let itow = START_TOW_MS + i * 1000;
        let fixed = i >= FLOAT_EPOCHS;
        let autonomous = i < AUTONOMOUS_EPOCHS;
        let spread = if fixed {
            0.008
        } else if autonomous {
            1.2
        } else {
            0.25
        };
        let (mut dn, mut de, dh) = (
            noise(i, 1) * spread,
            noise(i, 2) * spread,
            noise(i, 3) * spread * 1.8,
        );
        if autonomous {
            // langsames Wandern wie bei einer Lösung ohne Korrekturen
            let t = f64::from(i) / 15.0;
            dn += AUTONOMOUS_OFFSET.1 + 0.8 * t.sin();
            de += AUTONOMOUS_OFFSET.0 + 0.6 * (0.7 * t).cos();
        }
        let lat = LAT + dn / 111_200.0;
        let lon = LON + de / 73_400.0;
        let h = HEIGHT + dh;

        let mut pvt = [0u8; 92];
        put(&mut pvt, 0, &itow.to_le_bytes());
        pvt[20] = 3;
        pvt[21] = if autonomous {
            0x01
        } else {
            0x03 | if fixed { 2 << 6 } else { 1 << 6 }
        };
        pvt[23] = 24;
        put(&mut pvt, 24, &((lon * 1e7) as i32).to_le_bytes());
        put(&mut pvt, 28, &((lat * 1e7) as i32).to_le_bytes());
        put(&mut pvt, 32, &((h * 1e3) as i32).to_le_bytes());
        put(
            &mut pvt,
            40,
            &(if fixed {
                12u32
            } else if autonomous {
                1500
            } else {
                320
            })
            .to_le_bytes(),
        );
        put(
            &mut pvt,
            44,
            &(if fixed {
                18u32
            } else if autonomous {
                2600
            } else {
                510
            })
            .to_le_bytes(),
        );
        put(&mut pvt, 76, &135u16.to_le_bytes());
        data.extend(frame(0x01, 0x07, &pvt));

        let mut hp = [0u8; 36];
        put(&mut hp, 4, &itow.to_le_bytes());
        for (at, hp_at, v) in [(8, 24, lon * 1e7), (12, 25, lat * 1e7)] {
            put(&mut hp, at, &(v.trunc() as i32).to_le_bytes());
            hp[hp_at] = (v.fract() * 100.0) as i8 as u8;
        }
        let mm = h * 1e3;
        put(&mut hp, 16, &(mm.trunc() as i32).to_le_bytes());
        hp[26] = (mm.fract() * 10.0) as i8 as u8;
        data.extend(frame(0x01, 0x14, &hp));

        let s = if fixed {
            0.006 + noise(i, 4) * 0.002
        } else if autonomous {
            1.1
        } else {
            0.15
        };
        let mut cov = [0u8; 64];
        put(&mut cov, 0, &itow.to_le_bytes());
        cov[5] = 1;
        for (at, v) in [
            (16, s * s * 1.4),
            (20, s * s * 0.4),
            (28, s * s),
            (36, s * s * 3.0),
        ] {
            put(&mut cov, at, &(v as f32).to_le_bytes());
        }
        data.extend(frame(0x01, 0x36, &cov));

        let mut dop = [0u8; 18];
        put(&mut dop, 0, &itow.to_le_bytes());
        for (k, v) in [152u16, 135, 70, 111, 76].into_iter().enumerate() {
            put(&mut dop, 4 + 2 * k, &(v + (i % 7) as u16).to_le_bytes());
        }
        data.extend(frame(0x01, 0x04, &dop));

        let mut sat = vec![0u8; 8];
        let mut sig = vec![0u8; 8];
        let mut orb = vec![0u8; 8];
        put(&mut sat, 0, &itow.to_le_bytes());
        sat[4] = 1;
        sat[5] = sats.len() as u8;
        orb[5] = sats.len() as u8;
        let mut signals = 0u8;
        for (n, &(g, sv, az, el)) in sats.iter().enumerate() {
            let tracked = el >= 6;
            let used = el >= 10 && n % 9 != 4;
            let cno = if tracked {
                (28.0 + f64::from(el) * 0.25 + noise(i, n as u32) * 4.0) as u8
            } else {
                0
            };
            let az = (az + (i / 40) as i16) % 360;
            let flags: u32 =
                7 | (u32::from(used) << 3) | (1 << 4) | (1 << 8) | (u32::from(used) << 17);
            sat.extend([g, sv, cno, el as u8]);
            sat.extend(az.to_le_bytes());
            sat.extend([0, 0]);
            sat.extend(flags.to_le_bytes());
            orb.extend([g, sv, 1 | (3 << 2), 0, 0, 0]);
            if tracked {
                for (sig_id, delta) in [(0u8, 0u8), (3, 4)] {
                    let mut b = [0u8; 16];
                    b[0] = g;
                    b[1] = sv;
                    b[2] = sig_id;
                    b[6] = cno.saturating_sub(delta);
                    b[10] = if used { 0x18 } else { 0 };
                    sig.extend(b);
                    signals += 1;
                }
            }
        }
        sig[5] = signals;
        data.extend(frame(0x01, 0x35, &sat));
        data.extend(frame(0x01, 0x43, &sig));
        if i % 5 == 0 {
            data.extend(frame(0x01, 0x34, &orb));
        }

        let mut tg = [0u8; 16];
        put(&mut tg, 0, &itow.to_le_bytes());
        put(&mut tg, 8, &WEEK.to_le_bytes());
        tg[10] = LEAP_S;
        tg[11] = 7;
        put(&mut tg, 12, &12u32.to_le_bytes());
        data.extend(frame(0x01, 0x20, &tg));

        let time = gnss_vermessung::gtime::gps_datetime(&gnss_vermessung::ubxmsg::TimeGps {
            itow,
            week: WEEK as i16,
            tow_valid: true,
            week_valid: true,
            ..Default::default()
        })
        .map(|t| t - chrono::TimeDelta::seconds(i64::from(LEAP_S)))
        .unwrap_or_default();
        let part = |f: &str| time.format(f).to_string().parse::<u16>().unwrap_or(0);
        let mut tu = [0u8; 20];
        put(&mut tu, 0, &itow.to_le_bytes());
        put(&mut tu, 4, &18u32.to_le_bytes());
        put(&mut tu, 12, &part("%Y").to_le_bytes());
        for (at, f) in [(14, "%m"), (15, "%d"), (16, "%H"), (17, "%M"), (18, "%S")] {
            tu[at] = part(f) as u8;
        }
        tu[19] = 7;
        data.extend(frame(0x01, 0x21, &tu));

        let mut rtcm = [2u8, 4, 0, 0, 0, 0, 0, 0];
        for mt in [1005u16, 1074, 1084, 1094, 1124] {
            put(&mut rtcm, 6, &mt.to_le_bytes());
            data.extend(frame(0x02, 0x32, &rtcm));
        }
        let mut rf = [0u8; 28];
        rf[1] = 1;
        rf[5] = 1;
        rf[6] = 2;
        rf[20] = 12;
        data.extend(frame(0x0A, 0x38, &rf));

        let nmea = |body: String| format!("${body}*{:02X}\r\n", checksum(&body));
        let utc = time.format("%H%M%S.00").to_string();
        let degmin = |v: f64, w: usize| format!("{:0w$}{:010.7}", v as u32, v.fract() * 60.0);
        let quality = if fixed {
            4
        } else if autonomous {
            1
        } else {
            5
        };
        let age = if autonomous { "" } else { "1.0" };
        data.extend(
            nmea(format!(
                "GNGGA,{utc},{},N,{},E,{quality},12,0.55,{:.4},M,46.5000,M,{age},0000",
                degmin(lat, 2),
                degmin(lon, 3),
                h - 46.5
            ))
            .bytes(),
        );
        data.extend(nmea(format!("GNGST,{utc},0.8,,,,{s:.4},{s:.4},{:.4}", s * 1.7)).bytes());
    }
    std::fs::write(&path, &data)?;
    println!(
        "{path}: {} Byte, {EPOCHS} Epochen (erfundene Daten)",
        data.len()
    );
    Ok(())
}
