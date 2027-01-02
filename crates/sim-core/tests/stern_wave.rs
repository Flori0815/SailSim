//! Eigene Heckwelle am Ruder (tools/own_wave.py).
mod common;
use common::*;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::sim::*;
use sim_core::units::*;

fn obrigado(wave: bool) -> Yacht {
    let mut b = Boat::from_toml(&read("boats/obrigado.toml")).unwrap();
    if !wave {
        b.dynamics.stern_wave.clear();
    }
    Yacht::with_strips(b, tables(), [&read("foils/naca0020.csv"), &read("foils/naca0010.csv")], false).unwrap()
}

/// Ruderlage nach 90 s am Wind in Grad und Fahrt in kn
fn beat(wave: bool) -> (f64, f64) {
    let mut s = Sim::new(obrigado(wave), SimState::at_rest(), DEFAULT_DT);
    s.controls.flat = 0.8;
    let wind = LogWind::from_twa(14.0 * KNOT, 50.0 * DEG);
    for _ in 0..(90.0 / DEFAULT_DT) as usize {
        s.step(&FlatWater, &wind);
    }
    (s.state.rudder / DEG, s.state.nu[0] / KNOT)
}

#[test]
fn stern_wave_grows_from_rest_and_is_interpolated() {
    let d = Boat::from_toml(&read("boats/obrigado.toml")).unwrap().dynamics;
    assert_eq!(d.stern_wave(0.0, 0.0), 0.0);
    let [a, b] = [d.stern_wave[2], d.stern_wave[3]];
    close("aufrecht", d.stern_wave(a[0], 0.0), a[1], 0.0, 1e-12);
    close("15° nach beiden Seiten", d.stern_wave(a[0], -15.0 * DEG), a[2], 0.0, 1e-12);
    close("zwischen den Fahrten", d.stern_wave(0.5 * (a[0] + b[0]), 0.0), 0.5 * (a[1] + b[1]), 0.0, 1e-12);
    close("zwischen den Krängungen", d.stern_wave(a[0], 37.5 * DEG), 0.5 * (a[3] + a[4]), 0.0, 1e-12);
    close("darüber konstant", d.stern_wave(9.0, 2.0), d.stern_wave.last().unwrap()[4], 0.0, 1e-12);
}

/// Der Rumpf liegt gekrängt nach Lee versetzt im Wasser und mit ihm der Wellenberg: Das Ruder steht daneben
#[test]
fn heeling_takes_the_wave_off_the_rudder() {
    let d = Boat::from_toml(&read("boats/obrigado.toml")).unwrap().dynamics;
    for froude in [0.35, 0.4] {
        assert!(d.stern_wave(froude, 45.0 * DEG) < 0.5 * d.stern_wave(froude, 0.0));
    }
}

#[test]
fn rudder_grips_more_water_under_the_stern_wave() {
    let ((with, v), (without, u)) = (beat(true), beat(false));
    println!("Ruder {with:.2}° bei {v:.2} kn, ohne Heckwelle {without:.2}° bei {u:.2} kn");
    assert!(with.abs() < without.abs(), "mehr getauchtes Blatt braucht weniger Ruderlage");
    // Nur der oberste Teil des Blatts taucht ein und aus: Auf die Fahrt wirkt das kaum
    close("Fahrt", v, u, 0.0, 0.1);
}
