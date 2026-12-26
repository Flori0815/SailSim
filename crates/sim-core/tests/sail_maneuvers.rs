//! M4: Wende und Halse mit Segelstreifen in allen sechs Freiheitsgraden.
mod common;
use common::*;
use sim_core::aero::strips::SailTrim;
use sim_core::env::{FlatWater, LogWind};
use sim_core::sim::*;
use sim_core::trim::*;
use sim_core::units::{DEG, REF_KNOT};

struct Run {
    before: Output,
    after: Output,
    slowest: f64,
    /// größte Änderung einer Beschleunigung je Schritt
    jump: f64,
    boom: [f64; 3],
}

/// 60 s Anlauf bei TWS 10 kn, dann Kurswechsel mit Schoten `during`, nach 15 s wieder `sheet`
fn maneuver(twa: f64, turn: f64, sheet: [f64; 2], during: [f64; 2], dt: f64) -> Run {
    let wind = LogWind::from_twa(10.0 * REF_KNOT, twa * DEG);
    let mut st = SimState::at_rest();
    st.nu[0] = 3.0;
    let mut s = Sim::new(with_sails(yacht_strips(true)), st, dt);
    let trim =
        |a: [f64; 2]| SailTrim { sheet: [a[0] * DEG, a[1] * DEG, 0.0], twist: [0.2, 0.25, 0.25], camber: [0.12; 3] };
    s.controls.trim = trim(sheet);
    s.rest_booms(&wind);
    let n = |t: f64| (t / dt).round() as usize;
    (0..n(60.0)).for_each(|_| s.step(&FlatWater, &wind));
    let before = s.output(&FlatWater, &wind);
    s.controls.course = turn * DEG;
    s.controls.trim = trim(during);
    let (mut last, mut slowest, mut jump) = (before.accel, f64::MAX, 0.0f64);
    for i in 0..n(75.0) {
        if i == n(15.0) {
            s.controls.trim = trim(sheet);
        }
        s.step(&FlatWater, &wind);
        let a = s.output(&FlatWater, &wind).accel;
        jump = (0..6).fold(jump, |j, k| j.max((a[k] - last[k]).abs()));
        slowest = slowest.min(s.state.nu[0]);
        last = a;
    }
    Run { before, after: s.output(&FlatWater, &wind), slowest, jump, boom: s.state.boom }
}

/// Gleiches Ergebnis auf dem anderen Bug, gespiegelt bei Gegenkurs, glatt und
/// unabhängig von der Schrittweite
fn check(name: &str, twa: f64, turn: f64, sheet: [f64; 2], during: [f64; 2]) {
    let [a, m, fine] = std::thread::scope(|t| {
        [(1.0, 0.01), (-1.0, 0.01), (1.0, 0.005)]
            .map(|(sign, dt)| t.spawn(move || maneuver(sign * twa, sign * turn, sheet, during, dt)))
            .map(|j| j.join().unwrap())
    });
    close(&format!("{name}: Fahrt danach"), a.after.speed, a.before.speed, 0.02, 0.0);
    close(&format!("{name}: Krängung danach"), a.after.heel, a.before.heel, 0.0, 1.0 * DEG);
    assert!(a.slowest > 0.5, "{name}: verhungert, {} m/s", a.slowest);
    assert!((0..2).all(|k| a.boom[k] > 0.9 * sheet[k] * DEG), "{name}: Bäume nicht gewechselt {:?}", a.boom);
    close(&format!("{name}: gespiegelt"), m.slowest, a.slowest, 1e-6, 0.0);
    close(&format!("{name}: Baum gespiegelt"), m.boom[0], -a.boom[0], 1e-6, 1e-6);
    close(&format!("{name}: halber Schritt"), fine.slowest, a.slowest, 5e-3, 0.0);
    // Ein echter Sprung bliebe bei halbem Schritt gleich groß
    assert!(a.jump < 0.1 && fine.jump < 0.7 * a.jump, "{name}: Sprung {} / {}", a.jump, fine.jump);
}

#[test]
fn tack_is_smooth_and_mirrored() {
    check("Wende", 45.0, 90.0, [5.0, 11.0], [5.0, 11.0]);
}

#[test]
fn gybe_is_smooth_and_mirrored() {
    check("Halse", 150.0, -60.0, [70.0, 70.0], [10.0, 10.0]);
}

#[test]
fn stored_trims_reproduce_and_criterion_is_as_documented() {
    // Das Kriterium M4 ist NICHT an allen Punkten erfüllt (docs/validierung.md).
    // Festgehalten wird, wo es der reine Segelvergleich erfüllt.
    let refs = csv("validation/reference/yd41_polar.csv");
    let trims = csv("validation/m4_trim.csv");
    let mut pass = vec![];
    for r in &refs {
        let t = trims.iter().find(|t| t[..3] == [r[0], r[1], 1.0]).unwrap();
        let mut sim = Sim::new(with_sails(yacht()), SimState::at_rest(), DEFAULT_DT);
        apply(&mut sim, &[t[6] * DEG, t[7] * DEG, t[8] * DEG, t[9] * DEG, t[10], t[11], t[12]]);
        let wind = LogWind::from_twa(r[0] * REF_KNOT, r[1] * DEG);
        let at = Steady { speed: t[3] * REF_KNOT, heel: t[4] * DEG, leeway: t[5] * DEG };
        // 14/135 liegt am Rand des Abrisses und ist nur vom Nachbarfall aus erreichbar
        if (r[0], r[1]) != (14.0, 135.0) {
            let s = steady(&mut sim, &wind, &at).unwrap_or_else(|| panic!("{} / {}", r[0], r[1]));
            close(&format!("Fahrt {} / {}", r[0], r[1]), s.speed / REF_KNOT, t[3], 2e-3, 0.0);
        }
        if (t[3] / r[2] - 1.0).abs() <= 0.05 && (t[4] - r[3]).abs() <= 3.0 {
            pass.push((r[0], r[1]));
        }
    }
    let want =
        [(6., 40.), (6., 52.), (10., 40.), (14., 40.), (14., 52.), (14., 75.), (20., 40.), (20., 52.), (20., 75.)];
    assert_eq!(pass, want);
}
