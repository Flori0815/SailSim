//! Fahrt in Strahlung und Beugung, brechende Wellen.
mod common;
use common::*;
use sim_core::breaking::*;
use sim_core::env::WaterSurface;
use sim_core::math::*;
use sim_core::seakeeping::*;
use sim_core::units::{G, RHO_WATER};
use sim_core::waves::*;
use std::f64::consts::PI;

const DEEP: f64 = f64::INFINITY;

fn sea() -> Seakeeping {
    Seakeeping::parse(&read("boats/obrigado_seakeeping.csv")).unwrap()
}

/// Impuls bei harmonischem Tauchen: (A(ω) - A∞) v + B(ω) ∫v dt, daraus folgen B35 = U A33 und
/// A35 = -U B33/ω² von Salvesen, Tuck und Faltinsen
#[test]
fn momentum_matches_added_mass_and_damping() {
    let s = sea();
    for (omega, m) in [(1.5, 2), (2.5, 2), (4.0, 2), (2.5, 1), (2.5, 4)] {
        let (a, b) = s.coefficients(omega);
        let (dt, mut x) = (1e-3, [0.0; N_MEMORY]);
        let nu = |t: f64| core::array::from_fn(|i| if i == m { (omega * t).cos() } else { 0.0 });
        let n = (40.0 / dt) as usize;
        let mut worst: f64 = 0.0;
        for i in 0..n {
            let t = i as f64 * dt;
            // Mittelpunktsregel
            let half = s.radiation(&x, &nu(t)).1;
            let mid: Memory = core::array::from_fn(|k| x[k] + 0.5 * dt * half[k]);
            let rate = s.radiation(&mid, &nu(t + 0.5 * dt)).1;
            x.iter_mut().zip(rate).for_each(|(x, r)| *x += dt * r);
            if i > n * 3 / 4 {
                let t = t + dt;
                let soll = (a[m][m] - s.added_mass[m][m]) * (omega * t).cos() + b[m][m] / omega * (omega * t).sin();
                worst = worst.max((s.momentum(&x)[m] - soll).abs());
            }
        }
        // Rest: B(0) der gerundeten Datei ist nicht genau null
        let scale = (a[m][m] - s.added_mass[m][m]).hypot(b[m][m] / omega);
        assert!(worst < 0.02 * scale, "ω {omega}, Freiheitsgrad {m}: {worst} von {scale}");
    }
}

/// Gleichförmige Bewegung hinterlässt keinen Impuls, der mit der Zeit wächst
#[test]
fn steady_motion_stays_finite() {
    let s = sea();
    let mut x = [0.0; N_MEMORY];
    let nu = [3.0, 0.2, 0.1, 0.0, 0.0, 0.0];
    for _ in 0..40000 {
        let rate = s.radiation(&x, &nu).1;
        x.iter_mut().zip(rate).for_each(|(x, r)| *x += 1e-3 * r);
    }
    let f = s.radiation(&x, &nu).0;
    assert!(f.iter().all(|f| f.abs() < 5.0), "{f:?}");
}

/// Lange Welle von vorn: die Beugungskraft beim Tauchen ist -d/dt des Impulses A33 w, wächst also mit der
/// Begegnungsfrequenz; das Moment bekommt U A33 w dazu
#[test]
fn diffraction_grows_with_encounter_frequency() {
    let s = sea();
    let w = Waves::regular(1.0, 40.0, PI, DEEP);
    let (omega, k) = (w.waves[0].omega, w.waves[0].k);
    let size = |speed: f64, d: usize| {
        let f = |t| s.diffraction(&w.waves, (0.0, 0.0, 0.0), speed, t)[d];
        f(0.0).hypot(f(0.5 * PI / omega))
    };
    for speed in [1.5, 3.0] {
        let meet = omega + k * speed;
        let (a0, a) = (s.coefficients(omega).0[2][2], s.coefficients(meet).0[2][2]);
        close("Tauchen", size(speed, 2) / size(0.0, 2), meet / omega * a / a0, 0.12, 0.0);
    }
    // Zwischen den Stützstellen glatt
    let (a, b, c) = (size(3.0, 4), size(3.75, 4), size(4.5, 4));
    assert!((b - 0.5 * (a + c)).abs() < 0.1 * a.max(c), "{a} {b} {c}");
}

/// Häufigkeit in linearem Seegang: P = exp(-α²g²/2m₄) (Srokosz 1986)
#[test]
fn breaking_rate_matches_gaussian_theory() {
    let j = Jonswap { hs: 1.5, tp: 4.0, gamma: 3.3 };
    let (mut hits, mut total, mut m4) = (0, 0, 0.0);
    for seed in 0..40 {
        let w = Waves::sea(&j, 0.0, 2.0, DEEP, 64, seed);
        m4 += w.waves.iter().map(|w| 0.5 * w.amplitude.powi(2) * w.omega.powi(4)).sum::<f64>() / 40.0;
        for i in 0..2000 {
            total += 1;
            hits += usize::from(steepness(&w.waves, 0.0, 0.0, 7.3 * i as f64) > LIMIT);
        }
    }
    let soll = (-(LIMIT * G).powi(2) / (2.0 * m4)).exp();
    println!("gezählt {:.4}, Theorie {soll:.4}", hits as f64 / total as f64);
    close("Häufigkeit", hits as f64 / total as f64, soll, 0.15, 0.0);
}

/// Einzelne Welle: bricht ab a k = 0,388, die Walze läuft mit der Welle und liegt vor dem Kamm
#[test]
fn roller_rides_ahead_of_the_crest() {
    let length = 12.0;
    let k = 2.0 * PI / length;
    let calm = Waves::regular(0.38 / k, length, 0.0, DEEP);
    let steep = Waves::regular(0.40 / k, length, 0.0, DEEP);
    let mut area = 0.0;
    for i in 0..1200 {
        let x = -6.0 + 0.01 * i as f64;
        assert_eq!(roller(&calm.waves, x, 0.0, 0.0).thickness, 0.0);
        let r = roller(&steep.waves, x, 0.0, 0.0);
        area += 0.01 * r.thickness;
        if r.thickness > 0.0 {
            assert!(x > -0.02, "Walze hinter dem Kamm");
            close("Geschwindigkeit", r.velocity.x, (G / k).sqrt(), 1e-6, 0.0);
            assert!(r.velocity.y.abs() < 1e-9);
        }
    }
    close("Querschnitt", area, 0.25 * PI * (0.40 / k).powi(2), 0.02, 0.0);
}

/// Stoß gegen den Rumpf: von vorn bremst er, von achtern schiebt er, von der Seite drückt er weg
#[test]
fn rollers_push_with_the_wave() {
    let s = sea();
    let n = s.waterline_points().count();
    let flat = vec![(0.0, 0.0); n];
    let own = vec![0.0; n];
    let hit = |velocity: Vec3, speed: f64| {
        let r = vec![Roller { velocity, thickness: 0.2 }; n];
        s.rollers(Vec3::ZERO, Quat::from_euler(0.0, 0.0, 0.0), &[speed, 0.0, 0.0, 0.0, 0.0, 0.0], &flat, &own, &r)
    };
    let head = hit(Vec3::new(-4.0, 0.0, 0.0), 3.0);
    // Höchstens der ganze Impulsstrom über die Breite des Boots
    let flux = RHO_WATER * 0.2 * 3.04 * 49.0;
    println!("von vorn {head:?}, ganzer Impulsstrom {flux:.0} N");
    assert!(head[0] < -0.02 * flux && head[0] > -flux);
    assert!(head[1].abs() < 1e-6 * flux);
    assert!(hit(Vec3::new(8.0, 0.0, 0.0), 3.0)[0] > 0.0);
    let beam = hit(Vec3::new(0.0, 4.0, 0.0), 0.0);
    assert!(beam[1] > 0.0 && beam[1] > 5.0 * beam[0].abs());
    // Läuft die Walze so schnell wie das Boot, stößt sie nicht
    assert_eq!(hit(Vec3::new(3.0, 0.0, 0.0), 3.0), [0.0; 6]);
}

/// Sehr lange Welle von der Seite: Schwingt das Boot mit dem Wasser, gibt es kein Giermoment. Die Beugung
/// liefert dafür +U A22 v des Wassers, das Gegenstück zum Munk-Moment -U A22 v des Boots
#[test]
fn yaw_moment_follows_the_relative_flow_in_long_waves() {
    let s = sea();
    let w = Waves::regular(1.0, 150.0, 0.5 * PI, DEEP);
    let omega = w.waves[0].omega;
    let a = s.coefficients(omega).0;
    for speed in [1.5, 3.0] {
        for t in [0.0, 0.25, 0.5, 0.75].map(|x| x * 2.0 * PI / omega) {
            let yaw = |u| s.diffraction(&w.waves, (0.0, 0.0, 0.0), u, t)[5];
            let got = yaw(speed) - yaw(0.0);
            let v = w.velocity(Vec3::new(0.0, 0.0, 0.0), t).y;
            println!("U {speed} v {v:.2}: {got:.0} gegen {:.0}", speed * a[1][1] * v);
            close("Giermoment", got, speed * a[1][1] * v, 0.15, 0.05 * speed * a[1][1] * omega);
        }
    }
}
