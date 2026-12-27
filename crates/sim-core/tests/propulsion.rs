//! Widerstand von Propeller, Welle und Bugstrahltunnel.
mod common;
use common::*;
use sim_core::boat::*;
use sim_core::hull::Hydro;

/// Maße aus dem ORC-Zertifikat 03420001HLM (Dehler 36 CWS), dort PIPA = 0,0051 m²
fn certificate() -> PropellerData {
    PropellerData {
        kind: PropellerKind::Folding,
        blades: 2,
        diameter: 0.422,
        hub_diameter: 0.055,
        hub_length: 0.153,
        shaft_diameter: 0.030,
        shaft_length: 1.130,
        shaft_angle_deg: 19.1,
        strut_thickness: 0.042,
        strut_hub_length: 0.130,
        strut_hub_diameter: 0.062,
        strut_height: 0.235,
    }
}

#[test]
fn pipa_matches_a_measured_certificate() {
    close("PIPA", certificate().pipa(), 0.0051, 0.0, 0.00005);
}

#[test]
fn drag_order_folding_feathering_solid() {
    let p = |kind, blades, hub_diameter| PropellerData { kind, blades, hub_diameter, ..certificate() }.pipa();
    use PropellerKind::*;
    assert!(p(Folding, 2, 0.055) < p(Feathering, 3, 0.09));
    assert!(p(Feathering, 3, 0.12) < p(Solid, 3, 0.12));
    // Naben über 4 Wellendurchmessern zählen nicht mehr
    close("Kappung", p(Feathering, 3, 0.2), p(Feathering, 3, 0.12), 1e-12, 0.0);
}

/// Quadratisch mit der Fahrt, einzeln ausgewiesen, ohne Angabe null
#[test]
fn drag_enters_the_balance() {
    let (mut b, t) = (boat(), tables());
    let bare = Hydro::new(&b, &t).forces(3.0, 0.0, 0.0, 0.0, None);
    assert_eq!(bare.propulsion, 0.0);
    b.propeller = Some(certificate());
    b.bow_thruster = Some(ThrusterData { diameter: 0.2, drag: 0.07 });
    let h = Hydro::new(&b, &t);
    let [f, g] = [3.0, 6.0].map(|v| h.forces(v, 0.0, 0.0, 0.0, None));
    // ½ ρ V² (0,81 PIPA + 0,07 π/4 d²)
    let want = 0.5 * sim_core::units::RHO_WATER * 9.0 * (0.81 * 0.005073 + 0.07 * 0.0314159);
    close("Widerstand", f.propulsion, want, 1e-3, 0.0);
    close("quadratisch", g.propulsion, 4.0 * f.propulsion, 1e-12, 0.0);
    close("Summe", f.drag() - bare.drag(), f.propulsion, 1e-9, 0.0);
}

/// Schub der Maschine: genau die Kraft nach vorn, sonst ändert sich nichts
#[test]
fn thrust_pushes_ahead() {
    use sim_core::env::{FlatWater, LogWind};
    use sim_core::sim::*;
    let mut s = Sim::new(yacht(), SimState::at_rest(), DEFAULT_DT);
    s.state.nu[0] = 2.0;
    let wind = LogWind::from_twa(0.0, 0.0);
    let load = |s: &Sim| s.output(&FlatWater, &wind).loads[Component::Propulsion as usize];
    let off = load(&s);
    s.controls.thrust = 1000.0;
    let on = load(&s);
    close("Schub", on[0] - off[0], 1000.0, 1e-12, 0.0);
    assert_eq!(on[1..], off[1..]);
}

/// Ohne Segel wirkt nur noch der Wind auf den Rumpf, und der wie mit Segeln
#[test]
fn bare_poles() {
    use sim_core::aero::strips::SailSet;
    use sim_core::env::{FlatWater, LogWind};
    use sim_core::sim::*;
    let bare = SailSet { main: 0.0, jib: 0.0, ..Default::default() };
    let y = yacht();
    let at = |set| y.aero.forces(&y.aero.plan(set), (5.0, 4.0), (4.0, 3.0), 1.0);
    let (a, b) = (at(bare), at(SailSet::default()));
    assert_eq!([a.sail_drive, a.sail_heel], [0.0; 2]);
    assert_eq!([a.windage_drive, a.windage_heel, a.awa], [b.windage_drive, b.windage_heel, b.awa]);
    let mut s = Sim::new(with_sails(yacht_strips(false)), SimState::at_rest(), DEFAULT_DT);
    (s.controls.reef, s.controls.furl) = (0.0, 0.0);
    s.state.nu[0] = 2.0;
    let wind = LogWind::from_twa(5.0, 1.0);
    (0..200).for_each(|_| s.step(&FlatWater, &wind));
    let o = s.output(&FlatWater, &wind);
    assert!(o.loads.iter().flatten().all(|v| v.is_finite()));
    assert_eq!([o.loads[Component::Main as usize], o.loads[Component::Jib as usize]], [[0.0; 6]; 2]);
}
