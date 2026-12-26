//! Stationärer Löser und Trimmoptimierer: was ein VPP tut, mit den Kräften der
//! Simulation. Nur für Stufe A im Wasser (GZ-Kurve, Gieren gesperrt).
use crate::aero::strips::SailTrim;
use crate::env::{FlatWater, WindField};
use crate::math::*;
use crate::sim::{Component, Output, Sim, SimState};
use crate::units::{DEG, G};

#[derive(Clone, Copy, Debug)]
pub struct Steady {
    pub speed: f64,
    pub heel: f64,
    pub leeway: f64,
}

/// Restkräfte längs, quer und krängendes Moment, auf das Gewicht bezogen
fn residual(o: &Output, sim: &Sim) -> [f64; 3] {
    let w = sim.yacht.boat.hull.mass * G;
    let sum = |i: usize| -> f64 {
        Component::ALL.iter().filter(|c| sim.enabled.get(**c)).map(|c| o.track_loads[*c as usize][i]).sum()
    };
    [sum(0) / w, sum(1) / w, sum(3) / w]
}

/// Stellt den Zustand ein und lässt die Segelzirkulation einschwingen
fn place(sim: &mut Sim, wind: &impl WindField, x: &[f64; 3], lee: f64) -> Option<[f64; 3]> {
    let [v, heel, leeway] = *x;
    let gamma = sim.state.sails;
    let q = Quat::from_euler(lee * heel, 0.0, -lee * leeway);
    let nu = join(q.unrotate(Vec3::X * v), Vec3::ZERO);
    sim.state = SimState { q, nu, sails: gamma, ..SimState::at_rest() };
    sim.rest_booms(wind);
    let rig = sim.rig(wind);
    if let Some(rig) = &rig {
        sim.settle_sails(rig, wind)?;
    }
    Some(residual(&sim.output_with(&FlatWater, wind, rig.as_ref()), sim))
}

/// Gleichgewicht von Vortrieb, Seitenkraft und Krängung (Newton mit
/// Broyden-Nachführung). Kurs der Bahn ist Nord.
pub fn steady(sim: &mut Sim, wind: &impl WindField, start: &Steady) -> Option<Steady> {
    steady_from(sim, wind, start, &mut None)
}

type Jacobian = [[f64; 3]; 3];

/// `known`: Ableitungen eines nahen Falls, wird fortgeschrieben
fn steady_from(sim: &mut Sim, wind: &impl WindField, start: &Steady, known: &mut Option<Jacobian>) -> Option<Steady> {
    let lee = if wind.velocity(Vec3::new(0.0, 0.0, -10.0), 0.0).y >= 0.0 { 1.0 } else { -1.0 };
    let mut x = [start.speed, start.heel, start.leeway];
    let mut f = place(sim, wind, &x, lee)?;
    let jacobian = |sim: &mut Sim, x: &[f64; 3], f: &[f64; 3]| -> Option<Jacobian> {
        let mut j = [[0.0; 3]; 3];
        for k in 0..3 {
            let mut y = *x;
            let h = [1e-3, 1e-4, 1e-4][k];
            y[k] += h;
            let g = place(sim, wind, &y, lee)?;
            (0..3).for_each(|i| j[i][k] = (g[i] - f[i]) / h);
        }
        Some(j)
    };
    let mut j = match known.take() {
        Some(j) => j,
        None => jacobian(sim, &x, &f)?,
    };
    for it in 1..40 {
        if f.iter().all(|r| r.abs() < 1e-6) {
            *known = Some(j);
            return Some(Steady { speed: x[0], heel: x[1], leeway: x[2] });
        }
        if it % 6 == 0 {
            j = jacobian(sim, &x, &f)?;
        }
        let mut d = solve(&j, &f.map(|r| -r));
        let k = [1.0, 10.0 * DEG, 3.0 * DEG].iter().zip(d).fold(1.0f64, |k, (m, d)| k.min(m / d.abs().max(1e-12)));
        d = d.map(|v| v * k);
        x = [x[0] + d[0], x[1] + d[1], x[2] + d[2]];
        if !(0.2..12.0).contains(&x[0]) || x[1].abs() > 60.0 * DEG || x[2].abs() > 15.0 * DEG {
            return None;
        }
        let g = place(sim, wind, &x, lee)?;
        let n: f64 = d.iter().map(|v| v * v).sum();
        for i in 0..3 {
            let miss = g[i] - f[i] - (0..3).map(|k| j[i][k] * d[k]).sum::<f64>();
            (0..3).for_each(|k| j[i][k] += miss * d[k] / n);
        }
        f = g;
    }
    None
}

/// Grenzen der Trimmgrößen für die Segelstreifen: Schot Groß, Schot Fock, Twist
/// beide, Wölbung beide, RED. Setzungen nach üblicher Praxis; die Fock kann nicht
/// dichter als 8° geschotet werden, der Baum liegt bei 85° an den Wanten an.
pub const TRIM_BOUNDS: [(f64, f64); 7] = [
    (0.0, 85.0 * DEG),
    (8.0 * DEG, 85.0 * DEG),
    (0.0, 30.0 * DEG),
    (0.0, 30.0 * DEG),
    (0.04, 0.14),
    (0.04, 0.16),
    (0.5, 2.0),
];

pub fn apply(sim: &mut Sim, x: &[f64; 7]) {
    sim.controls.trim = SailTrim { sheet: [x[0], x[1], x[1]], twist: [x[2], x[3], x[3]], camber: [x[4], x[5], x[5]] };
    sim.controls.red = x[6];
}

/// Bester Trimm der Segelstreifen für höchste Fahrt. `start`: Schätzung des
/// Ergebnisses; daraus folgt der scheinbare Wind und aus diesem mehrere
/// Startwerte (dicht und bauchig bis offen, flach und gerefft).
pub fn best_sail_trim(sim: &mut Sim, wind: &impl WindField, start: &Steady) -> Option<([f64; 7], Steady)> {
    let w = wind.velocity(Vec3::new(0.0, 0.0, -10.0), 0.0);
    let awa = libm::atan2(w.y.abs(), start.speed - w.x);
    let guess = |attack: f64, twist: f64, camber: f64, red: f64| {
        let s = awa - (attack + 0.5 * twist) * DEG;
        // Die Fock steht im Aufwind des Groß und das Groß in ihrem Abwind
        [s - 3.0 * DEG, s + 4.0 * DEG, twist * DEG, twist * DEG, camber, camber, red]
    };
    let starts = [
        guess(12.0, 10.0, 0.11, 1.95),
        guess(17.0, 12.0, 0.12, 1.95),
        guess(8.0, 12.0, 0.10, 1.95),
        guess(6.0, 14.0, 0.07, 1.1),
    ];
    starts
        .iter()
        .filter_map(|x| {
            let x = core::array::from_fn(|i| x[i].clamp(TRIM_BOUNDS[i].0, TRIM_BOUNDS[i].1));
            maximize_speed(sim, wind, start, &TRIM_BOUNDS, &x, apply)
        })
        .max_by(|a, b| a.1.speed.total_cmp(&b.1.speed))
}

/// Höchste stationäre Fahrt über `N` Stellgrößen. Das Simplex wird vom Ergebnis aus
/// neu aufgespannt, bis das nichts mehr bringt.
pub fn maximize_speed<const N: usize>(
    sim: &mut Sim,
    wind: &impl WindField,
    start: &Steady,
    bounds: &[(f64, f64); N],
    x0: &[f64; N],
    set: impl Fn(&mut Sim, &[f64; N]),
) -> Option<([f64; N], Steady)> {
    let (mut last, mut known) = (*start, None);
    let mut best: Option<([f64; N], Steady)> = None;
    let mut speed = |u: &[f64; N]| -> f64 {
        // außerhalb der Grenzen: Randwert minus Abstand
        let c = u.map(|v| v.clamp(0.0, 1.0));
        let out: f64 = u.iter().zip(&c).map(|(a, b)| (a - b).abs()).sum();
        let x = core::array::from_fn(|i| bounds[i].0 + c[i] * (bounds[i].1 - bounds[i].0));
        set(sim, &x);
        let Some(s) = steady_from(sim, wind, &last, &mut known).or_else(|| steady(sim, wind, start)) else {
            return -1.0 - out;
        };
        last = s;
        if best.is_none_or(|b| s.speed > b.1.speed) {
            best = Some((x, s));
        }
        s.speed - out
    };
    let mut u: [f64; N] = core::array::from_fn(|i| (x0[i] - bounds[i].0) / (bounds[i].1 - bounds[i].0));
    let mut top = speed(&u);
    for round in 0..6 {
        let (v, f) = nelder_mead(&mut speed, &u, if round % 2 == 0 { 0.12 } else { 0.05 });
        let gain = f - top;
        (u, top) = (v, f);
        if f < 0.0 || (round > 0 && gain < 1e-3) {
            break;
        }
    }
    best
}

/// Nelder & Mead (1965) mit den üblichen Beiwerten 1, 2, ½, ½; maximiert.
fn nelder_mead<const N: usize>(f: &mut impl FnMut(&[f64; N]) -> f64, x0: &[f64; N], size: f64) -> ([f64; N], f64) {
    let mut s: Vec<([f64; N], f64)> = vec![(*x0, f(x0))];
    for i in 0..N {
        let mut x = *x0;
        x[i] += if x[i] + size > 1.0 { -size } else { size };
        s.push((x, f(&x)));
    }
    for _ in 0..60 * N {
        s.sort_by(|a, b| b.1.total_cmp(&a.1));
        if s[0].1 - s[N].1 < 1e-5 {
            break;
        }
        let mid: [f64; N] = core::array::from_fn(|i| s[..N].iter().map(|p| p.0[i]).sum::<f64>() / N as f64);
        let worst = s[N];
        let mut at = |k: f64| {
            let x = core::array::from_fn(|i| mid[i] + k * (mid[i] - worst.0[i]));
            (x, f(&x))
        };
        let r = at(1.0);
        if r.1 > s[0].1 {
            let e = at(2.0);
            s[N] = if e.1 > r.1 { e } else { r };
        } else if r.1 > s[N - 1].1 {
            s[N] = r;
        } else {
            let c = if r.1 > worst.1 { at(0.5) } else { at(-0.5) };
            if c.1 > worst.1.max(r.1) {
                s[N] = c;
            } else {
                let b = s[0].0;
                for p in &mut s[1..] {
                    p.0 = core::array::from_fn(|i| 0.5 * (p.0[i] + b[i]));
                    p.1 = f(&p.0);
                }
            }
        }
    }
    s.sort_by(|a, b| b.1.total_cmp(&a.1));
    s[0]
}
