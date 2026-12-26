//! Reffen, Rollen und Code 0: getrennte Segelflächen und die dritte Traglinie.
mod common;
use common::*;
use sim_core::aero::strips::*;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::foil::polar::SailPolar;
use sim_core::math::Vec3;
use sim_core::sim::*;
use sim_core::units::{DEG, REF_KNOT};

fn obrigado() -> Boat {
    Boat::from_toml(&read("boats/obrigado.toml")).unwrap()
}

fn set(main: f64, jib: f64, code0: f64) -> SailSet {
    SailSet { main, jib, code0, ..SailSet::default() }
}

#[test]
fn areas_change_independently() {
    let s = Sails::with_polar(&obrigado(), SailPolar::ideal());
    let full = s.areas(2.0);
    close("Groß laut Bootsdaten", full[0], 39.5, 0.01, 0.0);
    close("Genua laut Bootsdaten", full[1], 26.1, 0.01, 0.0);
    assert_eq!(full[2], 0.0);
    // Beide Segel bleiben ähnliche Dreiecke: Fläche mit dem Quadrat
    let a = s.areas(set(0.88, 1.0, 0.0));
    close("Reff 1", a[0] / full[0], 0.88 * 0.88, 1e-9, 0.0);
    assert_eq!(a[1], full[1]);
    let a = s.areas(set(1.0, 0.6, 0.0));
    close("Fock gerollt", a[1] / full[1], 0.36, 1e-9, 0.0);
    assert_eq!(a[0], full[0]);
    close("Code 0", s.areas(set(1.0, 0.0, 1.0))[2], 72.0, 0.01, 0.0);
    assert_eq!(s.areas(set(1.0, 0.0, 1.0))[1], 0.0);
}

/// Reibungsfrei in gleichmäßiger Strömung aus Richtung `awa` (Grad, positiv von Steuerbord)
fn inviscid(sails: SailSet, awa: f64) -> (Rig, SailGamma, SailLoads, [f64; N_SAIL], Vec3) {
    let s = Sails::with_polar(&obrigado(), SailPolar::ideal());
    // Innen dichter als außen, wie gefahren wird
    let sheet = [awa.abs() - 16.0, awa.abs() - 12.0, awa.abs() - 6.0].map(|a| a * DEG);
    let trim = SailTrim { sheet, twist: [0.0; 3], camber: [0.1; 3] };
    let boom = sheet.map(|a| -a * awa.signum());
    let wind = Vec3::new(-(awa * DEG).cos(), -(awa * DEG).sin(), 0.0) * 8.0;
    let rig = s.rig(sails, &boom, &trim, |_| wind);
    let mut g = [0.0; N_SAIL];
    s.settle(&rig, &mut g, &boom, &trim, |_| wind).expect("Zirkulation");
    let l = s.evaluate(&rig, &g, &boom, &trim, |_| wind, 1.0);
    (rig, g, l, core::array::from_fn(|i| boom[i / PER_SAIL]), wind)
}

#[test]
fn three_sails_match_the_trefftz_plane() {
    for (sails, awa) in [(set(1.0, 1.0, 1.0), 50.0), (set(1.0, 0.0, 1.0), 50.0), (set(1.0, 0.0, 1.0), 80.0)] {
        let (rig, g, l, angles, wind) = inviscid(sails, awa);
        let d = wind * (1.0 / wind.norm());
        let drag: f64 = l.load.iter().map(|f| f[0] * d.x + f[1] * d.y).sum();
        // Hinter der Fock kann ihr Abwind den Code 0 entlasten, allein muss er ziehen
        assert!(sails.jib > 0.0 || l.load[2][0] > 0.0, "Code 0 zieht nicht: {:?}", l.load[2]);
        close(&format!("Widerstand bei {awa}°"), drag, trefftz_drag(&rig, &g, angles), 0.05, 0.0);
    }
}

#[test]
fn furled_sails_carry_no_load() {
    let (_, g, l, ..) = inviscid(set(1.0, 0.0, 0.0), 40.0);
    assert!(g[PER_SAIL..].iter().all(|g| *g == 0.0));
    assert!(l.load[0][0] > 0.0 && l.load[1..].iter().flatten().all(|f| *f == 0.0));
}

#[test]
fn code_zero_is_mirrored() {
    let (a, b) = (inviscid(set(1.0, 1.0, 1.0), 60.0).2, inviscid(set(1.0, 1.0, 1.0), -60.0).2);
    for k in 0..3 {
        close("Vortrieb", a.load[k][0], b.load[k][0], 1e-6, 1e-6);
        close("Seitenkraft", a.load[k][1], -b.load[k][1], 1e-6, 1e-6);
    }
}

fn run(sails: SailSet, tws: f64, twa: f64, sheet: [f64; 3], seconds: f64) -> Sim {
    let boat = obrigado();
    let wind = LogWind::from_twa(tws * REF_KNOT, twa * DEG);
    let mut st = SimState::at_rest();
    st.nu[0] = 2.5;
    let mut s = Sim::new(with_sails(strips_of(&boat)), st, 0.01);
    (s.controls.reef, s.controls.furl, s.controls.code0) = (sails.main, sails.jib, sails.code0);
    s.controls.trim = SailTrim { sheet: sheet.map(|a| a * DEG), twist: [12.0 * DEG; 3], camber: [0.10, 0.12, 0.12] };
    s.rest_booms(&wind);
    (0..(seconds / s.dt) as usize).for_each(|_| s.step(&FlatWater, &wind));
    s
}

#[test]
fn code_zero_is_faster_on_a_light_reach() {
    let wind = LogWind::from_twa(6.0 * REF_KNOT, 80.0 * DEG);
    let o = |s: &Sim| s.output(&FlatWater, &wind);
    let jib = run(set(1.0, 1.0, 0.0), 6.0, 80.0, [20.0, 26.0, 0.0], 90.0);
    let zero = run(set(1.0, 0.0, 1.0), 6.0, 80.0, [5.0, 0.0, 12.0], 90.0);
    let (a, b) = (o(&jib), o(&zero));
    assert!(b.speed > 1.02 * a.speed, "Genua {:.2} m/s, Code 0 {:.2} m/s", a.speed, b.speed);
    assert!(b.track_loads[Component::Code0 as usize][0] > 0.0);
    assert_eq!(a.track_loads[Component::Code0 as usize], [0.0; 6]);
}

#[test]
fn reefing_reduces_heel() {
    // Bei 20 kn verliert das Ruder unter vollen Segeln den Halt, deshalb 16 kn
    let wind = LogWind::from_twa(16.0 * REF_KNOT, 50.0 * DEG);
    let heel = |m, j| run(set(m, j, 0.0), 16.0, 50.0, [12.0, 14.0, 0.0], 60.0).output(&FlatWater, &wind).heel / DEG;
    let (full, main, both) = (heel(1.0, 1.0), heel(0.76, 1.0), heel(0.76, 0.7));
    assert!(full > main + 2.0 && main > both + 2.0, "Krängung {full:.1}° / {main:.1}° / {both:.1}°");
}
