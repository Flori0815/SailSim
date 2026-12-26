//! M4: Segelstreifen und Trimmoptimierer.
mod common;
use common::*;
use sim_core::aero::strips::*;
use sim_core::env::LogWind;
use sim_core::foil::polar::SailPolar;
use sim_core::math::Vec3;
use sim_core::sim::*;
use sim_core::trim::*;
use sim_core::units::{DEG, REF_KNOT};

/// Beide Segel reibungsfrei in gleichmäßiger Strömung aus Richtung `awa`
fn inviscid(awa: f64) -> (Rig, SailGamma, SailLoads, [f64; N_SAIL], Vec3) {
    let s = Sails::with_polar(&boat(), SailPolar::ideal());
    let trim = SailTrim { sheet: [(awa - 6.0) * DEG, (awa - 8.0) * DEG, 0.0], twist: [0.0; 3], camber: [0.1; 3] };
    let boom = [-trim.sheet[0], -trim.sheet[1], 0.0];
    let wind = Vec3::new(-(awa * DEG).cos(), -(awa * DEG).sin(), 0.0) * 8.0;
    let rig = s.rig(2.0, &boom, &trim, |_| wind);
    let mut g = [0.0; N_SAIL];
    for _ in 0..3000 {
        let d = s.evaluate(&rig, &g, &boom, &trim, |_| wind, 1000.0).gamma_rate;
        (0..N_SAIL).for_each(|i| g[i] += 200.0 * d[i]);
    }
    let l = s.evaluate(&rig, &g, &boom, &trim, |_| wind, 1000.0);
    (rig, g, l, core::array::from_fn(|i| boom[i / PER_SAIL]), wind)
}

#[test]
fn inviscid_drag_matches_trefftz_plane() {
    // Reibungsfrei bleibt vom Gesamtwiderstand nur der induzierte, und der folgt
    // unabhängig aus der Ebene weit hinten. Prüft Vorzeichen und Wechselwirkung.
    for awa in [25.0, 60.0] {
        let (rig, g, l, angles, wind) = inviscid(awa);
        let d = wind * (1.0 / wind.norm());
        let drag: f64 = l.load.iter().map(|f| f[0] * d.x + f[1] * d.y).sum();
        let lift: f64 = l.load.iter().map(|f| f[0] * -d.y + f[1] * d.x).sum();
        assert!(lift.abs() > 5.0 * drag && drag > 0.0, "Auftrieb {lift}, Widerstand {drag}");
        close(&format!("Widerstand bei {awa}°"), drag, trefftz_drag(&rig, &g, angles), 0.05, 0.0);
    }
}

#[test]
fn sail_polar_is_smooth_and_odd() {
    let p = SailPolar::parse(&read("foils/sail.csv"), 12.0).unwrap();
    for camber in [0.04, 0.1, 0.15] {
        let mut last = p.eval(camber, 3e6, -180.0 * DEG);
        for i in -1799..=1800 {
            let a = i as f64 * 0.1 * DEG;
            let c = p.eval(camber, 3e6, a);
            let m = p.eval(camber, 3e6, -a);
            assert!(c[1] > 0.0 && (m[0], m[1], m[2]) == (-c[0], c[1], -c[2]));
            for k in 0..3 {
                assert!((c[k] - last[k]).abs() < 0.08, "Wölbung {camber}: Sprung in {k} bei {}°", a / DEG);
            }
            last = c;
        }
        // Druckpunkt der quer angeströmten Platte in der Mitte: cm = −cn/4
        let c = p.eval(camber, 3e6, 90.0 * DEG);
        close("cm bei 90°", c[2], -0.25 * c[1], 1e-6, 0.0);
    }
}

#[test]
fn optimizer_finds_the_reference_optima() {
    // Mit ORC-Beiwerten und derselben Hydrodynamik muss der Optimierer die Fahrt der
    // Referenz selbst finden. Nur TWS 20 / TWA 40 darf schneller sein: dort sitzt
    // die Referenz in einem Nebenoptimum (docs/validierung.md).
    let bounds = [(0.53, 1.0), (0.5, 2.0)];
    for r in csv("validation/reference/yd41_polar.csv") {
        let mut sim = Sim::new(yacht(), SimState::at_rest(), DEFAULT_DT);
        let wind = LogWind::from_twa(r[0] * REF_KNOT, r[1] * DEG);
        let start = Steady { speed: 2.5, heel: 10.0 * DEG, leeway: 2.0 * DEG };
        let best = [[0.95, 1.9], [0.8, 1.6], [0.7, 0.9], [0.9, 0.8]]
            .iter()
            .filter_map(|x0| {
                maximize_speed(&mut sim, &wind, &start, &bounds, x0, |s, x| {
                    (s.controls.flat, s.controls.red) = (x[0], x[1])
                })
            })
            .map(|b| b.1.speed / REF_KNOT)
            .fold(0.0, f64::max);
        let tol = if (r[0], r[1]) == (20.0, 40.0) { 0.004 } else { 0.0005 };
        assert!((-0.0005..tol).contains(&(best / r[2] - 1.0)), "TWS {} TWA {}: {best} statt {}", r[0], r[1], r[2]);
    }
}

#[test]
fn strips_have_the_reference_area() {
    let (b, y) = (boat(), yacht());
    let s = Sails::with_polar(&b, SailPolar::ideal());
    for red in [2.0, 1.0, 0.7] {
        let (a, p) = (s.areas(red), y.aero.plan(red));
        close("Groß", a[0], p.main_area, 0.01, 0.0);
        close("Fock", a[1], p.jib_area, 0.01, 0.0);
    }
}
