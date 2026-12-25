mod common;
use common::close;
use sim_core::env::*;
use sim_core::math::Vec3;

#[test]
fn log_wind_profile() {
    // Gegenwind aus Nord (TWA 0 bei Kurs 0) weht nach Süden
    let w = LogWind::from_twa(10.0, 0.0);
    let v = w.velocity(Vec3::new(0.0, 0.0, -10.0), 0.0);
    close("10 m", v.x, -10.0, 1e-12, 0.0);
    close("quer", v.y, 0.0, 0.0, 1e-12);
    // u(z)/u(10) = ln(z/z0)/ln(10/z0), z0 = 0,005 m
    let u2 = w.velocity(Vec3::new(0.0, 0.0, -2.0), 0.0).norm();
    close("2 m", u2, 10.0 * (2.0f64 / 0.005).ln() / (10.0f64 / 0.005).ln(), 1e-12, 0.0);
    // Wind von Steuerbord weht nach Backbord
    assert!(LogWind::from_twa(10.0, 1.0).velocity(Vec3::new(0.0, 0.0, -10.0), 0.0).y < 0.0);
}

#[test]
fn flat_water_is_still() {
    let p = Vec3::new(3.0, 1.0, 2.0);
    assert_eq!(FlatWater.elevation(3.0, 1.0, 5.0), 0.0);
    assert_eq!(FlatWater.dynamic_pressure(p, 5.0), 0.0);
    assert_eq!(FlatWater.velocity(p, 5.0), Vec3::ZERO);
}

#[test]
fn not_a_knot_spline_reproduces_cubics() {
    // Ein kubisches Polynom muss exakt getroffen werden, das trennt
    // "not-a-knot" von natürlichen Randbedingungen.
    let f = |x: f64| 2.0 - x + 0.3 * x * x - 0.05 * x * x * x;
    let x = [0.0, 0.7, 1.5, 3.0, 3.4, 6.0];
    let s = sim_core::interp::Cubic::new(&x, &x.map(f)).unwrap();
    for i in 0..=60 {
        let t = i as f64 * 0.1;
        close("Spline", s.eval(t), f(t), 1e-12, 1e-12);
    }
}
