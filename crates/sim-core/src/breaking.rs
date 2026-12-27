//! Brechende Wellen: Walze aus Wasser auf der Vorderseite des Kamms, die mit der Welle läuft.
//!
//! Wann: Ein Kamm bricht, wenn sein Wasser schneller als 0,388 g nach unten beschleunigt
//! (Longuet-Higgins und Fox 1977, nach Hwang u. a., J. Fluid Mech. 202, 1989). In linearem Seegang ergibt
//! das die Häufigkeit exp(-α²g²/2m₄) von Srokosz (J. Phys. Oceanogr. 16, 1986; nach Xu u. a. 2000).
//!
//! Wie viel: Querschnitt π a²/4 mit der halben Wellenhöhe a (Duncan 1981 und Drazen u. a. 2008, nach
//! Mostert u. a., arXiv 2103.05851), Dicke zu Länge 0,11 (Duncan 1981, nach Guimarães u. a.,
//! doi 10.1029/2026GL122293).
//!
//! Kraft: Der Rumpf nimmt der Walze die Geschwindigkeit senkrecht zur Außenhaut, je Fläche ρ v².
use crate::math::*;
use crate::units::G;
use crate::waves::{fast_cos, Wave};
use core::f64::consts::PI;

/// Beschleunigung am Kamm beim Brechen, in g
pub const LIMIT: f64 = 0.388;
/// Dicke der Walze zu ihrer Länge
const ASPECT: f64 = 0.11;

/// Walze an einem Ort: Geschwindigkeit im Erdsystem und Dicke, null ohne Brecher
#[derive(Clone, Copy, Debug, Default)]
pub struct Roller {
    pub velocity: Vec3,
    pub thickness: f64,
}

/// Örtliche Welle aus der Hüllkurve der Teilwellen: Beschleunigung am Kamm in g
pub fn steepness(waves: &[Wave], x: f64, y: f64, t: f64) -> f64 {
    local(waves, x, y, t).0
}

/// Beschleunigung am Kamm in g, halbe Höhe, Wellenzahl, Phase (null am Kamm, davor positiv), Geschwindigkeit
fn local(waves: &[Wave], x: f64, y: f64, t: f64) -> (f64, f64, f64, f64, Vec3) {
    let (mut z, mut acc, mut num, mut dir) = ([0.0; 2], [0.0; 2], [0.0; 2], [[0.0; 2]; 2]);
    for w in waves {
        let a = w.kx * x + w.ky * y - w.omega * t + w.phase;
        for (i, p) in [w.amplitude * fast_cos(a), w.amplitude * fast_cos(a - 0.5 * PI)].into_iter().enumerate() {
            z[i] += p;
            acc[i] += w.omega * w.omega * p;
            num[i] += w.k * p;
            dir[0][i] += w.omega * w.omega * w.kx / w.k * p;
            dir[1][i] += w.omega * w.omega * w.ky / w.k * p;
        }
    }
    let size = |v: [f64; 2]| libm::hypot(v[0], v[1]);
    let (amplitude, a) = (size(z), size(acc));
    if amplitude <= 0.0 || a <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0, Vec3::ZERO);
    }
    let k = size(num) / amplitude;
    let speed = (a / amplitude).sqrt() / k;
    let to = Vec3::new(dir[0][0] * acc[0] + dir[0][1] * acc[1], dir[1][0] * acc[0] + dir[1][1] * acc[1], 0.0);
    (a / G, amplitude, k, libm::atan2(z[1], z[0]), to * (speed / to.norm().max(1e-12)))
}

/// Walze bei (x, y)
pub fn roller(waves: &[Wave], x: f64, y: f64, t: f64) -> Roller {
    let (steep, a, k, phase, velocity) = local(waves, x, y, t);
    let length = a * (0.25 * PI / ASPECT).sqrt();
    if steep < LIMIT || phase < 0.0 || phase > k * length {
        return Roller::default();
    }
    Roller { velocity, thickness: ASPECT * length }
}
