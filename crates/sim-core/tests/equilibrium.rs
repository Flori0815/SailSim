//! Einschwingen der 6-DOF-Simulation (Tauchen, Stampfen, Gieren gesperrt).
mod common;
use common::*;
use sim_core::env::{FlatWater, LogWind};
use sim_core::sim::*;
use sim_core::units::{DEG, REF_KNOT};

fn settle(y: &Yacht, tws_kn: f64, twa_deg: f64, flat: f64, red: f64, dt: f64) -> Settled {
    let wind = LogWind::from_twa(tws_kn * REF_KNOT, twa_deg * DEG);
    let mut sim = Sim::new(y.clone(), SimState::at_rest(), dt);
    sim.controls = Controls { flat, red, course: 0.0, ..Controls::default() };
    sim.settle(&FlatWater, &wind, 1200.0).expect("kein Gleichgewicht")
}

#[test]
fn polar_meets_m1_criteria() {
    let y = yacht();
    let rows = csv("validation/reference/yd41_polar.csv");
    assert_eq!(rows.len(), 24);
    let check = |r: &Vec<f64>| {
        let s = settle(&y, r[0], r[1], r[5], r[6], DEFAULT_DT);
        let at = format!("TWS {} TWA {}", r[0], r[1]);
        // Akzeptanz M1 (Plan 6.3)
        close(&format!("{at} Fahrt"), s.speed / REF_KNOT, r[2], 0.01, 0.0);
        close(&format!("{at} Krängung"), s.heel / DEG, r[3], 0.0, 0.5);
        close(&format!("{at} Abdrift"), s.leeway / DEG, r[4], 0.0, 0.2);
    };
    // Punkte sind unabhängig: je Windstärke ein Thread
    std::thread::scope(|t| {
        for row in rows.chunks(6) {
            t.spawn(move || row.iter().for_each(check));
        }
    });
}

#[test]
fn halving_the_step_changes_nothing() {
    let y = yacht();
    // Transiente, nicht nur der Endwert: der Endwert hängt kaum vom Schritt ab
    let run = |dt: f64| {
        let wind = LogWind::from_twa(14.0 * REF_KNOT, 52.0 * DEG);
        let mut sim = Sim::new(y.clone(), SimState::at_rest(), dt);
        sim.controls = Controls { flat: 0.8, red: 2.0, course: 0.0, ..Controls::default() };
        let every = (1.0 / dt).round() as usize;
        (0..60)
            .map(|_| {
                for _ in 0..every {
                    sim.step(&FlatWater, &wind);
                }
                sim.output(&FlatWater, &wind)
            })
            .collect::<Vec<_>>()
    };
    for dt in [DEFAULT_DT, 2.0 * DEFAULT_DT] {
        for (i, (a, b)) in run(dt).iter().zip(&run(dt / 2.0)).enumerate() {
            close(&format!("Fahrt dt={dt} t={}", i + 1), a.speed, b.speed, 1e-3, 1e-3);
            close(&format!("Krängung dt={dt} t={}", i + 1), a.heel, b.heel, 1e-3, 1e-3 * 0.5);
        }
    }
}

#[test]
fn port_and_starboard_tack_are_mirrored() {
    let y = yacht();
    let run = |twa: f64| {
        let wind = LogWind::from_twa(14.0 * REF_KNOT, twa * DEG);
        let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
        sim.controls = Controls { flat: 0.8, red: 2.0, course: 0.0, ..Controls::default() };
        for _ in 0..12_000 {
            sim.step(&FlatWater, &wind);
        }
        sim.state
    };
    let (a, b) = (run(52.0), run(-52.0));
    let (ra, pa, ya) = a.q.to_euler();
    let (rb, pb, yb) = b.q.to_euler();
    assert!(ra < -0.2, "Wind von Steuerbord muss nach Backbord krängen: {ra}");
    for (n, x, y) in [
        ("x", a.pos.x, b.pos.x),
        ("y", a.pos.y, -b.pos.y),
        ("Rollen", ra, -rb),
        ("Stampfen", pa, pb),
        ("Kurs", ya, -yb),
        ("u", a.nu[0], b.nu[0]),
        ("v", a.nu[1], -b.nu[1]),
        ("p", a.nu[3], -b.nu[3]),
    ] {
        close(n, x, y, 1e-9, 1e-9);
    }
}

#[test]
fn equilibrium_is_independent_of_inertia() {
    let y0 = yacht();
    let mut boat = boat();
    boat.dynamics.kxx *= 1.5;
    boat.dynamics.cog = [0.3, 0.0, 0.5];
    let y1 = Yacht::new(boat, tables());
    let (a, b) = (settle(&y0, 10.0, 75.0, 1.0, 2.0, DEFAULT_DT), settle(&y1, 10.0, 75.0, 1.0, 2.0, DEFAULT_DT));
    close("Fahrt", a.speed, b.speed, 1e-5, 0.0);
    close("Krängung", a.heel, b.heel, 1e-5, 0.0);
}

#[test]
fn components_can_be_switched_off() {
    let y = yacht();
    let wind = LogWind::from_twa(10.0 * REF_KNOT, 75.0 * DEG);
    let mut sim = Sim::new(y, SimState::at_rest(), DEFAULT_DT);
    let all = sim.settle(&FlatWater, &wind, 1200.0).unwrap();
    sim.enabled.set(Component::Residuary, false);
    let less = sim.settle(&FlatWater, &wind, 1200.0).unwrap();
    assert!(less.speed > all.speed * 1.05, "{} -> {}", all.speed, less.speed);
    // geloggt wird die abgeschaltete Komponente trotzdem
    assert!(sim.output(&FlatWater, &wind).loads[Component::Residuary as usize][0] < -1.0);
}

#[test]
fn equilibrium_loads_sum_to_zero() {
    let y = yacht();
    let wind = LogWind::from_twa(10.0 * REF_KNOT, 40.0 * DEG);
    let mut sim = Sim::new(y, SimState::at_rest(), DEFAULT_DT);
    sim.settle(&FlatWater, &wind, 1200.0).unwrap();
    let o = sim.output(&FlatWater, &wind);
    for (axis, tol) in [(0, 0.5), (1, 0.5), (3, 5.0)] {
        let sum: f64 =
            Component::ALL.iter().filter(|c| sim.enabled.get(**c)).map(|c| o.track_loads[*c as usize][axis]).sum();
        close(&format!("Summe Achse {axis}"), sum, 0.0, 0.0, tol);
    }
}

#[test]
fn starts_forward_from_rest() {
    // Der Endwert allein verrät ein unsinniges Anfahren nicht. Trimm aus der
    // Referenz: mit vollem Tuch bei 20 kn hoch am Wind wäre das Boot überpowert.
    let y = yacht();
    for r in csv("validation/reference/yd41_polar.csv") {
        let at = format!("TWS {} TWA {}", r[0], r[1]);
        let wind = LogWind::from_twa(r[0] * REF_KNOT, r[1] * DEG);
        let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
        sim.controls = Controls { flat: r[5], red: r[6], course: 0.0, ..Controls::default() };
        // Alle Kräfte gehen mit Geschwindigkeit², also Anfahrzeit ~ 1/TWS.
        // Gemessen rund 210 kn·s auf TWA 40, mit Reserve 300.
        let deadline = 300.0 / r[0];
        while sim.time < deadline {
            sim.step(&FlatWater, &wind);
            assert!(sim.state.nu[0] > 0.0, "{at}: rückwärts bei t={}", sim.time);
        }
        let l = sim.output(&FlatWater, &wind).leeway / DEG;
        assert!(l.abs() < 15.0, "{at}: Abdrift {l}° nach {deadline} s");
    }
}
