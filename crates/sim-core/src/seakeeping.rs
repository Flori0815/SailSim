//! Strahlung und Beugung des Rumpfs aus Capytaine (tools/seakeeping.py).
//!
//! Cummins-Gleichung mit Zustandsraum statt Faltung: ẋ = p x + ν je Pol, Kraft = -Σ C x.
//! Das Feld von Capytaine gilt ohne Fahrt. Die Fahrt kommt nach Salvesen, Tuck und Faltinsen (1970)
//! dazu, Form wie bei Bordogna (TU Delft 2013, Anhang A.1): Kraft = -(∂/∂t - U ∂/∂x) des Impulses.
//! Die Geschwindigkeiten gelten im Körpersystem (Anstellwinkel durch Stampfen zählt als Tauchen), der
//! Impuls quer zur Fahrt gibt ein Moment (`momentum`; bei unendlicher Frequenz das Munk-Moment in
//! `sim.rs`), und die Beugung gilt bei der Begegnungsfrequenz.
use crate::breaking::Roller;
use crate::env::WaterSurface;
use crate::math::*;
use crate::units::{DEG, G, RHO_WATER};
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
    /// Dasselbe für den Impuls: ∫ der Kraft über die Zeit
    p: [Mat6; 2],
}

/// Abschnitt der Wasserlinie mit der Höhe der eigenen Wellen des Boots
#[derive(Clone, Debug)]
struct Station {
    /// Punkt auf der Konstruktionswasserlinie
    r: Vec3,
    /// Äußere Normale mal Länge, waagerecht auf eins bezogen: Fläche je Meter Höhe
    n: Vec3,
    freeboard: f64,
    draft: f64,
    /// Wasserhöhe je Pol aus der Bewegung, wie `Pole::c`; dann dasselbe je m/s Fahrt
    radiated: [[[Vec6; 2]; N_POLES]; 2],
    /// [ω][Richtung][Fahrt] = (Re, Im) der gebeugten Welle je Meter Amplitude, Phase gegen
    /// die ankommende Welle am selben Ort
    diffracted: Vec<Vec<Vec<[f64; 2]>>>,
}

/// Wasser an einem Abschnitt der Wasserlinie: ankommende Welle und gebeugte Welle, m
pub type Level = (f64, f64);

/// ∫ des Drucks über die Höhe, geteilt durch ρg, für Wasser bis `z` über der
/// Konstruktionswasserlinie; der lineare Anteil unter ihr ist abgezogen. ½ z², solange das
/// Wasser zwischen Deck und Unterkante des Rumpfs steht, darüber hinaus nur noch linear.
fn head(z: f64, freeboard: f64, draft: f64) -> f64 {
    let limit = if z > 0.0 { freeboard } else { draft };
    let z = z.abs();
    if z < limit {
        0.5 * z * z
    } else {
        limit * (z - 0.5 * limit)
    }
}

/// Stützstelle (rechts) und Anteil
fn locate(v: &[f64], x: f64) -> (usize, f64) {
    let i = v.partition_point(|a| *a < x).clamp(1, v.len() - 1);
    (i, ((x - v[i - 1]) / (v[i] - v[i - 1])).clamp(0.0, 1.0))
}

/// Eine Elementarwelle, eingeordnet in eine Tabelle der Beugung
struct Term {
    /// Stützstellen (rechts) und Anteile für ω und Richtung
    i: usize,
    a: f64,
    j: usize,
    b: f64,
    /// Phase an O und Amplitude
    theta: f64,
    size: f64,
    /// Wellenzahl längs und quer zum Boot
    kx: f64,
    ky: f64,
    /// Welle von der anderen Seite: gespiegelt gerechnet
    mirrored: bool,
}

impl Term {
    fn mix(&self, theta: f64, g: impl Fn(usize, usize) -> [f64; 2]) -> f64 {
        let (i, j, a, b) = (self.i, self.j, self.a, self.b);
        let (p, q, r, s) = (g(i - 1, j - 1), g(i - 1, j), g(i, j - 1), g(i, j));
        let v = |k: usize| (1.0 - a) * ((1.0 - b) * p[k] + b * q[k]) + a * ((1.0 - b) * r[k] + b * s[k]);
        (v(0) * cos(theta) - v(1) * sin(theta)) * self.size
    }
}

#[derive(Clone, Debug)]
pub struct Seakeeping {
    /// Zusatzmasse des Rumpfs bei unendlicher Frequenz
    pub added_mass: Mat6,
    poles: [Pole; N_POLES],
    beta: Vec<f64>,
    omega: Vec<f64>,
    speed: Vec<f64>,
    /// [ω][Richtung][Fahrt][Freiheitsgrad] = (Re, Im) je Meter Amplitude
    force: Vec<Vec<Vec<[[f64; 2]; 6]>>>,
    /// Erst Steuerbord, dann in gleicher Folge Backbord; leer ohne Daten
    stations: Vec<Station>,
    /// Stützstellen von `Station::diffracted`: ω, Richtung, Fahrt
    line: [Vec<f64>; 3],
}

impl Seakeeping {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut s = Self {
            added_mass: [[0.0; 6]; 6],
            poles: Default::default(),
            beta: vec![],
            omega: vec![],
            speed: vec![],
            force: vec![],
            stations: vec![],
            line: Default::default(),
        };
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
                "speed" => s.speed = v,
                "beta" => s.beta = v.iter().map(|b| b * DEG).collect(),
                "diffraction" if v.len() == 1 + 12 * s.beta.len() * s.speed.len() => {
                    s.omega.push(v[0]);
                    let one = |c: &[f64]| core::array::from_fn(|i| [c[2 * i], c[2 * i + 1]]);
                    let nu = s.speed.len();
                    s.force.push(v[1..].chunks(12 * nu).map(|b| b.chunks(12).map(one).collect()).collect());
                }
                "lineomega" if v.len() > 1 => s.line[0] = v,
                "linebeta" if v.len() > 1 => s.line[1] = v.iter().map(|b| b * DEG).collect(),
                "linespeed" if v.len() > 1 => s.line[2] = v,
                "station"
                    if s.line.iter().all(|l| !l.is_empty())
                        && v.len() == 7 + 24 * N_POLES + 2 * s.line.iter().map(Vec::len).product::<usize>() =>
                {
                    let (rad, dif) = v[7..].split_at(24 * N_POLES);
                    let (nb, nu) = (s.line[1].len(), s.line[2].len());
                    s.stations.push(Station {
                        r: Vec3::new(v[0], v[1], 0.0),
                        n: Vec3::new(v[2], v[3], v[4]),
                        freeboard: v[5],
                        draft: v[6],
                        radiated: core::array::from_fn(|u| {
                            core::array::from_fn(|p| {
                                core::array::from_fn(|k| {
                                    core::array::from_fn(|m| rad[12 * (N_POLES * u + p) + 2 * m + k])
                                })
                            })
                        }),
                        diffracted: dif
                            .chunks(2 * nb * nu)
                            .map(|w| w.chunks(2 * nu).map(|b| b.chunks(2).map(|c| [c[0], c[1]]).collect()).collect())
                            .collect(),
                    });
                }
                _ => return Err(format!("Seegangsdaten: unerwartete Zeile „{key}“")),
            }
        }
        // Gleichförmige Fahrt hebt kein Wasser. Die Datei erfüllt das nur bis auf die gerundeten
        // Stellen; der Rest wird auf dem kürzesten Weg abgezogen
        let steady = s.poles.map(|p| {
            let n = p.re * p.re + p.im * p.im;
            [-2.0 * p.re / n, -2.0 * p.im / n]
        });
        let norm: f64 = steady.iter().flatten().map(|z| z * z).sum();
        for table in s.stations.iter_mut().flat_map(|x| &mut x.radiated) {
            for m in 0..6 {
                let rest: f64 = table.iter().zip(&steady).map(|(c, z)| c[0][m] * z[0] + c[1][m] * z[1]).sum();
                for (c, z) in table.iter_mut().zip(&steady) {
                    c[0][m] -= rest * z[0] / norm;
                    c[1][m] -= rest * z[1] / norm;
                }
            }
        }
        // Kraft Σ c/(s-p), Impuls dieselbe Kraft durch s. Weil Σ c/p = 0 ist (gleichförmige Fahrt strahlt
        // nicht), bleibt Σ (c/p)/(s-p). Der Rest aus gerundeten Stellen wird wie oben abgezogen
        for i in 0..6 {
            for j in 0..6 {
                let rest: f64 =
                    s.poles.iter().zip(&steady).map(|(p, z)| p.c[0][i][j] * z[0] + p.c[1][i][j] * z[1]).sum();
                for (p, z) in s.poles.iter_mut().zip(&steady) {
                    let c = [0, 1].map(|k| p.c[k][i][j] - rest * z[k] / norm);
                    let n = p.re * p.re + p.im * p.im;
                    p.p[0][i][j] = (c[0] * p.re + c[1] * p.im) / n;
                    p.p[1][i][j] = (c[1] * p.re - c[0] * p.im) / n;
                }
            }
        }
        if !s.stations.len().is_multiple_of(2) {
            return Err("Wasserlinie: Backbord und Steuerbord ungleich".into());
        }
        if n != N_POLES
            || s.omega.len() < 2
            || s.beta.len() < 2
            || s.speed.len() < 2
            || s.poles.iter().any(|p| p.re >= 0.0)
        {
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

    /// Impuls aus dem Gedächtnis bei gleichförmiger Bewegung mit 1 m/s in Richtung `m`: A(0) - A(∞)
    pub fn still(&self, m: usize) -> f64 {
        let one = |p: &Pole| -2.0 * (p.p[0][m][m] * p.re + p.p[1][m][m] * p.im) / (p.re * p.re + p.im * p.im);
        self.poles.iter().map(one).sum()
    }

    /// Impuls des Wassers aus dem Gedächtnis `x`, ohne den Anteil der Zusatzmasse bei unendlicher Frequenz
    pub fn momentum(&self, x: &Memory) -> Vec6 {
        let mut out = [0.0; 6];
        for (n, p) in self.poles.iter().enumerate() {
            let re = core::array::from_fn(|m| 2.0 * x[12 * n + 2 * m]);
            let im = core::array::from_fn(|m| -2.0 * x[12 * n + 2 * m + 1]);
            out = add6(&out, &add6(&mul6(&p.p[0], &re), &mul6(&p.p[1], &im)));
        }
        out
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

    /// Wellen im Bereich einer Tabelle über ω und Richtung, bezogen auf O bei (x, y)
    fn terms<'a>(
        omegas: &'a [f64],
        betas: &'a [f64],
        waves: &'a [Wave],
        (x, y, yaw): (f64, f64, f64),
        t: f64,
    ) -> impl Iterator<Item = Term> + 'a {
        waves.iter().filter_map(move |w| {
            // Die Wellenlänge zählt, nicht die Frequenz: in flachem Wasser die des
            // tiefen Wassers mit gleicher Wellenzahl
            let omega = (G * w.k).sqrt();
            let (lo, hi) = (omegas[0], omegas[omegas.len() - 1]);
            // Unter dem Bereich ∝ ω² (Kraft folgt der Wasserbeschleunigung). Darüber
            // bis 1,2-fach ausgeblendet (Setzung): dort bleibt Froude-Krylov allein.
            let fade = if omega < lo {
                (omega / lo) * (omega / lo)
            } else {
                ((1.2 * hi - omega) / (0.2 * hi)).clamp(0.0, 1.0)
            };
            if fade == 0.0 {
                return None;
            }
            let chi = libm::remainder(w.dir - yaw, 2.0 * core::f64::consts::PI);
            let ((i, a), (j, b)) = (locate(omegas, omega), locate(betas, chi.abs()));
            let theta = w.kx * x + w.ky * y - w.omega * t + w.phase;
            let (kx, ky) = (w.k * cos(chi), w.k * sin(chi));
            Some(Term { i, a, j, b, theta, size: w.amplitude * fade, kx, ky, mirrored: chi < 0.0 })
        })
    }

    /// Beugungskraft aller Wellen im Körpersystem bei der Fahrt `speed`, bezogen auf O bei (x, y)
    pub fn diffraction(&self, waves: &[Wave], (x, y, yaw): (f64, f64, f64), speed: f64, t: f64) -> Vec6 {
        let mut f = [0.0; 6];
        let (u, c) = locate(&self.speed, speed);
        for w in Self::terms(&self.omega, &self.beta, waves, (x, y, yaw), t) {
            for (d, out) in f.iter_mut().enumerate() {
                // Welle von der anderen Seite: Querkraft, Roll- und Giermoment drehen um
                let side = if d % 2 == 1 && w.mirrored { -1.0 } else { 1.0 };
                *out += side
                    * w.mix(w.theta, |i, j| {
                        let f = &self.force[i][j];
                        core::array::from_fn(|k| (1.0 - c) * f[u - 1][d][k] + c * f[u][d][k])
                    });
            }
        }
        f
    }

    pub fn has_waterline(&self) -> bool {
        !self.stations.is_empty()
    }

    /// Ankommende und gebeugte Welle an jedem Abschnitt der Wasserlinie bei der Fahrt `speed`
    pub fn levels(&self, water: &impl WaterSurface, pos: Vec3, q: Quat, speed: f64, t: f64) -> Vec<Level> {
        let n = self.stations.len();
        let mut out: Vec<Level> = self
            .stations
            .iter()
            .map(|s| {
                let p = pos + q.rotate(s.r);
                (water.elevation(p.x, p.y, t), 0.0)
            })
            .collect();
        if n > 0 {
            let yaw = q.to_euler().2;
            let [omegas, betas, speeds] = &self.line;
            let (u, c) = locate(speeds, speed);
            for w in Self::terms(omegas, betas, water.components(), (pos.x, pos.y, yaw), t) {
                for (i, o) in out.iter_mut().enumerate() {
                    let s = &self.stations[if w.mirrored { (i + n / 2) % n } else { i }];
                    let at = self.stations[i].r;
                    o.1 += w.mix(w.theta + w.kx * at.x + w.ky * at.y, |i, j| {
                        let d = &s.diffracted[i][j];
                        core::array::from_fn(|k| (1.0 - c) * d[u - 1][k] + c * d[u][k])
                    });
                }
            }
        }
        out
    }

    /// Höhe der abgestrahlten Wellen an jedem Abschnitt aus dem Gedächtnis `x`:
    /// ζ = -(∂φ/∂t - U ∂φ/∂x)/g
    pub fn radiated(&self, x: &Memory, speed: f64) -> Vec<f64> {
        let one = |s: &Station| {
            let mut z = 0.0;
            for (n, (c, d)) in s.radiated[0].iter().zip(&s.radiated[1]).enumerate() {
                for m in 0..6 {
                    let c = [c[0][m] + speed * d[0][m], c[1][m] + speed * d[1][m]];
                    let i = 12 * n + 2 * m;
                    z += c[0] * 2.0 * x[i] - c[1] * 2.0 * x[i + 1];
                }
            }
            z
        };
        self.stations.iter().map(one).collect()
    }

    /// Eigene Wellen des Boots je Abschnitt der Wasserlinie, gebeugt und abgestrahlt
    pub fn own(&self, levels: &[Level], x: &Memory, speed: f64) -> Vec<f64> {
        self.radiated(x, speed).iter().zip(levels).map(|(r, l)| r + l.1).collect()
    }

    /// Eigene Wellen bei `x` an Steuerbord und Backbord; vor und hinter der Wasserlinie
    /// gilt der Wert am Ende
    pub fn own_at(&self, own: &[f64], x: f64) -> [f64; 2] {
        let half = &self.stations[..self.stations.len() / 2];
        if half.len() < 2 {
            return [0.0; 2];
        }
        let i = half.partition_point(|s| s.r.x < x).clamp(1, half.len() - 1);
        let f = ((x - half[i - 1].r.x) / (half[i].r.x - half[i - 1].r.x)).clamp(0.0, 1.0);
        [0, half.len()].map(|k| own[k + i - 1] * (1.0 - f) + own[k + i] * f)
    }

    /// Punkte der Wasserlinie im Körpersystem
    pub fn waterline_points(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.stations.iter().map(|s| s.r)
    }

    /// Stoß der Walzen brechender Wellen gegen den Rumpf: Die Walze liegt auf der Oberfläche und verliert
    /// an der Außenhaut ihre Geschwindigkeit senkrecht zu ihr, F = ρ v² je Fläche. `nu`: Bewegung des Boots
    pub fn rollers(&self, pos: Vec3, q: Quat, nu: &Vec6, levels: &[Level], own: &[f64], rollers: &[Roller]) -> Vec6 {
        let (mut f, (v, w)) = ([0.0; 6], split(nu));
        for (((s, l), own), roller) in self.stations.iter().zip(levels).zip(own).zip(rollers) {
            if roller.thickness <= 0.0 {
                continue;
            }
            let height = (pos + q.rotate(s.r)).z + l.0 + own;
            let (low, high) = (height.max(-s.draft), (height + roller.thickness).min(s.freeboard));
            let normal = s.n * (1.0 / s.n.norm());
            let r = Vec3::new(s.r.x, s.r.y, -0.5 * (low + high));
            let closing = (v + w.cross(r) - q.unrotate(roller.velocity)).dot(normal);
            if high > low && closing > 0.0 {
                let force = s.n * (-RHO_WATER * closing * closing * (high - low));
                f = add6(&f, &join(force, r.cross(force)));
            }
        }
        f
    }

    /// Druck der eigenen Wellen zwischen Konstruktionswasserlinie und wirklicher Oberfläche.
    ///
    /// Die Druckintegration reicht nur bis zur ankommenden Welle, Strahlung und Beugung nur bis
    /// zur Konstruktionswasserlinie. Es fehlt die Fläche, die das Boot durch eigene Wellen
    /// zusätzlich benetzt oder freilegt: ½ρg ζ² je Meter Wasserlinie mit der Höhe ζ über der
    /// Linie am Rumpf, abzüglich desselben Terms ohne eigene Wellen. Im Mittel ist das der
    /// Wasserlinienterm des Zusatzwiderstands (docs/validierung.md, M7).
    pub fn waterline(&self, pos: Vec3, q: Quat, levels: &[Level], own: &[f64]) -> Vec6 {
        let mut f = [0.0; 6];
        for ((s, l), own) in self.stations.iter().zip(levels).zip(own) {
            let depth = (pos + q.rotate(s.r)).z + l.0;
            let g = |z: f64| head(z, s.freeboard, s.draft);
            let force = s.n * (-RHO_WATER * G * (g(depth + own) - g(depth)));
            f = add6(&f, &join(force, s.r.cross(force)));
        }
        f
    }
}
