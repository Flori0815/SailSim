//! Zusätze für die Polaren: Code 0 mit ORC-Beiwerten, Zusatzwiderstand im Seegang.
mod common;
use common::*;
use sim_core::aero::orc::Aero;
use sim_core::aero::strips::SailSet;
use sim_core::boat::Code0Data;
use sim_core::env::LogWind;
use sim_core::sim::*;
use sim_core::trim::{steady, Steady};
use sim_core::units::{DEG, REF_KNOT};

const JIB: SailSet = SailSet { main: 1.0, overlap: 1.0, jib: 1.0, code0: 0.0 };
const FLYING: SailSet = SailSet { jib: 0.0, code0: 1.0, ..JIB };

/// Tabelle im Format von `data/orc/flying.csv`, in jeder Spalte die Beiwerte der Fock
fn table(aero_jib: impl Fn(f64) -> (f64, f64)) -> String {
    let mut s = String::from("# Test\n");
    for a in [0.0, 7.0, 15.0, 20.0, 27.0, 50.0, 60.0, 100.0, 150.0, 180.0] {
        let (cl, cd) = aero_jib(a);
        s += &format!("{a}{},1,1\n", format!(",{cl},{cd}").repeat(6));
    }
    s
}

#[test]
fn flying_sail_shaped_like_the_jib_is_the_jib() {
    // Gleiche Fläche, gleiche Höhen, Breite auf halber Höhe 50 %: ORC behandelt sie wie eine Fock
    let (b, t) = (boat(), tables());
    let area = 0.5 * b.jib.i * b.jib.j.max(b.jib.lpg);
    let c = Code0Data { area, tack_x: 0.0, tack: b.jib.hbi, head: b.jib.hbi + b.jib.i, mid_girth: 0.5 };
    let mut slim = b.clone();
    // ohne Überlappung, die kennt das Modell des fliegenden Segels nicht
    slim.jib.lpg = slim.jib.j;
    let c = Code0Data { area: 0.5 * slim.jib.i * slim.jib.j, ..c };
    let a = Aero::new(&slim, &t).with_flying(&c, &table(|x| t.jib.eval(x))).unwrap();
    for awa in [20.0f64, 27.0, 50.0, 100.0] {
        let w = (8.0 * (awa * DEG).cos(), 8.0 * (awa * DEG).sin());
        let [x, y] = [JIB, FLYING].map(|s| a.forces(&a.plan(s), w, w, 0.9));
        close("Vortrieb", y.sail_drive, x.sail_drive, 1e-9, 1e-9);
        close("Krängung", y.sail_heel, x.sail_heel, 1e-9, 1e-9);
        close("Druckpunkt", y.z_ce, x.z_ce, 1e-9, 0.0);
    }
}

#[test]
fn wave_drag_slows_down_by_exactly_its_force() {
    let y = Yacht::new(boat(), tables());
    let wind = LogWind::from_twa(10.0 * REF_KNOT, 60.0 * DEG);
    let start = Steady { speed: 3.0, heel: 10.0 * DEG, leeway: 2.0 * DEG };
    let run = |n: f64| {
        let mut s = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
        s.wave_drag = n;
        let r = steady(&mut s, &wind, &start).unwrap();
        let o = s.output(&sim_core::env::FlatWater, &wind);
        close("Komponente", o.track_loads[Component::WaveDrag as usize][0], -n, 1e-9, 1e-9);
        r.speed
    };
    let v = [0.0, 100.0, 300.0].map(run);
    assert!(v[0] > v[1] && v[1] > v[2], "{v:?}");
    // Abgeschaltet wirkt sie nicht
    let mut s = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
    s.wave_drag = 300.0;
    s.enabled.set(Component::WaveDrag, false);
    close("abgeschaltet", steady(&mut s, &wind, &start).unwrap().speed, v[0], 1e-6, 0.0);
}
