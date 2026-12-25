//! 2D-Polare über ±180°: Kiel und Ruder (symmetrisch) und Segel (gewölbt).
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

/// Beiwerte Auftrieb, Widerstand, Moment um den Viertelpunkt
type Coeff = [f64; 3];

fn mix(a: Coeff, b: Coeff, f: f64) -> Coeff {
    core::array::from_fn(|i| a[i] + f * (b[i] - a[i]))
}

#[derive(Clone, Debug)]
pub struct Polar {
    log_re: Vec<f64>,
    /// je Reynoldszahl für 0…180°
    table: Vec<Vec<Coeff>>,
}

/// Zahlenzeilen einer CSV ohne Kommentar und Kopfzeile
fn rows<const K: usize>(text: &str) -> Result<Vec<[f64; K]>, String> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| {
            let v: Result<Vec<f64>, _> = l.split(',').map(str::parse).collect();
            v.ok().and_then(|v| v.try_into().ok()).ok_or_else(|| format!("Polare, Zeile '{l}'"))
        })
        .collect()
}

/// Fasst aufeinanderfolgende Zeilen mit gleichem ersten Wert zusammen
fn groups<const K: usize>(rows: &[[f64; K]]) -> impl Iterator<Item = &[[f64; K]]> {
    rows.chunk_by(|a, b| a[0] == b[0])
}

impl Polar {
    /// CSV mit Spalten re, alpha_deg, cl, cd; nur α ≥ 0, nach Re und α sortiert.
    /// `aspect`: effektives Seitenverhältnis für CDmax.
    pub fn parse(text: &str, aspect: f64) -> Result<Self, String> {
        let rows: Vec<[f64; 5]> = rows::<4>(text)?.iter().map(|&[re, a, cl, cd]| [re, a, cl, cd, 0.0]).collect();
        Self::from_rows(&rows, aspect)
    }

    /// Zeilen re, alpha_deg, cl, cd, cm
    fn from_rows(rows: &[[f64; 5]], aspect: f64) -> Result<Self, String> {
        let mut p = Self { log_re: vec![], table: vec![] };
        for g in groups(rows) {
            if g.len() < 2 {
                return Err("Polare: mindestens zwei Winkel je Reynoldszahl".into());
            }
            p.log_re.push(log(g[0][0]));
            p.table.push(extend(g, 1.11 + 0.018 * aspect));
        }
        if p.log_re.len() < 2 {
            return Err("Polare: mindestens zwei Reynoldszahlen".into());
        }
        Ok(p)
    }

    /// Reibungsfreie Platte, 2π sin α: nur zur Prüfung der Traglinie
    pub fn ideal() -> Self {
        let t: Vec<_> = (0..N).map(|i| [2.0 * PI * sin(i as f64 * STEP), 0.0, 0.0]).collect();
        Self { log_re: vec![0.0, 1.0], table: vec![t.clone(), t] }
    }

    /// (cl, cd) bei Anstellwinkel α in (−π, π]. Re außerhalb der Tabelle: Randwert.
    pub fn eval(&self, re: f64, alpha: f64) -> (f64, f64) {
        let [cl, cd, _] = self.at(re, alpha.abs());
        (if alpha < 0.0 { -cl } else { cl }, cd)
    }

    fn at(&self, re: f64, alpha: f64) -> Coeff {
        let lr = log(re.max(1.0)).clamp(self.log_re[0], self.log_re[self.log_re.len() - 1]);
        let i = interval(&self.log_re, lr);
        let f = (lr - self.log_re[i]) / (self.log_re[i + 1] - self.log_re[i]);
        let s = (alpha / STEP).min((N - 1) as f64);
        let k = (s as usize).min(N - 2);
        let at = |t: &[Coeff]| mix(t[k], t[k + 1], s - k as f64);
        mix(at(&self.table[i]), at(&self.table[i + 1]), f)
    }
}

fn extend(rows: &[[f64; 5]], cd_max: f64) -> Vec<Coeff> {
    let x: Vec<f64> = rows.iter().map(|r| r[1] * DEG).collect();
    let [_, _, cl_s, cd_s, cm_s] = rows[rows.len() - 1];
    let stall = x[x.len() - 1];
    let (ss, cs) = (sin(stall), cos(stall));
    // stetiger Anschluss am letzten XFOIL-Punkt
    let a2 = (cl_s - cd_max * ss * cs) * ss / (cs * cs);
    let b2 = (cd_s - cd_max * ss * ss) / cs;
    // Druckpunkt hinter der Nase in Sehnenlängen
    let normal = |a: f64, cl: f64, cd: f64| cl * cos(a) + cd * sin(a);
    let cp_s = 0.25 - cm_s / normal(stall, cl_s, cd_s);
    let first = |a: f64| -> Coeff {
        if a <= stall {
            let i = interval(&x, a);
            // unter dem ersten Punkt konstant
            let f = ((a - x[i]) / (x[i + 1] - x[i])).max(0.0);
            let [_, _, p @ ..] = rows[i];
            let [_, _, q @ ..] = rows[i + 1];
            mix(p, q, f)
        } else {
            let (s, c) = (sin(a), cos(a));
            let (cl, cd) = (0.5 * cd_max * sin(2.0 * a) + a2 * c * c / s, cd_max * s * s + b2 * c);
            // Bei 90° liegt der Druckpunkt der Platte in der Mitte, dazwischen linear
            let cp = if cm_s == 0.0 { 0.25 } else { cp_s + (0.5 - cp_s) * (a - stall) / (0.5 * PI - stall) };
            [cl, cd, (0.25 - cp) * normal(a, cl, cd)]
        }
    };
    (0..N)
        .map(|i| {
            let a = i as f64 * STEP;
            if i <= (N - 1) / 2 {
                first(a)
            } else {
                let [cl, cd, cm] = first(PI - a);
                // Druckpunkt von der anderen Kante gemessen: cp' = 1 − cp
                let cm = if cm_s == 0.0 { 0.0 } else { -0.5 * normal(PI - a, cl, cd) - cm };
                [-cl, cd, cm]
            }
        })
        .collect()
}

/// Unterhalb dieses Anstellwinkels killt das Segel: eine Haut trägt keinen
/// Unterdruck in Luv. Der Auftrieb wird zur Null bei 0° ausgeblendet und kehrt
/// darunter mit umgeschlagener Wölbung wieder. Setzung.
pub const LUFFING: f64 = 4.0 * DEG;

/// Segelprofil: Wölbung einstellbar, sie schlägt mit dem Anstellwinkel um.
#[derive(Clone, Debug)]
pub struct SailPolar {
    cambers: Vec<f64>,
    polars: Vec<Polar>,
    flat_plate: bool,
}

impl SailPolar {
    /// CSV mit Spalten camber, re, alpha_deg, cl, cd, cm
    pub fn parse(text: &str, aspect: f64) -> Result<Self, String> {
        let rows = rows::<6>(text)?;
        let mut s = Self { cambers: vec![], polars: vec![], flat_plate: false };
        for g in groups(&rows) {
            let sub: Vec<[f64; 5]> = g.iter().map(|&[_, r @ ..]| r).collect();
            s.cambers.push(g[0][0]);
            s.polars.push(Polar::from_rows(&sub, aspect)?);
        }
        if s.cambers.len() < 2 {
            return Err("Segelpolare: mindestens zwei Wölbungen".into());
        }
        Ok(s)
    }

    /// Reibungsfreie Platte ohne Killen, zur Prüfung der Traglinie
    pub fn ideal() -> Self {
        Self { cambers: vec![0.0, 1.0], polars: vec![Polar::ideal(), Polar::ideal()], flat_plate: true }
    }

    /// [cl, cd, cm]; Auftrieb und Moment ungerade in α
    pub fn eval(&self, camber: f64, re: f64, alpha: f64) -> Coeff {
        let c = camber.clamp(self.cambers[0], self.cambers[self.cambers.len() - 1]);
        let i = interval(&self.cambers, c);
        let f = (c - self.cambers[i]) / (self.cambers[i + 1] - self.cambers[i]);
        let a = alpha.abs();
        let [cl, cd, cm] = mix(self.polars[i].at(re, a), self.polars[i + 1].at(re, a), f);
        let x = if self.flat_plate { 1.0 } else { (sin(a) / sin(LUFFING)).clamp(0.0, 1.0) };
        let fill = x * x * (3.0 - 2.0 * x) * if alpha < 0.0 { -1.0 } else { 1.0 };
        [cl * fill, cd, cm * fill]
    }
}
