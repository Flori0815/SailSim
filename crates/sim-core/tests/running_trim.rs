//! Längstrimm: Lage in Fahrt nach dem Schleppversuch, Crew im Cockpit.
mod common;
use common::*;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::hull::running::SYSSER_85;
use sim_core::math::Vec3;
use sim_core::sim::*;
use sim_core::units::*;

fn obrigado(change: impl Fn(&mut Boat)) -> Yacht {
    let mut b = Boat::from_toml(&read("boats/obrigado.toml")).unwrap();
    change(&mut b);
    Yacht::with_mesh(b, tables()).unwrap()
}

/// Nicken in Grad (positiv = Bug hoch) und Absenkung des Schwerpunkts gegen die Ruhelage in m bei gehaltener Fahrt ohne Segel
fn towed(y: Yacht, fn_: f64) -> (f64, f64) {
    let v = fn_ * (G * y.boat.hull.lwl).sqrt();
    let cog = y.boat.dynamics.cog[0];
    let rest = y.floating.as_ref().unwrap().float_at(0.0).unwrap().sinkage;
    let mut s = Sim::new(y, SimState::at_rest(), DEFAULT_DT);
    for _ in 0..12_000 {
        // Schleppwagen: zieht waagerecht mit fester Fahrt, Tauchen und Nicken frei
        let nu = Vec3::new(s.state.nu[0], s.state.nu[1], s.state.nu[2]);
        let pull = s.state.q.unrotate(Vec3::X * (v - s.state.q.rotate(nu).x));
        for (i, d) in [pull.x, pull.y, pull.z].into_iter().enumerate() {
            s.state.nu[i] += d;
        }
        s.step(&FlatWater, &LogWind::from_twa(0.0, 0.0));
    }
    let pitch = s.state.q.to_euler().1;
    (pitch / DEG, s.state.pos.z - cog * pitch.sin() - rest)
}

#[test]
fn running_attitude_matches_the_towing_tank() {
    // Bis 8 kn. Schneller zieht der simulierte Schleppwagen selbst am Nicken: Der Widerstand der stehenden Segel
    // greift 7 m hoch an, im Tank fehlen sie
    for (f, pitch, sink) in &SYSSER_85[..3] {
        let y = obrigado(|b| b.crew.as_mut().unwrap().x = 0.0);
        let lwl = y.boat.hull.lwl;
        let (p, z) = towed(y, *f);
        println!("Fn {f}: {p:.3}° statt {pitch}°, {:.4} statt {sink} LWL", z / lwl);
        close("Nicken", p, *pitch, 0.0, 0.03);
        close("Absenkung", z / lwl, *sink, 0.0, 2e-4);
    }
}

#[test]
fn running_load_holds_every_measured_attitude_and_keeps_the_righting_arm() {
    let y = obrigado(|_| ());
    let (f, r, lwl) = (y.floating.as_ref().unwrap(), y.running.unwrap(), y.boat.hull.lwl);
    let weight = f.mass * G;
    for heel in [0.0, 10.0 * DEG, 20.0 * DEG, 25.0 * DEG, 30.0 * DEG] {
        let rest = f.float_at(heel).unwrap();
        for (fr, pitch, sink) in SYSSER_85 {
            let pitch = pitch * DEG;
            let z = rest.sinkage + sink * lwl + f.cog.x * pitch.sin();
            let (force, m) = f.righting(z, heel, rest.trim + pitch);
            let [down, over, turn] = r.load(fr, heel);
            let m = m + Vec3::new(over, turn, 0.0) - f.arm(heel, rest.trim + pitch).cross(Vec3::Z * down);
            // zwischen den Stützstellen (25°) linear, daher 1 % des Gewichts
            close("Kraft", force + down, 0.0, 0.0, 0.01 * weight);
            close("Nicken", m.y, 0.0, 0.0, 2e-3 * weight * lwl);
            close("Hebelarm", -m.x / weight, rest.gz, 0.0, 0.01);
        }
    }
    assert_eq!(r.load(0.0, 0.3), [0.0; 3]);
    assert_eq!(r.load(0.75, 0.3), r.load(2.0, 0.3));
    assert_eq!(r.load(0.45, 0.3), r.load(0.45, -0.3));
}

#[test]
fn crew_in_the_cockpit_sinks_the_stern() {
    let y = obrigado(|_| ());
    let (c, kp) = (y.boat.crew.clone().unwrap(), y.floating.as_ref().unwrap().stiffness().unwrap().1);
    assert!(c.x < -3.0, "Crew sitzt achtern");
    let by_hand = -c.mass * G * c.x / kp / DEG;
    let (p, _) = towed(y, 0.0);
    println!("Crew: {p:.3}° Bug hoch, von Hand {by_hand:.3}°");
    close("Nicken durch die Crew", p, by_hand, 0.05, 0.0);
}
