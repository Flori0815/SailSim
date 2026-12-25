//! M2: Simulation mit Rumpfnetz, Tauchen und Stampfen frei, Gieren gesperrt.
mod common;
use common::*;
use sim_core::env::{FlatWater, LogWind};
use sim_core::sim::*;
use sim_core::units::{DEG, REF_KNOT};

const DT: f64 = 0.01;

fn sim(twa: f64, dt: f64) -> (Sim, LogWind) {
    let mut s = Sim::new(yacht_mesh(), SimState::at_rest(), dt);
    s.controls = Controls { flat: 0.95, red: 2.0, course: 0.0, ..Controls::default() };
    (s, LogWind::from_twa(10.0 * REF_KNOT, twa * DEG))
}

#[test]
fn rests_upright_without_wind() {
    let (mut s, _) = sim(0.0, DT);
    let calm = LogWind::from_twa(0.0, 0.0);
    s.state.pos.z = 0.05;
    s.state.q = sim_core::math::Quat::from_euler(0.0, 0.02, 0.0);
    for _ in 0..6000 {
        s.step(&FlatWater, &calm);
    }
    let want = s.yacht.floating.as_ref().unwrap().float_at(0.0).unwrap();
    let (roll, pitch, _) = s.state.q.to_euler();
    close("Rollen", roll, 0.0, 0.0, 1e-9);
    close("Stampfen", pitch, want.trim, 0.0, 1e-5);
    close("Tauchen", s.state.pos.z, want.sinkage, 0.0, 1e-5);
}

#[test]
fn settles_in_force_balance() {
    let (mut s, wind) = sim(52.0, DT);
    let e = s.settle(&FlatWater, &wind, 600.0).expect("kein Gleichgewicht");
    let o = s.output(&FlatWater, &wind);
    // Die Kurssperre nimmt ein Giermoment um die Hochachse auf. Bei Trimm und
    // Krängung hat es Anteile um die Körperachsen, die zur Bilanz gehören.
    let r = s.state.q.unrotate(sim_core::math::Vec3::Z) * o.reactions[2];
    let lee = if s.state.q.to_euler().0 < 0.0 { -1.0 } else { 1.0 };
    let lock = [0.0, 0.0, 0.0, lee * r.x, r.y];
    // alle freien Achsen: längs, quer, senkrecht N; Rollen, Stampfen N·m
    for (axis, tol) in [(0, 0.5), (1, 0.5), (2, 0.5), (3, 5.0), (4, 5.0)] {
        let on = Component::ALL.iter().filter(|c| s.enabled.get(**c));
        close(
            &format!("Achse {axis}"),
            on.map(|c| o.track_loads[*c as usize][axis]).sum::<f64>() + lock[axis],
            0.0,
            0.0,
            tol,
        );
    }
    assert!(o.reactions[0] == 0.0 && o.reactions[1] == 0.0, "Tauchen und Stampfen sind frei");
    assert!((10.0..35.0).contains(&(e.heel / DEG)), "Krängung {}°", e.heel / DEG);
    assert!(s.state.q.to_euler().1 < 0.0, "Segelvortrieb muss den Bug eintauchen");
}

#[test]
fn halving_the_step_changes_nothing() {
    let run = |dt: f64| {
        let (mut s, wind) = sim(52.0, dt);
        (0..40)
            .map(|_| {
                for _ in 0..(1.0 / dt).round() as usize {
                    s.step(&FlatWater, &wind);
                }
                let o = s.output(&FlatWater, &wind);
                (o.speed, o.heel, s.state.pos.z)
            })
            .collect::<Vec<_>>()
    };
    for (a, b) in run(DT).iter().zip(&run(DT / 2.0)) {
        close("Fahrt", a.0, b.0, 1e-3, 1e-3);
        close("Krängung", a.1, b.1, 1e-3, 5e-4);
        close("Tauchen", a.2, b.2, 1e-3, 1e-4);
    }
}

#[test]
fn tacks_are_mirrored() {
    let run = |twa: f64| {
        let (mut s, wind) = sim(twa, DT);
        for _ in 0..3000 {
            s.step(&FlatWater, &wind);
        }
        s.state
    };
    let (a, b) = (run(52.0), run(-52.0));
    close("y", a.pos.y, -b.pos.y, 1e-8, 1e-8);
    close("z", a.pos.z, b.pos.z, 1e-8, 1e-8);
    close("Rollen", a.q.to_euler().0, -b.q.to_euler().0, 1e-8, 1e-8);
    close("Stampfen", a.q.to_euler().1, b.q.to_euler().1, 1e-8, 1e-8);
    close("u", a.nu[0], b.nu[0], 1e-8, 1e-8);
}
