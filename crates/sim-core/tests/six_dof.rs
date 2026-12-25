//! M3: alle sechs Freiheitsgrade, Kiel und Ruder als Streifen.
mod common;
use common::*;
use sim_core::control::MAX_RUDDER;
use sim_core::env::{FlatWater, LogWind};
use sim_core::math::Quat;
use sim_core::sim::*;
use sim_core::units::{DEG, REF_KNOT};

const DT: f64 = 0.01;

fn sailing(y: &Yacht, tws: f64, twa: f64, flat: f64, red: f64, dt: f64) -> (Sim, LogWind) {
    let mut start = SimState::at_rest();
    start.nu[0] = 2.0;
    let mut s = Sim::new(y.clone(), start, dt);
    s.controls = Controls { flat, red, ..Controls::default() };
    (s, LogWind::from_twa(tws * REF_KNOT, twa * DEG))
}

/// Punkte, die das M3-Kriterium (Fahrt 3 %, Krängung 2°) verfehlen
fn misses(y: &Yacht, lock_yaw: bool) -> Vec<(f64, f64)> {
    let rows = csv("validation/reference/yd41_polar.csv");
    let miss = |r: &Vec<f64>| {
        let (mut s, wind) = sailing(y, r[0], r[1], r[5], r[6], DT);
        // nahe am Gleichgewicht starten, das Anfahren ist hier nicht gefragt
        s.state.nu[0] = r[2] * REF_KNOT;
        s.locks.yaw = lock_yaw;
        s.settle(&FlatWater, &wind, 500.0)
            .is_none_or(|e| (e.speed / REF_KNOT / r[2] - 1.0).abs() > 0.03 || (e.heel / DEG - r[3]).abs() > 2.0)
    };
    let miss = &miss;
    std::thread::scope(|t| {
        let jobs: Vec<_> = rows
            .chunks(6)
            .map(|c| t.spawn(move || c.iter().filter(|r| miss(r)).map(|r| (r[0], r[1])).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    })
}

/// Das M3-Kriterium ist NICHT an allen Punkten erfüllt, siehe docs/m3_bericht.md.
/// Beide Tests halten fest, welche Punkte es verfehlen, damit sich das nicht
/// unbemerkt ändert. Sie sind kein Nachweis des Kriteriums.
#[test]
fn strips_without_yaw_balance_are_as_documented() {
    assert_eq!(misses(&yacht_strips(true), true), [(10.0, 40.0)]);
}

#[test]
fn six_dof_polar_is_as_documented() {
    let want = [(6.0, 40.0), (6.0, 52.0), (10.0, 40.0), (14.0, 40.0), (20.0, 90.0)];
    assert_eq!(misses(&yacht_strips(true), false), want);
}

#[test]
fn roll_decays() {
    // Ohne Wind aus 10° Krängung losgelassen, im Stand und in Fahrt
    let y = yacht_strips(false);
    let decay = |v: f64| {
        let mut st = SimState::at_rest();
        st.q = Quat::from_euler(10.0 * DEG, 0.0, 0.0);
        st.nu[0] = v;
        let mut s = Sim::new(y.clone(), st, DT);
        let calm = LogWind::from_twa(0.0, 0.0);
        let (mut peaks, mut a, mut b) = (vec![10.0], 10.0, 10.0);
        for _ in 0..3000 {
            s.step(&FlatWater, &calm);
            let c = s.state.q.to_euler().0 / DEG;
            if b > a && b > c {
                peaks.push(b);
            }
            (a, b) = (b, c);
        }
        peaks
    };
    let (rest, moving) = (decay(0.0), decay(3.0));
    assert!(rest.windows(2).all(|w| w[1] < w[0]), "im Stand nicht abklingend: {rest:?}");
    assert!(moving.len() < 2 || moving[1] < 0.5 * rest[1], "Fahrt muss dämpfen: {moving:?} gegen {rest:?}");
}

#[test]
fn tacks_through_the_wind() {
    let y = yacht_strips(true);
    let run = |sign: f64, dt: f64| {
        let (mut s, wind) = sailing(&y, 10.0, 45.0 * sign, 0.94, 2.0, dt);
        let steps = |t: f64| (t / dt).round() as usize;
        for _ in 0..steps(120.0) {
            s.step(&FlatWater, &wind);
        }
        let before = s.output(&FlatWater, &wind);
        s.controls.course = 90.0 * sign * DEG;
        let (mut slowest, mut jump) = (f64::MAX, 0.0f64);
        let mut last = before.accel;
        for _ in 0..steps(120.0) {
            s.step(&FlatWater, &wind);
            let o = s.output(&FlatWater, &wind);
            slowest = slowest.min(s.state.nu[0]);
            jump = jump.max((0..6).map(|i| (o.accel[i] - last[i]).abs()).fold(0.0, f64::max));
            last = o.accel;
        }
        (before, s.output(&FlatWater, &wind), slowest, jump, s.state)
    };
    let (a, b, slowest, jump, st) = run(1.0, DT);
    assert!(slowest > 0.5, "Boot verhungert in der Wende: {slowest} m/s");
    close("Fahrt nach der Wende", b.speed, a.speed, 0.01, 0.0);
    close("Krängung nach der Wende", b.heel, a.heel, 0.0, 0.5 * DEG);
    assert!(jump < 0.2, "Sprung in der Beschleunigung: {jump}");
    // andere Richtung gespiegelt, halber Schritt gleich
    let (_, m, sl, ..) = run(-1.0, DT);
    close("gespiegelt", m.speed, b.speed, 1e-6, 0.0);
    close("gespiegelt, langsamste Fahrt", sl, slowest, 1e-6, 0.0);
    let (.., sl, _, fine) = run(1.0, DT / 2.0);
    close("Schrittweite, langsamste Fahrt", sl, slowest, 2e-3, 0.0);
    close("Schrittweite, Ort", fine.pos.y, st.pos.y, 2e-3, 0.0);
}

#[test]
fn turning_circle_is_steady_and_mirrored() {
    // Ohne Wind mit 3 m/s Anfangsfahrt und 20° Ruder: dreht zur richtigen Seite
    let y = yacht_strips(false);
    let run = |deg: f64| {
        let mut st = SimState::at_rest();
        st.nu[0] = 3.0;
        let mut s = Sim::new(y.clone(), st, DT);
        s.controls.helm = Helm::Rudder(deg * DEG);
        for _ in 0..1500 {
            s.step(&FlatWater, &LogWind::from_twa(0.0, 0.0));
            assert!(s.state.rudder.abs() <= MAX_RUDDER);
        }
        s.state
    };
    let (a, b) = (run(20.0), run(-20.0));
    assert!(a.nu[5] > 0.05, "positives Ruder dreht nach Steuerbord, r = {}", a.nu[5]);
    close("r gespiegelt", a.nu[5], -b.nu[5], 1e-8, 1e-8);
    close("y gespiegelt", a.pos.y, -b.pos.y, 1e-7, 1e-7);
    // Drehdurchmesser 2V/r in Bootslängen: weder Kreisel noch Tanker
    let d = 2.0 * a.nu[0] / a.nu[5] / y.boat.hull.loa;
    assert!((1.0..8.0).contains(&d), "Drehdurchmesser {d} LüA");
}
