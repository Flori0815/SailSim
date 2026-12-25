//! M7: Wellenfeld ohne Boot.
mod common;
use common::close;
use sim_core::env::WaterSurface;
use sim_core::math::Vec3;
use sim_core::units::{DEG, G, RHO_WATER};
use sim_core::waves::*;
use std::f64::consts::PI;

const DEEP: f64 = f64::INFINITY;

#[test]
fn dispersion() {
    for (omega, h) in [(0.3, 5.0), (1.0, 10.0), (2.0, 3.0), (4.0, 50.0)] {
        let k = wave_number(omega, h);
        close("ω² = gk tanh kh", G * k * (k * h).tanh(), omega * omega, 1e-12, 0.0);
    }
    close("tief", wave_number(1.0, 1e4), 1.0 / G, 1e-12, 0.0);
    // flach: Phasengeschwindigkeit √(gh)
    close("flach", 0.01 / wave_number(0.01, 2.0), (G * 2.0f64).sqrt(), 1e-4, 0.0);
}

#[test]
fn fast_functions_are_exact_enough() {
    for i in -20000..20000 {
        let x = i as f64 * 0.0137;
        close("cos", fast_cos(x), x.cos(), 0.0, 1e-9);
        close("exp", fast_exp(x * 0.1), (x * 0.1).exp(), 1e-9, 0.0);
    }
}

/// An der Oberfläche ist der Gesamtdruck null, auch mit vielen Wellen (Wheeler)
#[test]
fn surface_pressure_vanishes() {
    for depth in [DEEP, 8.0] {
        let sea = Waves::sea(&Jonswap { hs: 1.5, tp: 5.0, gamma: 3.3 }, 0.3, 2.0, depth, 40, 1);
        for i in 0..50 {
            let (x, y, t) = (i as f64 * 1.7, i as f64 * -0.9, i as f64 * 0.31);
            let eta = sea.elevation(x, y, t);
            let p = Vec3::new(x, y, -eta + 1e-9);
            close("p", RHO_WATER * G * p.z + sea.dynamic_pressure(p, t), 0.0, 0.0, 1e-3);
        }
    }
}

/// Kleine Welle: quellfrei, Impulssatz ρ ∂u/∂t = -∇p, am Grund keine Senkrechtbewegung
#[test]
fn field_obeys_linear_equations() {
    let a = 1e-5;
    for depth in [DEEP, 4.0] {
        let w = Waves::regular(a, 12.0, 40.0 * DEG, depth);
        let (p, t, h) = (Vec3::new(1.3, -0.7, 1.5), 0.8, 1e-3);
        let e = [Vec3::X, Vec3::Y, Vec3::Z];
        let d = |f: &dyn Fn(Vec3) -> f64, i: usize| (f(p + e[i] * h) - f(p - e[i] * h)) / (2.0 * h);
        let div: f64 = (0..3).map(|i| d(&|q| w.velocity(q, t).dot(e[i]), i)).sum();
        close("Divergenz", div / a, 0.0, 0.0, 1e-3);
        for (i, axis) in e.iter().enumerate() {
            let grad = d(&|q| w.dynamic_pressure(q, t), i);
            close("Impuls", RHO_WATER * w.acceleration(p, t).dot(*axis) / a, -grad / a, 1e-3, 1.0);
        }
        if depth.is_finite() {
            close("Grund", w.velocity(Vec3::new(1.0, 2.0, depth), t).z / a, 0.0, 0.0, 1e-3);
        }
    }
    // Welle nach Nordost läuft in ihre Richtung: Wasser unter dem Berg läuft mit
    let w = Waves::regular(0.1, 20.0, 40.0 * DEG, DEEP);
    let v = w.velocity(Vec3::ZERO, 0.0);
    assert!(v.x > 0.0 && v.y > 0.0);
}

#[test]
fn sea_has_the_ordered_height_and_direction() {
    let (hs, dir) = (1.2, 50.0 * DEG);
    let sea = Waves::sea(&Jonswap { hs, tp: 5.0, gamma: 3.3 }, dir, 2.0, DEEP, 64, 7);
    let mut sum = 0.0;
    let n = 40_000;
    for i in 0..n {
        let e = sea.elevation(0.0, 0.0, i as f64 * 0.25);
        sum += e * e;
    }
    close("Hs = 4√m0", 4.0 * (sum / n as f64).sqrt(), hs, 0.02, 0.0);
    // mittlere Richtung, Streuung von cos²: E[cos²θ] = 3/4
    let m = |f: &dyn Fn(f64) -> f64| sea.waves.iter().map(|w| f(w.dir - dir)).sum::<f64>() / sea.waves.len() as f64;
    close("Richtung", m(&f64::sin), 0.0, 0.0, 0.03);
    close("Streuung", m(&|t| t.cos().powi(2)), 0.75, 0.0, 0.03);
    // Die meiste Energie liegt um den Gipfel
    let wp = 2.0 * PI / 5.0;
    let near = sea.waves.iter().filter(|w| (0.8..1.3).contains(&(w.omega / wp))).count();
    assert!(near * 2 > sea.waves.len(), "{near} von {}", sea.waves.len());
    // gleicher Startwert, gleicher Seegang
    let again = Waves::sea(&Jonswap { hs, tp: 5.0, gamma: 3.3 }, dir, 2.0, DEEP, 64, 7);
    assert_eq!(sea.elevation(3.0, 4.0, 5.0), again.elevation(3.0, 4.0, 5.0));
}
