//! Seegang aus linearen Wellen (Airy) mit Wheeler-Streckung und endlicher Wassertiefe.
use crate::env::WaterSurface;
use crate::math::Vec3;
use crate::units::{G, RHO_WATER};
use core::f64::consts::PI;
use libm::{cos, exp, pow, sin, tanh};

/// Eine Elementarwelle. Laufrichtung `dir` als Kurs (0 = nach Nord).
#[derive(Clone, Copy, Debug)]
pub struct Wave {
    pub amplitude: f64,
    pub omega: f64,
    pub k: f64,
    pub dir: f64,
    pub phase: f64,
    /// k mal Laufrichtung
    pub kx: f64,
    pub ky: f64,
    /// exp(-2kh); null im tiefen Wasser
    bottom: f64,
}

/// Wellenzahl aus ω² = g k tanh(kh), Newton-Verfahren
pub fn wave_number(omega: f64, depth: f64) -> f64 {
    let deep = omega * omega / G;
    if !depth.is_finite() {
        return deep;
    }
    // Start: flaches oder tiefes Wasser, je nachdem was größer ist
    let mut k = deep.max(omega / (G * depth).sqrt());
    for _ in 0..50 {
        let t = tanh(k * depth);
        let f = G * k * t - omega * omega;
        let step = f / (G * t + G * k * depth * (1.0 - t * t));
        k -= step;
        if step.abs() < 1e-14 * k {
            break;
        }
    }
    k
}

/// JONSWAP-Spektrum S(ω), m²·s, auf Hs normiert.
///
/// Form wie DNV-RP-C205: exp(-5/4 (ω/ωp)⁻⁴), Überhöhung γ mit σ = 0,07 unter und 0,09 über
/// ωp; Vorgabe γ = 3,3. Werte geprüft an den Umsetzungen netsse (JONSWAP_DNV) und SIMA
/// (SINTEF). Die Höhe folgt nicht aus einer Näherung, sondern aus m0 = Hs²/16.
#[derive(Clone, Copy, Debug)]
pub struct Jonswap {
    pub hs: f64,
    pub tp: f64,
    pub gamma: f64,
}

impl Jonswap {
    /// `n` Frequenzen, die je den gleichen Anteil m0/n der Energie vertreten
    pub fn frequencies(&self, n: usize) -> Vec<f64> {
        let c = self.cumulative();
        (0..n).map(|i| c[c.partition_point(|p| p.1 < (i as f64 + 0.5) / n as f64)].0).collect()
    }
    fn shape(&self, omega: f64) -> f64 {
        let r = omega * self.tp / (2.0 * PI);
        let sigma = if r <= 1.0 { 0.07 } else { 0.09 };
        let d = (r - 1.0) / sigma;
        pow(r, -5.0) * exp(-1.25 * pow(r, -4.0)) * pow(self.gamma, exp(-0.5 * d * d))
    }
    /// Teilfläche 0…ω über dem Bereich 0,5…`HIGH`·ωp, normiert auf 1
    fn cumulative(&self) -> Vec<(f64, f64)> {
        const N: usize = 4000;
        let wp = 2.0 * PI / self.tp;
        let (lo, step) = (0.5 * wp, (HIGH - 0.5) * wp / N as f64);
        let mut sum = 0.0;
        let mut v = vec![(lo, 0.0)];
        for i in 0..N {
            sum += self.shape(lo + (i as f64 + 0.5) * step);
            v.push((lo + (i + 1) as f64 * step, sum));
        }
        v.iter_mut().for_each(|p| p.1 /= sum);
        v
    }
}

/// Obere Grenze des Spektrums in ωp. Kürzere Wellen sind für das Boot Rauigkeit; bei
/// 3 ωp fehlt weniger als 2 % der Energie, und die Höhe wird auf Hs normiert.
const HIGH: f64 = 3.0;

/// Gleichverteilte Zufallszahlen in [0, 1), SplitMix64 (Steele u. a. 2014). Wiederholbar.
fn random(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

const LANE: usize = 4;
type Lane = [f64; LANE];
/// Mehr Wellen nimmt `Waves::add` nicht an
pub const MAX_WAVES: usize = 128;

#[derive(Clone, Debug)]
pub struct Waves {
    pub waves: Vec<Wave>,
    /// Dieselben Wellen feldweise: Amplitude, kx, ky, k, exp(-2kh), ω, Phase
    table: Vec<[Lane; 7]>,
    pub depth: f64,
}

impl Waves {
    pub fn new(depth: f64) -> Self {
        Self { waves: vec![], table: vec![], depth }
    }

    pub fn add(&mut self, amplitude: f64, omega: f64, dir: f64, phase: f64) {
        let k = wave_number(omega, self.depth);
        let bottom = if self.depth.is_finite() { exp(-2.0 * k * self.depth) } else { 0.0 };
        let n = self.waves.len();
        assert!(n < MAX_WAVES, "höchstens {MAX_WAVES} Wellen");
        let (kx, ky) = (k * cos(dir), k * sin(dir));
        self.waves.push(Wave { amplitude, omega, k, dir, phase, kx, ky, bottom });
        if n.is_multiple_of(LANE) {
            self.table.push([[0.0; LANE]; 7]);
        }
        for (field, v) in self.table[n / LANE].iter_mut().zip([amplitude, kx, ky, k, bottom, omega, phase]) {
            field[n % LANE] = v;
        }
    }

    /// Eine Welle der Länge `length` und Amplitude `a`
    pub fn regular(a: f64, length: f64, dir: f64, depth: f64) -> Self {
        let mut w = Self::new(depth);
        let k = 2.0 * PI / length;
        let t = if depth.is_finite() { tanh(k * depth) } else { 1.0 };
        w.add(a, (G * k * t).sqrt(), dir, 0.0);
        w
    }

    /// Seegang aus `n` Wellen gleicher Energie. Jede Frequenz läuft in genau eine Richtung,
    /// sonst entstünden stehende Muster. Streuung D ∝ cos^`spread`(θ - `dir`), |θ - dir| < 90°.
    pub fn sea(s: &Jonswap, dir: f64, spread: f64, depth: f64, n: usize, mut seed: u64) -> Self {
        let mut w = Self::new(depth);
        if s.hs <= 0.0 || n == 0 {
            return w;
        }
        let energy = s.cumulative();
        // Richtungsverteilung als Teilfläche, Mitten von 180 Streifen
        let mut angles = vec![(-0.5 * PI, 0.0)];
        let mut sum = 0.0;
        for i in 0..180 {
            sum += pow(cos((i as f64 + 0.5 - 90.0) * PI / 180.0), spread);
            angles.push(((i as f64 + 1.0 - 90.0) * PI / 180.0, sum));
        }
        angles.iter_mut().for_each(|p| p.1 /= sum);
        let invert = |c: &[(f64, f64)], y: f64| {
            let i = c.partition_point(|p| p.1 < y).clamp(1, c.len() - 1);
            let (a, b) = (c[i - 1], c[i]);
            a.0 + (b.0 - a.0) * if b.1 > a.1 { (y - a.1) / (b.1 - a.1) } else { 0.5 }
        };
        // Σ a²/2 = m0 = Hs²/16
        let a = s.hs / (8.0 * n as f64).sqrt();
        // Richtungen geschichtet und gemischt: auch wenige Wellen treffen die Streuung
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            order.swap(i, (random(&mut seed) * (i + 1) as f64) as usize);
        }
        for (i, o) in order.iter().enumerate() {
            let omega = invert(&energy, (i as f64 + random(&mut seed)) / n as f64);
            let theta = invert(&angles, (*o as f64 + random(&mut seed)) / n as f64);
            w.add(a, omega, dir + theta, 2.0 * PI * random(&mut seed));
        }
        w
    }

    fn angle(w: &Wave, x: f64, y: f64, t: f64) -> f64 {
        w.kx * x + w.ky * y - w.omega * t + w.phase
    }

    /// Wheeler: die Höhe über Grund wird auf die Ruhewassertiefe gestaucht. Eingabe NED,
    /// Ergebnis nach oben positiv, null an der Oberfläche.
    fn stretch(&self, z_down: f64, eta: f64) -> f64 {
        let z = -z_down - eta;
        (if self.depth.is_finite() { z * self.depth / (self.depth + eta) } else { z }).min(0.0)
    }
}

impl Waves {
    /// Geschwindigkeit oder ihre zeitliche Ableitung
    fn orbital(&self, p: Vec3, t: f64, rate: bool) -> Vec3 {
        let z = self.stretch(p.z, self.elevation(p.x, p.y, t));
        self.waves.iter().fold(Vec3::ZERO, |v, w| {
            let a = Self::angle(w, p.x, p.y, t);
            let up = fast_exp(w.k * z);
            let (e, down) = (up / (1.0 - w.bottom), w.bottom / up / (1.0 - w.bottom));
            let (c, s) = (fast_cos(a), fast_cos(a - 0.5 * PI));
            let (c, s, u) = if rate { (s, -c, w.amplitude * w.omega * w.omega) } else { (c, s, w.amplitude * w.omega) };
            // cosh k(z+h)/sinh kh und sinh k(z+h)/sinh kh
            let (h, s) = (u * (e + down) * c, u * (e - down) * s);
            v + Vec3::new(h * w.kx / w.k, h * w.ky / w.k, -s)
        })
    }
}

/// Näherungen für die Druckintegration, dort fallen Millionen Aufrufe je Sekunde an.
/// Kosinus: Reduktion auf [-π, π] und Taylorreihe um 0 nach zweimaligem Halbieren;
/// Exponentialfunktion: 2ⁿ mal Taylorreihe. Fehler unter 1e-9, siehe Test.
#[inline(always)]
pub fn fast_cos(x: f64) -> f64 {
    const TURN: f64 = 1.0 / (2.0 * PI);
    let r = (x - nearest(x * TURN) * (2.0 * PI)) * 0.25;
    let q = r * r;
    // 1 - cos r, damit beim Verdoppeln nichts ausgelöscht wird
    let v = q * (0.5 - q * (1.0 / 24.0 - q * (1.0 / 720.0 - q * (1.0 / 40320.0 - q * (1.0 / 3628800.0)))));
    let v = v * (4.0 - 2.0 * v);
    1.0 - v * (4.0 - 2.0 * v)
}

/// Größte Summe, bei der die Nachkommastellen eines f64 gerade wegfallen: 1,5 · 2⁵²
const MAGIC: f64 = 6755399441055744.0;

/// Runden durch Addition; anders als `round` überall ein einzelner Rechenbefehl
#[inline(always)]
fn nearest(x: f64) -> f64 {
    (x + MAGIC) - MAGIC
}

/// Gültig von -700 bis 700, darunter wie -700
#[inline(always)]
pub fn fast_exp(x: f64) -> f64 {
    let x = x.max(-700.0);
    let shifted = x * core::f64::consts::LOG2_E + MAGIC;
    let r = x - (shifted - MAGIC) * core::f64::consts::LN_2;
    let p = 1.0
        + r * (1.0
            + r * (0.5
                + r * (1.0 / 6.0
                    + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0 + r * (1.0 / 5040.0 + r / 40320.0)))))));
    // die unteren Bits von `shifted` sind der ganze Exponent
    p * f64::from_bits(shifted.to_bits().wrapping_add(1023) << 52)
}

impl WaterSurface for Waves {
    fn elevation(&self, x: f64, y: f64, t: f64) -> f64 {
        self.waves.iter().map(|w| w.amplitude * fast_cos(Self::angle(w, x, y, t))).sum()
    }

    fn dynamic_pressure(&self, p: Vec3, t: f64) -> f64 {
        self.depth_and_pressure(p, t).1
    }

    fn velocity(&self, p: Vec3, t: f64) -> Vec3 {
        self.orbital(p, t, false)
    }

    fn depth_and_pressure(&self, p: Vec3, t: f64) -> (f64, f64) {
        // In Blöcken über getrennte Felder: so rechnet der Compiler mehrere Wellen zugleich
        let mut cosine = [[0.0; LANE]; MAX_WAVES / LANE];
        let cosine = &mut cosine[..self.table.len()];
        let mut eta = 0.0;
        for (c, [a, kx, ky, _, _, omega, phase]) in cosine.iter_mut().zip(&self.table) {
            let mut v: Lane = [0.0; LANE];
            for i in 0..LANE {
                v[i] = a[i] * fast_cos(kx[i] * p.x + ky[i] * p.y - omega[i] * t + phase[i]);
            }
            *c = v;
            eta += v.iter().sum::<f64>();
        }
        if p.z + eta <= 0.0 {
            return (p.z + eta, 0.0);
        }
        let z = self.stretch(p.z, eta);
        let mut sum = 0.0;
        for (c, [_, _, _, k, bottom, _, _]) in cosine.iter().zip(&self.table) {
            let mut v: Lane = [0.0; LANE];
            for i in 0..LANE {
                let up = fast_exp(k[i] * z);
                // cosh k(z+h)/cosh kh
                v[i] = c[i] * (up + bottom[i] / up) / (1.0 + bottom[i]);
            }
            sum += v.iter().sum::<f64>();
        }
        (p.z + eta, RHO_WATER * G * sum)
    }

    fn acceleration(&self, p: Vec3, t: f64) -> Vec3 {
        // ohne die Bewegung der Streckung selbst, die von zweiter Ordnung ist
        self.orbital(p, t, true)
    }

    fn components(&self) -> &[Wave] {
        &self.waves
    }
}
