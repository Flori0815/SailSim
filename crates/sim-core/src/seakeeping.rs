//! Strahlung und Beugung des Rumpfs aus Capytaine (tools/seakeeping.py).
//!
//! Cummins-Gleichung mit Zustandsraum statt Faltung: ẋ = p x + ν je Pol, Kraft = -Σ C x.
//! Capytaine rechnet ohne Fahrt. Als einfache Fahrtkorrektur wirken die Geschwindigkeiten
//! im Körpersystem (Anstellwinkel durch Stampfen zählt also als Tauchen) und das
//! Munk-Moment der Tauchbewegung, siehe `sim.rs`.
use crate::math::*;
use crate::units::{DEG, G};
use crate::waves::Wave;
use libm::{cos, sin};

pub const N_POLES: usize = 4;
/// Sechs Freiheitsgrade je Pol, Real- und Imaginärteil
pub const N_MEMORY: usize = N_POLES * 6 * 2;
pub type Memory = [f64; N_MEMORY];

#[derive(Clone, Copy, Debug, Default)]
struct Pole {
    re: f64,
    im: f64,
    /// Koeffizienten zu 2 Re x und -2 Im x
    c: [Mat6; 2],
}

#[derive(Clone, Debug)]
pub struct Seakeeping {
    /// Zusatzmasse des Rumpfs bei unendlicher Frequenz
    pub added_mass: Mat6,
    poles: [Pole; N_POLES],
    beta: Vec<f64>,
    omega: Vec<f64>,
    /// [ω][Richtung][Freiheitsgrad] = (Re, Im) je Meter Amplitude
    force: Vec<Vec<[[f64; 2]; 6]>>,
}

impl Seakeeping {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut s =
            Self { added_mass: [[0.0; 6]; 6], poles: Default::default(), beta: vec![], omega: vec![], force: vec![] };
        let (mut pairs, mut n) = (vec![], 0);
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let (key, rest) = line.split_once(',').ok_or("Zeile ohne Werte")?;
            let v = rest.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<Vec<_>, _>>();
            let v = v.map_err(|e| format!("{key}: {e}"))?;
            match key {
                "mass" if v.len() == 36 => {
                    v.iter().enumerate().for_each(|(i, x)| s.added_mass[i / 6][i % 6] = *x);
                }
                "pairs" => pairs = v.iter().map(|x| (*x as usize / 10, *x as usize % 10)).collect(),
                "pole" if n < N_POLES && v.len() == 2 + 2 * pairs.len() => {
                    let p = &mut s.poles[n];
                    (p.re, p.im) = (v[0], v[1]);
                    for ((i, j), c) in pairs.iter().zip(v[2..].chunks(2)) {
                        for k in 0..2 {
                            p.c[k][*i][*j] = c[k];
                            p.c[k][*j][*i] = c[k];
                        }
                    }
                    n += 1;
                }
                "beta" => s.beta = v.iter().map(|b| b * DEG).collect(),
                "diffraction" if v.len() == 1 + 12 * s.beta.len() => {
                    s.omega.push(v[0]);
                    let one = |c: &[f64]| core::array::from_fn(|i| [c[2 * i], c[2 * i + 1]]);
                    s.force.push(v[1..].chunks(12).map(one).collect());
                }
                _ => return Err(format!("Seegangsdaten: unerwartete Zeile „{key}“")),
            }
        }
        if n != N_POLES || s.omega.len() < 2 || s.beta.len() < 2 || s.poles.iter().any(|p| p.re >= 0.0) {
            return Err("Seegangsdaten unvollständig oder instabil".into());
        }
        Ok(s)
    }

    /// Kraft und Zustandsänderung zur Bewegung `nu` im Körpersystem
    pub fn radiation(&self, x: &Memory, nu: &Vec6) -> (Vec6, Memory) {
        let (mut f, mut rate) = ([0.0; 6], [0.0; N_MEMORY]);
        for (n, p) in self.poles.iter().enumerate() {
            let (mut re, mut im) = ([0.0; 6], [0.0; 6]);
            for m in 0..6 {
                let i = 12 * n + 2 * m;
                (re[m], im[m]) = (2.0 * x[i], -2.0 * x[i + 1]);
                rate[i] = p.re * x[i] - p.im * x[i + 1] + nu[m];
                rate[i + 1] = p.im * x[i] + p.re * x[i + 1];
            }
            f = add6(&f, &scale6(&add6(&mul6(&p.c[0], &re), &mul6(&p.c[1], &im)), -1.0));
        }
        (f, rate)
    }

    /// Dämpfung und Zusatzmasse des Modells bei einer Frequenz, für Tests
    pub fn coefficients(&self, omega: f64) -> (Mat6, Mat6) {
        let (mut a, mut b) = (self.added_mass, [[0.0; 6]; 6]);
        // H(s) = B - iω(A - A∞) bei s = -iω
        for p in &self.poles {
            // 1/(s-p) und 1/(s-p*)
            let inv = |im: f64| {
                let (x, y) = (-p.re, -omega - im);
                let n = x * x + y * y;
                (x / n, -y / n)
            };
            let (u, v) = (inv(p.im), inv(-p.im));
            let basis = [(u.0 + v.0, u.1 + v.1), (-(u.1 - v.1), u.0 - v.0)];
            for i in 0..6 {
                for j in 0..6 {
                    for k in 0..2 {
                        b[i][j] += p.c[k][i][j] * basis[k].0;
                        a[i][j] -= p.c[k][i][j] * basis[k].1 / omega;
                    }
                }
            }
        }
        (a, b)
    }

    /// Beugungskraft aller Wellen im Körpersystem, bezogen auf O bei (x, y)
    pub fn diffraction(&self, waves: &[Wave], x: f64, y: f64, yaw: f64, t: f64) -> Vec6 {
        let mut f = [0.0; 6];
        for w in waves {
            // Die Wellenlänge zählt, nicht die Frequenz: in flachem Wasser die des
            // tiefen Wassers mit gleicher Wellenzahl
            let omega = (G * w.k).sqrt();
            let (lo, hi) = (self.omega[0], self.omega[self.omega.len() - 1]);
            // Unter dem Bereich ∝ ω² (Kraft folgt der Wasserbeschleunigung). Darüber
            // bis 1,2-fach ausgeblendet (Setzung): dort bleibt Froude-Krylov allein.
            let fade = if omega < lo {
                (omega / lo) * (omega / lo)
            } else {
                ((1.2 * hi - omega) / (0.2 * hi)).clamp(0.0, 1.0)
            };
            if fade == 0.0 {
                continue;
            }
            let chi = libm::remainder(w.dir - yaw, 2.0 * core::f64::consts::PI);
            let at = |v: &[f64], x: f64| {
                let i = v.partition_point(|a| *a < x).clamp(1, v.len() - 1);
                (i, ((x - v[i - 1]) / (v[i] - v[i - 1])).clamp(0.0, 1.0))
            };
            let ((i, a), (j, b)) = (at(&self.omega, omega), at(&self.beta, chi.abs()));
            let theta = w.kx * x + w.ky * y - w.omega * t + w.phase;
            let (c, s) = (cos(theta) * w.amplitude * fade, sin(theta) * w.amplitude * fade);
            for (d, out) in f.iter_mut().enumerate() {
                let v = |k: usize| {
                    let g = |i: usize, j: usize| self.force[i][j][d][k];
                    (1.0 - a) * ((1.0 - b) * g(i - 1, j - 1) + b * g(i - 1, j))
                        + a * ((1.0 - b) * g(i, j - 1) + b * g(i, j))
                };
                // Welle von der anderen Seite: Querkraft, Roll- und Giermoment drehen um
                let side = if d % 2 == 1 && chi < 0.0 { -1.0 } else { 1.0 };
                *out += side * (v(0) * c - v(1) * s);
            }
        }
        f
    }
}
