//! Kiel und Ruder als Traglinie: je Streifen ein Hufeisenwirbel, Zirkulation als
//! verzögerter Zustand statt Iteration (Plan 5.3).
//!
//! Vereinfachungen: Nachlauf gerade in Längsrichtung in der Mittschiffsebene; Rumpf
//! als unendliche Spiegelebene an der Wurzel; freie Oberfläche ohne Einfluss.
use super::polar::Polar;
use crate::math::*;
use crate::units::{MU_WATER, RHO_WATER};
use core::f64::consts::PI;
use libm::{atan2, cos, sin};

pub const PER_FOIL: usize = 10;
/// Kiel, dann Ruder
pub const N_STRIPS: usize = 2 * PER_FOIL;
pub type Gamma = [f64; N_STRIPS];

/// Vorderkante gerade zwischen Wurzel und Spitze, Viertelpunkt je Streifen
#[derive(Clone, Copy, Debug)]
struct Strip {
    /// Viertelpunkt der Sehne im Körpersystem
    pos: Vec3,
    chord: f64,
    dz: f64,
}

/// Geometrie einer Flosse: Tiefe der Wurzel, Spannweite, Sehne und Lage des
/// Viertelpunkts über dem Spannweitenanteil 0…1
pub struct Planform<'a> {
    pub root: f64,
    pub span: f64,
    pub chord: &'a dyn Fn(f64) -> f64,
    pub quarter_x: &'a dyn Fn(f64) -> f64,
}

#[derive(Clone, Debug)]
pub struct Strips {
    strips: [Strip; N_STRIPS],
    /// Abwind an Streifen i je Zirkulation von Streifen j, 1/m
    influence: [[f64; N_STRIPS]; N_STRIPS],
    polars: [Polar; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct StripLoads {
    /// Lasten um O im Körpersystem: Kiel, Ruder
    pub load: [Vec6; 2],
    pub gamma_rate: Gamma,
}

impl Strips {
    pub fn new(keel: &Planform, rudder: &Planform, polars: [Polar; 2]) -> Self {
        let mut strips = [Strip { pos: Vec3::ZERO, chord: 0.0, dz: 0.0 }; N_STRIPS];
        let mut edges = [(0.0, 0.0); N_STRIPS];
        for (k, p) in [keel, rudder].into_iter().enumerate() {
            // Gleiche Streifen; die Spitze ist um ein Viertel Streifen eingerückt
            // (Katz & Plotkin, Low-Speed Aerodynamics), das verbessert die
            // Randbedingung an der Spitze deutlich
            let dz = p.span / (PER_FOIL as f64 + 0.25);
            for i in 0..PER_FOIL {
                let mid = dz * (i as f64 + 0.5);
                let s = mid / p.span;
                // Streifenfläche auf volle Spannweite bezogen
                strips[k * PER_FOIL + i] = Strip {
                    pos: Vec3::new((p.quarter_x)(s), 0.0, p.root + mid),
                    chord: (p.chord)(s),
                    dz: p.span / PER_FOIL as f64,
                };
                edges[k * PER_FOIL + i] = (p.root + dz * i as f64, p.root + dz * (i + 1) as f64);
            }
        }
        let influence = core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                let same = i / PER_FOIL == j / PER_FOIL;
                let (z1, z2) = edges[j];
                let root = if j < PER_FOIL { keel.root } else { rudder.root };
                // Wirbelkern nur zwischen den Flossen: halbe Streifenbreite
                let core = if same { 0.0 } else { 0.5 * (z2 - z1) };
                let d = if same { 0.0 } else { strips[j].pos.x - strips[i].pos.x };
                let z = strips[i].pos.z;
                horseshoe(d, z, z1, z2, core) + horseshoe(d, z, 2.0 * root - z2, 2.0 * root - z1, core)
            })
        });
        Self { strips, influence, polars }
    }

    /// Flügel an der Kielspitze: Bei gleicher Last sinken Abwind und induzierter
    /// Widerstand mit dem Quadrat der wirksamen Spannweite
    pub fn extend_keel(&mut self, factor: f64) {
        for row in &mut self.influence[..PER_FOIL] {
            row[..PER_FOIL].iter_mut().for_each(|a| *a /= factor * factor);
        }
    }

    /// Lasten und Zirkulationsänderung. `flow` liefert die Geschwindigkeit eines
    /// Körperpunkts gegenüber dem Wasser (Körperachsen), `wet` den getauchten
    /// Anteil eines Streifens. Ruderwinkel positiv = Boot dreht nach Steuerbord.
    /// `min_tau`: untere Grenze der Verzögerung.
    pub fn evaluate(
        &self,
        gamma: &Gamma,
        rudder: f64,
        flow: impl Fn(Vec3) -> Vec3,
        wet: impl Fn(Vec3, f64) -> f64,
        min_tau: f64,
    ) -> StripLoads {
        let mut out = StripLoads { load: [[0.0; 6]; 2], gamma_rate: [0.0; N_STRIPS] };
        for (i, s) in self.strips.iter().enumerate() {
            let k = i / PER_FOIL;
            let v = flow(s.pos);
            // Der Nachlauf geht mit der Strömung: rückwärts angeströmt liegt er vor der
            // Flosse und der Abwind kehrt sich um, quer angeströmt gibt es keinen
            let wake = v.x / (v.x * v.x + v.y * v.y).sqrt().max(1e-9);
            let w = wake * self.influence[i].iter().zip(gamma).map(|(a, g)| a * g).sum::<f64>();
            let (vx, vy) = (v.x, v.y - w);
            let speed = (vx * vx + vy * vy).sqrt();
            let mut alpha = atan2(vy, vx) + if k == 1 { rudder } else { 0.0 };
            if alpha > PI {
                alpha -= 2.0 * PI;
            } else if alpha < -PI {
                alpha += 2.0 * PI;
            }
            let (cl, cd) = self.polars[k].eval(speed * s.chord * RHO_WATER / MU_WATER, alpha);
            let wet = wet(s.pos, s.dz);
            // Verzögerung c/V (Plan 5.3)
            let rate = (speed / s.chord).min(1.0 / min_tau);
            out.gamma_rate[i] = (0.5 * speed * s.chord * cl * wet - gamma[i]) * rate;

            // Auftrieb senkrecht zur örtlichen Anströmung inklusive Abwind: der
            // induzierte Widerstand entsteht daraus von selbst
            let lift = RHO_WATER * gamma[i] * s.dz;
            let drag = 0.5 * RHO_WATER * speed * s.chord * cd * s.dz * wet;
            let f = Vec3::new(lift * vy - drag * vx, -lift * vx - drag * vy, 0.0);
            out.load[k] = add6(&out.load[k], &join(f, s.pos.cross(f)));
        }
        out
    }

    /// Bezugsfläche aus den Streifen: Kiel, Ruder
    pub fn areas(&self) -> [f64; 2] {
        let a = |s: &[Strip]| s.iter().map(|s| s.chord * s.dz).sum();
        [a(&self.strips[..PER_FOIL]), a(&self.strips[PER_FOIL..])]
    }
}

/// Abwind eines Hufeisenwirbels der Stärke 1 (Biot-Savart) an der Höhe `z`, um `d`
/// hinter dem gebundenen Wirbel, der von `z1` bis `z2` reicht.
pub(crate) fn horseshoe(d: f64, z: f64, z1: f64, z2: f64, core: f64) -> f64 {
    let inv = |h: f64| h / (h * h + core * core);
    let (h1, h2) = (z - z1, z2 - z);
    let r = |h: f64| (d * d + h * h + core * core).sqrt();
    let trailing = inv(h1) * (1.0 + d / r(h1)) + inv(h2) * (1.0 + d / r(h2));
    let bound = if d == 0.0 { 0.0 } else { inv(d) * (h1 / r(h1) + h2 / r(h2)) };
    (trailing + bound) / (4.0 * PI)
}

/// Dreht einen Ruderbefehl in eine begrenzte Stellgeschwindigkeit um.
pub fn rudder_rate(command: f64, angle: f64) -> f64 {
    use crate::control::{MAX_RUDDER, MAX_RUDDER_RATE, RUDDER_LAG};
    ((command.clamp(-MAX_RUDDER, MAX_RUDDER) - angle) / RUDDER_LAG).clamp(-MAX_RUDDER_RATE, MAX_RUDDER_RATE)
}

/// Halber elliptischer Flügel mit Wurzelsehne `c0` (für die Verifikation)
pub fn elliptic_chord(c0: f64) -> impl Fn(f64) -> f64 {
    move |s| c0 * cos(libm::asin(s.min(1.0))).max(sin(1e-6))
}
