//! 2D-Polare eines symmetrischen Profils über ±180°.
//!
//! Anliegend aus XFOIL (`tools/make_polars.py`), dahinter Viterna & Corrigan mit
//! CDmax = 1,11 + 0,018·AR (so in NRELs AirfoilPrep). Zwischen 90° und 180°
//! gespiegelt: rückwärts angeströmt verhält sich das Profil wie vorwärts. Das ist
//! eine Setzung und überschätzt den Auftrieb der dann stumpfen Vorderkante.
use crate::interp::interval;
use crate::units::DEG;
use core::f64::consts::PI;
use libm::{cos, log, sin};

const STEP: f64 = 0.5 * DEG;
const N: usize = 361;

#[derive(Clone, Debug)]
pub struct Polar {
    log_re: Vec<f64>,
    /// je Reynoldszahl (cl, cd) für 0…180°
    table: Vec<Vec<(f64, f64)>>,
}

impl Polar {
    /// CSV mit Spalten re, alpha_deg, cl, cd; nur α ≥ 0, nach Re und α sortiert.
    /// `aspect`: effektives Seitenverhältnis für CDmax.
    pub fn parse(text: &str, aspect: f64) -> Result<Self, String> {
        let mut sets: Vec<(f64, Vec<[f64; 3]>)> = Vec::new();
        for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let v: Result<Vec<f64>, _> = l.split(',').map(str::parse).collect();
            let v = v.map_err(|e| format!("Polare, Zeile '{l}': {e}"))?;
            let [re, a, cl, cd] = v[..] else { return Err(format!("Polare, Zeile '{l}'")) };
            if sets.last().is_none_or(|s| s.0 != re) {
                sets.push((re, vec![]));
            }
            sets.last_mut().unwrap().1.push([a * DEG, cl, cd]);
        }
        if sets.len() < 2 || sets.iter().any(|s| s.1.len() < 2) {
            return Err("Polare: mindestens zwei Reynoldszahlen mit je zwei Punkten".into());
        }
        Ok(Self {
            log_re: sets.iter().map(|s| log(s.0)).collect(),
            table: sets.iter().map(|s| extend(&s.1, 1.11 + 0.018 * aspect)).collect(),
        })
    }

    /// Reibungsfreie Platte, 2π sin α: nur zur Prüfung der Traglinie
    pub fn ideal() -> Self {
        let t: Vec<_> = (0..N).map(|i| (2.0 * PI * sin(i as f64 * STEP), 0.0)).collect();
        Self { log_re: vec![0.0, 1.0], table: vec![t.clone(), t] }
    }

    /// (cl, cd) bei Anstellwinkel α in (−π, π]. Re außerhalb der Tabelle: Randwert.
    pub fn eval(&self, re: f64, alpha: f64) -> (f64, f64) {
        let lr = log(re.max(1.0)).clamp(self.log_re[0], self.log_re[self.log_re.len() - 1]);
        let i = interval(&self.log_re, lr);
        let f = (lr - self.log_re[i]) / (self.log_re[i + 1] - self.log_re[i]);
        let s = (alpha.abs() / STEP).min((N - 1) as f64);
        let k = (s as usize).min(N - 2);
        let g = s - k as f64;
        let at = |t: &[(f64, f64)]| (t[k].0 + g * (t[k + 1].0 - t[k].0), t[k].1 + g * (t[k + 1].1 - t[k].1));
        let (a, b) = (at(&self.table[i]), at(&self.table[i + 1]));
        let cl = a.0 + f * (b.0 - a.0);
        (if alpha < 0.0 { -cl } else { cl }, a.1 + f * (b.1 - a.1))
    }
}

fn extend(rows: &[[f64; 3]], cd_max: f64) -> Vec<(f64, f64)> {
    let x: Vec<f64> = rows.iter().map(|r| r[0]).collect();
    let [stall, cl_s, cd_s] = rows[rows.len() - 1];
    let (ss, cs) = (sin(stall), cos(stall));
    // stetiger Anschluss am letzten XFOIL-Punkt
    let a2 = (cl_s - cd_max * ss * cs) * ss / (cs * cs);
    let b2 = (cd_s - cd_max * ss * ss) / cs;
    let first = |a: f64| {
        if a <= stall {
            let i = interval(&x, a);
            let f = (a - x[i]) / (x[i + 1] - x[i]);
            let mix = |k: usize| rows[i][k] + f * (rows[i + 1][k] - rows[i][k]);
            (mix(1), mix(2))
        } else {
            let (s, c) = (sin(a), cos(a));
            (0.5 * cd_max * sin(2.0 * a) + a2 * c * c / s, cd_max * s * s + b2 * c)
        }
    };
    (0..N)
        .map(|i| {
            let a = i as f64 * STEP;
            if i <= (N - 1) / 2 {
                first(a)
            } else {
                let (cl, cd) = first(PI - a);
                (-cl, cd)
            }
        })
        .collect()
}
