//! Eigene Wellen an der Wasserlinie: Fernfeld, Grenzfälle, Spiegelung.
mod common;
use common::*;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::math::*;
use sim_core::seakeeping::*;
use sim_core::sim::*;
use sim_core::units::{DEG, REF_KNOT};
use sim_core::waves::*;
use std::f64::consts::PI;

const DEEP: f64 = f64::INFINITY;

fn data() -> String {
    read("boats/obrigado_seakeeping.csv")
}

fn obrigado() -> Yacht {
    strips_of(&Boat::from_toml(&read("boats/obrigado.toml")).unwrap()).with_seakeeping(&data()).unwrap()
}

/// Mittlere Kraft gegen Wellen von vorn bei festgehaltener Fahrt, N; Tauchen und Stampfen frei
fn drag(y: &Yacht, speed: f64, a: f64, length: f64) -> f64 {
    use Component::*;
    let mut s = Sim::new(y.clone(), SimState::at_rest(), 0.01);
    for c in Component::ALL {
        s.enabled.set(c, matches!(c, Hydrostatics | Weight | Radiation | Diffraction | OwnWaves | Munk));
    }
    s.locks.yaw = true;
    s.state.pos.z = s.yacht.floating.as_ref().unwrap().float_at(0.0).unwrap().sinkage;
    (s.state.nu[0], s.state.slow[0]) = (speed, speed);
    let w = Waves::regular(a, length, PI, DEEP);
    let meet = w.waves[0].omega + w.waves[0].k * speed;
    let n = (2.0 * PI / meet / s.dt).round() as usize;
    let calm = LogWind::from_twa(0.0, 0.0);
    let mut sum = 0.0;
    for i in 0..18 * n {
        s.step(&w, &calm);
        s.state.nu[0] = speed;
        if i >= 12 * n {
            let o = s.output(&w, &calm);
            for c in Component::ALL.iter().filter(|c| s.enabled.get(**c)) {
                sum -= s.state.q.rotate(split(&o.loads[*c as usize]).0).x / (6 * n) as f64;
            }
        }
    }
    sum
}

/// Unabhängige Probe: im Stand muss die mittlere Kraft der gestreuten Energie im Fernfeld
/// entsprechen. Im Kern fehlen zwei Terme zweiter Ordnung (Geschwindigkeitsquadrat, Druck der
/// eigenen Wellen am bewegten Rumpf), nach Capytaine zusammen bis 2300 N/m²; dazu die
/// Bewegungen auf wenige Prozent.
#[test]
fn drift_at_rest_matches_the_far_field() {
    let y = obrigado();
    let table = csv("validation/reference/obrigado_drift.csv");
    std::thread::scope(|scope| {
        for r in &table {
            let y = &y;
            scope.spawn(move || {
                let got = drag(y, 0.0, 0.1, r[0]) / 0.01;
                println!("λ {} m: {got:.0} gegen {:.0} N/m²", r[0], r[1]);
                close(&format!("λ {} m", r[0]), got, r[1], 0.0, 4000.0);
            });
        }
    });
}

/// Wellen von vorn bremsen in jeder Länge, bei kleiner Höhe mit dem Quadrat der Amplitude
#[test]
fn head_waves_always_slow_the_boat() {
    let y = obrigado();
    std::thread::scope(|scope| {
        for (speed, length) in [(1.5, 6.0), (1.5, 12.0), (3.0, 6.0), (3.0, 10.0), (3.0, 13.0), (3.0, 18.0)] {
            let y = &y;
            scope.spawn(move || {
                let still = drag(y, speed, 0.0, length);
                let [a, b] = [0.025, 0.05].map(|a| (drag(y, speed, a, length) - still) / (a * a));
                println!("{speed} m/s, {length} m: {a:.0} {b:.0} N/m²");
                assert!(a > 0.0 && b > 0.0, "{speed} m/s, {length} m: {a} {b}");
                close("quadratisch", a, b, 0.1, 300.0);
            });
        }
    });
}

/// Ohne Wellen und ohne Bewegung keine Last; gespiegelte Welle, gespiegelte Last
#[test]
fn waterline_load_vanishes_in_calm_water_and_mirrors() {
    let s = Seakeeping::parse(&data()).unwrap();
    assert!(s.has_waterline());
    let (rest, q) = ([0.0; N_MEMORY], Quat::default());
    let calm = s.levels(&FlatWater, Vec3::ZERO, q, 3.0, 0.0);
    assert!(s.waterline(Vec3::new(0.0, 0.0, 0.1), q, &calm, &s.own(&calm, &rest, 3.0)).iter().all(|f| f.abs() < 1e-9));
    let load = |dir: f64| {
        let mut w = Waves::new(DEEP);
        w.add(0.3, 2.2, dir, 0.4);
        let levels = s.levels(&w, Vec3::ZERO, q, 3.0, 0.7);
        s.waterline(Vec3::ZERO, q, &levels, &s.own(&levels, &rest, 3.0))
    };
    let (a, b) = (load(2.3), load(-2.3));
    let size = a.iter().fold(0.0f64, |m, f| m.max(f.abs()));
    assert!(size > 10.0);
    for i in 0..6 {
        let side = if i % 2 == 1 { -1.0 } else { 1.0 };
        close(&format!("Achse {i}"), b[i], side * a[i], 0.0, 0.02 * size);
    }
}

/// In ruhigem Wasser gekrängt am Wind: gleichförmige Fahrt hebt kein Wasser, das
/// Gleichgewicht bleibt wie ohne eigene Wellen
#[test]
fn calm_sailing_is_unchanged() {
    let run = |own: bool| {
        let mut s = Sim::new(obrigado(), SimState::at_rest(), 0.01);
        s.enabled.set(Component::OwnWaves, own);
        s.controls = Controls { flat: 0.8, ..Controls::default() };
        s.settle(&FlatWater, &LogWind::from_twa(14.0 * REF_KNOT, 50.0 * DEG), 600.0).expect("kein Gleichgewicht")
    };
    let (a, b) = (run(false), run(true));
    close("Fahrt", b.speed, a.speed, 1e-3, 0.0);
    close("Krängung", b.heel, a.heel, 2e-3, 0.0);
}

/// Eingeschwungenes Gedächtnis bei gleichförmiger Bewegung: Wasserhöhe null
#[test]
fn steady_motion_lifts_no_water() {
    let s = Seakeeping::parse(&data()).unwrap();
    let nu = [3.0, 0.2, 0.1, 0.0, 0.0, 0.0];
    let mut x = [0.0; N_MEMORY];
    for _ in 0..60_000 {
        let rate = s.radiation(&x, &nu).1;
        x.iter_mut().zip(rate).for_each(|(x, r)| *x += 0.002 * r);
    }
    assert!(s.radiated(&x, 3.0).iter().all(|z| z.abs() < 1e-9), "{:?}", s.radiated(&x, 3.0));
}

/// In glattem Wasser schaukelt sich das Boot bei keiner Fahrt auf: Tauchen und Stampfen nach dem Loslassen
#[test]
fn boat_calms_down_at_every_speed() {
    use Component::*;
    let y = obrigado();
    std::thread::scope(|scope| {
        // Bis 9 kn reichen die Tabellen. Bei 10 kn klingt es langsamer ab, darf aber nicht wachsen
        for (speed, rest) in [(3.0, 0.05), (4.0, 0.05), (4.6, 0.05), (5.2, 0.25)] {
            let y = &y;
            scope.spawn(move || {
                let mut s = Sim::new(y.clone(), SimState::at_rest(), 0.01);
                for c in Component::ALL {
                    let on = [Hydrostatics, Weight, Radiation, Diffraction, OwnWaves, Immersion, Munk].contains(&c);
                    s.enabled.set(c, on);
                }
                s.locks.yaw = true;
                (s.state.nu[0], s.state.slow[0]) = (speed, speed);
                let mut range = [[f64::MAX, f64::MIN]; 2];
                for i in 0..4000 {
                    s.step(&FlatWater, &LogWind::from_twa(0.0, 0.0));
                    s.state.nu[0] = speed;
                    [1, 3, 5].iter().for_each(|j| s.state.nu[*j] = 0.0);
                    let (r, p) = (&mut range[usize::from(i >= 3000)], s.state.q.to_euler().1);
                    *r = [r[0].min(p), r[1].max(p)];
                }
                let [first, last] = range.map(|r| r[1] - r[0]);
                println!("{speed} m/s: Stampfen anfangs {:.2}°, nach 30 s {:.3}°", first / DEG, last / DEG);
                assert!(last < rest * first, "{speed} m/s: {last} von {first}");
            });
        }
    });
}
