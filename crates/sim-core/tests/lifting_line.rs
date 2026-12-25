//! Plan 6.1: Traglinie gegen Prandtl, Polaren.
mod common;
use common::*;
use sim_core::foil::polar::Polar;
use sim_core::foil::strips::*;
use sim_core::math::Vec3;
use sim_core::units::{DEG, RHO_WATER};
use std::f64::consts::PI;

/// Stationäre Lasten eines Kiels; das Ruder ist weit weg und verschwindend klein
fn keel_only(span: f64, chord: &dyn Fn(f64) -> f64, polar: Polar, alpha: f64) -> ([f64; 6], f64) {
    let v = 4.0;
    let k = Planform { root: 0.4, span, chord, quarter_x: &|_| 0.0 };
    let r = Planform { root: 0.4, span: 1e-3, chord: &|_| 1e-6, quarter_x: &|_| -1e6 };
    let s = Strips::new(&k, &r, [polar, Polar::ideal()]);
    let flow = |_: Vec3| Vec3::new(v * alpha.cos(), v * alpha.sin(), 0.0);
    let mut g = [0.0; N_STRIPS];
    let dt = 0.005;
    for _ in 0..4000 {
        let d = s.evaluate(&g, 0.0, flow, |_, _| 1.0, 4.0 * dt).gamma_rate;
        for i in 0..N_STRIPS {
            g[i] += dt * d[i];
        }
    }
    (s.evaluate(&g, 0.0, flow, |_, _| 1.0, 4.0 * dt).load[0], s.areas()[0])
}

#[test]
fn elliptic_wing_matches_prandtl() {
    // Halbflügel an der Spiegelebene = voller Flügel mit doppelter Spannweite:
    // CL = 2π α AR/(AR+2), CDi = CL²/(π AR)
    let alpha = 3.0 * DEG;
    for (span, c0) in [(1.9, 1.0), (1.9, 0.5)] {
        let (l, _) = keel_only(span, &elliptic_chord(c0), Polar::ideal(), alpha);
        let area = PI * span * c0 / 4.0;
        let ar = 2.0 * span * span / area;
        let q = 0.5 * RHO_WATER * 16.0 * area;
        let lift = (l[0] * alpha.sin() - l[1] * alpha.cos()) / q;
        let drag = (-l[0] * alpha.cos() - l[1] * alpha.sin()) / q;
        let cl = 2.0 * PI * alpha * ar / (ar + 2.0);
        close(&format!("CL, AR {ar:.1}"), lift, cl, 0.03, 0.0);
        close(&format!("CDi, AR {ar:.1}"), drag, lift * lift / (PI * ar), 0.03, 0.0);
    }
}

#[test]
fn polar_covers_all_angles() {
    let p = Polar::parse(&read("foils/naca0020.csv"), 4.27).unwrap();
    let mut last = p.eval(2e6, -180.0 * DEG);
    for i in -1800..=1800 {
        let a = i as f64 * 0.1 * DEG;
        let (cl, cd) = p.eval(2e6, a);
        assert!(cd > 0.0, "cd {cd} bei {a}");
        assert!((cl - last.0).abs() < 0.05 && (cd - last.1).abs() < 0.02, "Sprung bei {}°", a / DEG);
        let m = p.eval(2e6, -a);
        assert_eq!((m.0, m.1), (-cl, cd));
        last = (cl, cd);
    }
    close("CDmax", p.eval(2e6, 90.0 * DEG).1, 1.11 + 0.018 * 4.27, 1e-9, 0.0);
    // zweidimensionaler Auftriebsanstieg nahe 2π, Dickeneinfluss und Reibung ±10 %
    close("dcl/dα", p.eval(2e6, 2.0 * DEG).0 / (2.0 * DEG), 2.0 * PI, 0.1, 0.0);
}

#[test]
fn stalled_foil_stays_finite() {
    let p = || Polar::parse(&read("foils/naca0020.csv"), 4.27).unwrap();
    for deg in [15.0, 20.0, 30.0, 60.0, 90.0, 150.0, 179.0] {
        let (l, area) = keel_only(1.9, &|s| 1.0 - 0.22 * s, p(), deg * DEG);
        let c = (l[0].powi(2) + l[1].powi(2)).sqrt() / (0.5 * RHO_WATER * 16.0 * area);
        assert!(c < 2.0, "Beiwert {c} bei {deg}°");
        // Widerstand nimmt immer Energie weg
        assert!(l[0] * (deg * DEG).cos() + l[1] * (deg * DEG).sin() < 0.0, "Antrieb bei {deg}°");
    }
}
