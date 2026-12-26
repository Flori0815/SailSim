//! Strömung als Wechsel des Bezugssystems.
mod common;
use common::close;
use sim_core::current::Current;
use sim_core::math::Vec3;
use sim_core::units::{DEG, G, KNOT};
use sim_core::waves::wave_number;
use std::f64::consts::PI;

#[test]
fn calm_air_over_a_current_is_a_headwind_from_its_direction() {
    // Strom setzt nach Ost, über Grund windstill: Wer mittreibt, spürt Wind aus Ost
    let c = Current::new(2.0 * KNOT, 90.0 * DEG);
    let w = c.wind_over_water(Vec3::ZERO);
    close("Stärke", w.norm(), 2.0 * KNOT, 1e-12, 0.0);
    close("weht nach West", w.y, -2.0 * KNOT, 1e-12, 0.0);
}

#[test]
fn current_triangle() {
    // 6 kn nach Nord durchs Wasser, 2 kn Strom nach Ost: √40 kn, 18,43°
    let c = Current::new(2.0 * KNOT, 90.0 * DEG);
    let (sog, cog) = c.over_ground(6.0 * KNOT, 0.0);
    close("SOG", sog, 40.0f64.sqrt() * KNOT, 1e-12, 0.0);
    close("COG", cog / DEG, 18.434_948_822_922, 1e-10, 0.0);
    // Wind mit dem Strom wird schwächer, Wind gegen den Strom stärker
    let wind = |v: f64| c.wind_over_water(Vec3::new(0.0, v * KNOT, 0.0)).norm() / KNOT;
    close("mit", wind(10.0), 8.0, 1e-12, 0.0);
    close("gegen", wind(-10.0), 12.0, 1e-12, 0.0);
}

#[test]
fn wave_period_shifts_with_the_current() {
    for depth in [f64::INFINITY, 8.0] {
        for along in [-1.0, -0.3, 0.0, 0.5, 1.5] {
            let c = Current::new(f64::abs(along), if along < 0.0 { PI } else { 0.0 });
            let t = c.period_in_water(6.0, 0.0, depth).unwrap();
            // Rückrechnung: ω = σ + k U
            let sigma = 2.0 * PI / t;
            let k = wave_number(sigma, depth);
            close("Periode über Grund", 2.0 * PI / (sigma + k * along), 6.0, 1e-9, 0.0);
        }
    }
    // Quer zum Strom ändert sich nichts
    close("quer", Current::new(2.0, 90.0 * DEG).period_in_water(5.0, 0.0, f64::INFINITY).unwrap(), 5.0, 1e-9, 0.0);
}

#[test]
fn strong_counter_current_blocks_waves() {
    // Tiefes Wasser: σ + σ²U/g = ω hat nur bis U = -g/(4ω) eine Lösung
    let (t, omega) = (4.0, 2.0 * PI / 4.0);
    let limit = G / (4.0 * omega);
    let against = |u: f64| Current::new(u, PI).period_in_water(t, 0.0, f64::INFINITY);
    assert!(against(0.99 * limit).is_some());
    assert!(against(1.01 * limit).is_none());
}
