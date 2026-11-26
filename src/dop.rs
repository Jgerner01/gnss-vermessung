//! Zweck:    Berechnung der DOP-Werte (GDOP, PDOP, HDOP, VDOP, TDOP) aus Azimut und Elevation.
//! Hardware: keine
//! Autor:    Johann Gerner

use crate::ubxmsg::{Dop, Sat};

/// Pivotelemente darunter gelten als singuläre Geometrie.
const SINGULAR: f64 = 1e-9;

/// Richtung zu einem Satelliten; `system` unterscheidet die Uhrunbekannten.
#[derive(Debug, Clone, Copy)]
pub struct Direction {
    pub azim_deg: f64,
    pub elev_deg: f64,
    pub system: u8,
}

/// Zeitsystem eines Satelliten: SBAS und QZSS laufen auf GPS-Zeit.
pub fn clock_group(gnss: u8) -> u8 {
    match gnss {
        1 | 5 => 0,
        g => g,
    }
}

/// Richtungen aller Satelliten mit bekannter Lage oberhalb der Maske.
pub fn directions(sats: &[Sat], mask_deg: f64, used_only: bool) -> Vec<Direction> {
    sats.iter()
        .filter(|s| !used_only || s.used)
        .filter_map(|s| {
            let elev = s.elev.filter(|e| *e >= mask_deg)?;
            Some(Direction { azim_deg: s.azim, elev_deg: elev, system: clock_group(s.gnss) })
        })
        .collect()
}

/// Invertiert eine quadratische Matrix (Gauß-Jordan mit Spaltenpivot).
fn invert(mut m: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = m.len();
    let mut inv: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for c in 0..n {
        let p = (c..n).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()))?;
        if m[p][c].abs() < SINGULAR {
            return None;
        }
        m.swap(c, p);
        inv.swap(c, p);
        let d = m[c][c];
        for j in 0..n {
            m[c][j] /= d;
            inv[c][j] /= d;
        }
        for r in 0..n {
            if r != c {
                let f = m[r][c];
                for j in 0..n {
                    m[r][j] -= f * m[c][j];
                    inv[r][j] -= f * inv[c][j];
                }
            }
        }
    }
    Some(inv)
}

/// DOP-Werte; `None` bei zu wenigen Satelliten oder singulärer Geometrie.
/// Mit `clock_per_system` erhält jedes weitere Zeitsystem eine eigene Uhrunbekannte,
/// TDOP bezieht sich dann auf das Bezugssystem (kleinste Systemkennung).
pub fn compute(dirs: &[Direction], clock_per_system: bool) -> Option<Dop> {
    let mut systems: Vec<u8> = dirs.iter().map(|d| d.system).collect();
    systems.sort_unstable();
    systems.dedup();
    let extra: &[u8] = if clock_per_system && systems.len() > 1 { &systems[1..] } else { &[] };
    let n = 4 + extra.len();
    if dirs.len() < n {
        return None;
    }
    let mut ata = vec![vec![0.0; n]; n];
    for d in dirs {
        let (az, el) = (d.azim_deg.to_radians(), d.elev_deg.to_radians());
        let mut row = vec![-el.cos() * az.sin(), -el.cos() * az.cos(), -el.sin(), 1.0];
        row.extend(extra.iter().map(|&s| f64::from(u8::from(s == d.system))));
        for i in 0..n {
            for j in 0..n {
                ata[i][j] += row[i] * row[j];
            }
        }
    }
    let q = invert(ata)?;
    let sum = |idx: &[usize]| idx.iter().map(|&i| q[i][i]).sum::<f64>().sqrt();
    Some(Dop { g: sum(&[0, 1, 2, 3]), p: sum(&[0, 1, 2]), h: sum(&[0, 1]), v: sum(&[2]), t: sum(&[3]) })
}

/// Bewertung nach Richtwerten.
pub fn rating(gdop: f64) -> &'static str {
    match gdop {
        g if g < 2.0 => "sehr gut",
        g if g < 4.0 => "gut",
        g if g < 6.0 => "ausreichend",
        _ => "ungünstig",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(azim_deg: f64, elev_deg: f64, system: u8) -> Direction {
        Direction { azim_deg, elev_deg, system }
    }

    /// Zenit und drei Satelliten am Horizont: analytisch HDOP² = 4/3, VDOP² = 4/3, TDOP² = 1/3.
    #[test]
    fn analytic_geometry() {
        let d = [dir(0.0, 90.0, 0), dir(0.0, 0.0, 0), dir(120.0, 0.0, 0), dir(240.0, 0.0, 0)];
        let r = compute(&d, false).unwrap();
        assert!((r.h * r.h - 4.0 / 3.0).abs() < 1e-9);
        assert!((r.v * r.v - 4.0 / 3.0).abs() < 1e-9);
        assert!((r.t * r.t - 1.0 / 3.0).abs() < 1e-9);
        assert!((r.g * r.g - 3.0).abs() < 1e-9);
    }

    #[test]
    fn singular_and_too_few() {
        assert!(compute(&[dir(0.0, 45.0, 0); 6], false).is_none());
        assert!(compute(&[dir(0.0, 45.0, 0); 3], false).is_none());
        // zwei Systeme brauchen mit eigener Uhr mindestens fünf Satelliten
        let d = [dir(0.0, 90.0, 0), dir(0.0, 10.0, 0), dir(120.0, 10.0, 2), dir(240.0, 10.0, 2)];
        assert!(compute(&d, true).is_none());
        assert!(compute(&d, false).is_some());
    }
}
