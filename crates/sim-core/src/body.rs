//! Massenmatrix um O, Coriolis-Terme, Zwangsbedingungen, RK4.
use crate::aero::strips::{SailGamma, N_SAIL, SAILS};
use crate::foil::strips::{Gamma, N_STRIPS};
use crate::math::*;
use crate::seakeeping::{Memory, N_MEMORY};
use libm::log;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    /// Lage von O in der Welt (NED), m
    pub pos: Vec3,
    pub q: Quat,
    /// [u, v, w, p, q, r] im Körpersystem
    pub nu: Vec6,
    /// Zirkulation je Streifen, m²/s
    pub gamma: Gamma,
    /// Ruderwinkel, rad, positiv = dreht nach Steuerbord
    pub rudder: f64,
    /// Integralanteil des Autopiloten, rad
    pub pilot: f64,
    /// Zirkulation der Segelstreifen, m²/s
    pub sails: SailGamma,
    /// Winkel am Unterliek, Groß, Fock und Code 0, rad; positiv = nach Steuerbord
    pub boom: [f64; SAILS],
    /// Gedächtnis der abgestrahlten Wellen (M7)
    pub memory: Memory,
    /// Geglättet für Seegang: Fahrt durchs Wasser, Senkrechtgeschwindigkeit im Körper, dazu Quer- und
    /// Senkrechtgeschwindigkeit gegen das Wasser, m/s
    pub slow: [f64; 4],
}

impl Default for State {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            q: Quat::default(),
            nu: [0.0; 6],
            gamma: [0.0; N_STRIPS],
            rudder: 0.0,
            pilot: 0.0,
            sails: [0.0; N_SAIL],
            boom: [0.0; SAILS],
            memory: [0.0; N_MEMORY],
            slow: [0.0; 4],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Derivative {
    pos: Vec3,
    q: Quat,
    nu: Vec6,
    pub gamma: Gamma,
    pub rudder: f64,
    pub pilot: f64,
    pub sails: SailGamma,
    pub boom: [f64; SAILS],
    pub memory: Memory,
    pub slow: [f64; 4],
}

impl State {
    pub fn derivative(&self, accel: Vec6) -> Derivative {
        let (v, w) = split(&self.nu);
        Derivative {
            pos: self.q.rotate(v),
            q: self.q.rate(w),
            nu: accel,
            gamma: [0.0; N_STRIPS],
            rudder: 0.0,
            pilot: 0.0,
            sails: [0.0; N_SAIL],
            boom: [0.0; SAILS],
            memory: [0.0; N_MEMORY],
            slow: [0.0; 4],
        }
    }
    fn advance(&self, k: f64, d: &Derivative) -> Self {
        Self {
            pos: self.pos + d.pos * k,
            q: self.q.axpy(k, d.q),
            nu: add6(&self.nu, &scale6(&d.nu, k)),
            gamma: core::array::from_fn(|i| self.gamma[i] + k * d.gamma[i]),
            rudder: self.rudder + k * d.rudder,
            pilot: self.pilot + k * d.pilot,
            sails: core::array::from_fn(|i| self.sails[i] + k * d.sails[i]),
            boom: core::array::from_fn(|i| self.boom[i] + k * d.boom[i]),
            memory: core::array::from_fn(|i| self.memory[i] + k * d.memory[i]),
            slow: core::array::from_fn(|i| self.slow[i] + k * d.slow[i]),
        }
    }
}

/// Klassisches RK4, Quaternion danach normiert.
pub fn rk4(s: &State, dt: f64, mut f: impl FnMut(&State) -> Derivative) -> State {
    let k1 = f(s);
    let k2 = f(&s.advance(0.5 * dt, &k1));
    let k3 = f(&s.advance(0.5 * dt, &k2));
    let k4 = f(&s.advance(dt, &k3));
    let mut n = *s;
    for (k, w) in [(&k1, 1.0), (&k2, 2.0), (&k3, 2.0), (&k4, 1.0)] {
        n = n.advance(dt * w / 6.0, k);
    }
    n.q = n.q.normalized();
    n
}

/// Beitrag einer gerichteten Masse `m` am Ort `r`, wirksam nur längs `n`:
/// m · g gᵀ mit g = (n, r×n). Damit bleibt jede Summe symmetrisch und ≥ 0.
pub fn add_mass_element(a: &mut Mat6, m: f64, r: Vec3, n: Vec3) {
    let g = join(n, r.cross(n));
    for i in 0..6 {
        for j in 0..6 {
            a[i][j] += m * g[i] * g[j];
        }
    }
}

/// Starrkörper-Massenmatrix um O; `inertia` sind Hauptträgheiten um den Schwerpunkt.
pub fn rigid_mass(m: f64, cog: Vec3, inertia: [f64; 3]) -> Mat6 {
    let mut a = [[0.0; 6]; 6];
    for n in [Vec3::X, Vec3::Y, Vec3::Z] {
        add_mass_element(&mut a, m, cog, n);
    }
    for i in 0..3 {
        a[3 + i][3 + i] += inertia[i];
    }
    a
}

/// C(ν)ν aus Kirchhoffs Gleichungen, gültig für jede symmetrische Massenmatrix.
/// Enthält bei Zusatzmassen das Munk-Moment.
pub fn kirchhoff(m: &Mat6, nu: &Vec6) -> Vec6 {
    let (p, h) = split(&mul6(m, nu));
    let (v, w) = split(nu);
    join(w.cross(p), w.cross(h) + v.cross(p))
}

pub fn energy(m: &Mat6, nu: &Vec6) -> f64 {
    0.5 * dot6(nu, &mul6(m, nu))
}

/// Impuls und Drehimpuls um den Weltursprung.
pub fn world_momentum(m: &Mat6, s: &State) -> (Vec3, Vec3) {
    let (p, h) = split(&mul6(m, &s.nu));
    let p = s.q.rotate(p);
    (p, s.q.rotate(h) + s.pos.cross(p))
}

/// Längs-Zusatzmassenbeiwert k1 eines gestreckten Rotationsellipsoids mit den
/// Halbachsen a > b. Lamb, Hydrodynamics (6. Aufl.), §114.
pub fn spheroid_k1(a: f64, b: f64) -> f64 {
    let e2 = 1.0 - (b / a) * (b / a);
    let e = e2.sqrt();
    let alpha = 2.0 * (1.0 - e2) / (e2 * e) * (0.5 * log((1.0 + e) / (1.0 - e)) - e);
    alpha / (2.0 - alpha)
}

/// Gesperrte Freiheitsgrade, bezogen auf den Horizont (nicht auf den gekrängten
/// Körper): sonst würde ein gekrängtes, driftendes Boot aus dem Wasser steigen.
#[derive(Clone, Copy, Debug, Default)]
pub struct Locks {
    pub heave: bool,
    pub pitch: bool,
    /// Gierrate wird vorgegeben statt berechnet.
    pub yaw: bool,
}

/// Rückführung der Zwangsbedingungen gegen Integrationsdrift (Baumgarte), 1/s.
/// Rein numerisch: schnell gegenüber dem Boot, langsam gegenüber dem Zeitschritt.
const STAB: f64 = 5.0;

/// Löst M ν̇ = rhs + Gᵀλ mit G ν̇ = Vorgabe. Liefert ν̇ und die Reaktionen
/// λ = (Vertikalkraft N, Stampfmoment N·m, Giermoment N·m).
pub fn constrained_accel(m: &Mat6, rhs: &Vec6, s: &State, locks: &Locks, yaw_rate: f64) -> (Vec6, [f64; 3]) {
    let (v, w) = split(&s.nu);
    let (_, pitch, _) = s.q.to_euler();
    let fwd = s.q.rotate(Vec3::X);
    // waagerechte Querachse, Drehachse des Stampfens
    let n = (fwd.x * fwd.x + fwd.y * fwd.y).sqrt();
    let lat = Vec3::new(-fwd.y / n, fwd.x / n, 0.0);
    let w_world = s.q.rotate(w);
    let yaw_dot = w_world.z;
    let lat_dot = Vec3::new(-lat.y, lat.x, 0.0) * yaw_dot;

    let down_b = s.q.unrotate(Vec3::Z);
    let lat_b = s.q.unrotate(lat);
    let rows = [
        // ż = e_z·R v,  d/dt: e_z·R(ω×v)
        (
            locks.heave,
            join(down_b, Vec3::ZERO),
            -down_b.dot(w.cross(v)) - 2.0 * STAB * down_b.dot(v) - STAB * STAB * s.pos.z,
        ),
        // θ̇ = lat·R ω
        (locks.pitch, join(Vec3::ZERO, lat_b), -lat_dot.dot(w_world) - 2.0 * STAB * lat_b.dot(w) - STAB * STAB * pitch),
        // ψ̇ = e_z·R ω
        (locks.yaw, join(Vec3::ZERO, down_b), -2.0 * STAB * (yaw_dot - yaw_rate)),
    ];

    let mut a = [[0.0; 9]; 9];
    let mut b = [0.0; 9];
    for i in 0..6 {
        a[i][..6].copy_from_slice(&m[i]);
        b[i] = rhs[i];
    }
    for (k, (active, g, target)) in rows.iter().enumerate() {
        if *active {
            for i in 0..6 {
                a[i][6 + k] = -g[i];
                a[6 + k][i] = g[i];
            }
            b[6 + k] = *target;
        } else {
            a[6 + k][6 + k] = 1.0;
        }
    }
    let x = solve(&a, &b);
    ([x[0], x[1], x[2], x[3], x[4], x[5]], [x[6], x[7], x[8]])
}
