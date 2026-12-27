//! M7: Boot in Wellen gegen Capytaine und Grenzfälle.
mod common;
use common::*;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::hull::form::{HullForm, Resolution};
use sim_core::math::*;
use sim_core::seakeeping::*;
use sim_core::sim::*;
use sim_core::units::{DEG, G, REF_KNOT};
use sim_core::waves::*;
use std::f64::consts::PI;

const DEEP: f64 = f64::INFINITY;

fn data() -> String {
    read("boats/yd41_seakeeping.csv")
}

/// (ω, Richtung, Tauchen, Stampfen, FK-Kraft, Phase, FK-Moment, Phase)
fn rao() -> Vec<Vec<f64>> {
    csv("validation/reference/yd41_rao.csv")
}

fn floating(sea: bool) -> Yacht {
    let y = yacht_strips(false);
    if sea {
        y.with_seakeeping(&data()).unwrap()
    } else {
        y
    }
}

/// Froude-Krylov aus der Druckintegration gegen Capytaine, Betrag und Phase
#[test]
fn froude_krylov_matches_capytaine() {
    let hull = HullForm::fit(&boat().hull, Resolution::default()).unwrap().hull;
    let a = 1e-3;
    let still = hull.pressure(Vec3::ZERO, Quat::default(), &FlatWater, 0.0).load;
    for r in rao().iter().filter(|r| r[0] < 3.1 && r[1] % 45.0 == 0.0) {
        let mut w = Waves::new(DEEP);
        w.add(a, r[0], r[1] * DEG, 0.0);
        let at = |t: f64| hull.pressure(Vec3::ZERO, Quat::default(), &w, t).load;
        let (re, im) = (at(0.0), at(0.5 * PI / r[0]));
        for (i, m, p) in [(2, r[4], r[5]), (4, r[6], r[7])] {
            // Toleranz bezogen auf den Höchstwert: kleine Kräfte bei Auslöschung
            let max = rao().iter().map(|r| if i == 2 { r[4] } else { r[6] }).fold(0.0, f64::max);
            let name = format!("ω {} Richtung {} Achse {i}", r[0], r[1]);
            close(&name, (re[i] - still[i]) / a / max, m * p.cos() / max, 0.0, 0.02);
            close(&name, (im[i] - still[i]) / a / max, m * p.sin() / max, 0.0, 0.02);
        }
    }
}

/// Schwingt der Zustandsraum mit einer Frequenz, liefert er Dämpfung und Zusatzmasse
#[test]
fn memory_reproduces_damping_and_added_mass() {
    let s = Seakeeping::parse(&data()).unwrap();
    for omega in [0.8, 1.6, 2.6, 3.8] {
        let (a, b) = s.coefficients(omega);
        let (mut x, h) = ([0.0; N_MEMORY], 1e-3);
        let nu = |t: f64| [0.0, 0.0, (omega * t).cos(), 0.0, 0.0, 0.0];
        let n = (12.0 * PI / omega / h).round() as usize;
        let (mut c, mut d) = (0.0, 0.0);
        for i in 0..n {
            let t = i as f64 * h;
            let (_, k1) = s.radiation(&x, &nu(t));
            let mid = core::array::from_fn(|j| x[j] + 0.5 * h * k1[j]);
            let (_, k2) = s.radiation(&mid, &nu(t + 0.5 * h));
            x = core::array::from_fn(|j| x[j] + h * k2[j]);
            if i >= n / 2 {
                let f = s.radiation(&x, &nu(t + h)).0[2];
                c += f * (omega * (t + h)).cos() * 2.0 / (n / 2) as f64;
                d += f * (omega * (t + h)).sin() * 2.0 / (n / 2) as f64;
            }
        }
        // F = -B v - (A-A∞) v̇ mit v = cos ωt
        close("Dämpfung", -c, b[2][2], 0.02, 10.0);
        close("Zusatzmasse", d / omega, a[2][2] - s.added_mass[2][2], 0.02, 30.0);
    }
    // gleichförmige Fahrt strahlt nicht
    let (_, b) = s.coefficients(1e-4);
    let peak = s.coefficients(2.5).1;
    for (i, (row, top)) in b.iter().zip(&peak).enumerate() {
        close("B(0)", row[i] / top[i], 0.0, 0.0, 1e-3);
    }
}

/// Keine Frequenz darf nennenswert Energie liefern
#[test]
fn radiation_is_passive() {
    let s = Seakeeping::parse(&data()).unwrap();
    let max: [f64; 6] =
        core::array::from_fn(|i| (1..100).map(|k| s.coefficients(k as f64 * 0.1).1[i][i]).fold(1e-9, f64::max));
    for k in 1..200 {
        let b = s.coefficients(k as f64 * 0.1).1;
        for i in 0..6 {
            assert!(b[i][i] > -0.015 * max[i], "ω {} Achse {i}: {}", k as f64 * 0.1, b[i][i] / max[i]);
        }
    }
}

/// Tauchen (m/m) und Stampfen (rad/m) ohne Fahrt; nur Druck, Gewicht, Strahlung, Beugung
fn response(y: &Yacht, omega: f64, dir: f64) -> [f64; 2] {
    let mut s = Sim::new(y.clone(), SimState::at_rest(), 0.02);
    for c in Component::ALL {
        use Component::*;
        s.enabled.set(c, matches!(c, Hydrostatics | Weight | Radiation | Diffraction));
    }
    // Sonst dreht die Driftkraft zweiter Ordnung das Boot langsam aus der Richtung
    s.locks.yaw = true;
    let f = s.yacht.floating.as_ref().unwrap().float_at(0.0).unwrap();
    s.state.pos.z = f.sinkage;
    let a = 0.01;
    let mut w = Waves::new(DEEP);
    w.add(a, omega, dir, 0.0);
    let calm = LogWind::from_twa(0.0, 0.0);
    let n = (2.0 * PI / omega / s.dt).round() as usize;
    let mut sum = [[0.0; 2]; 2];
    for i in 0..10 * n {
        s.step(&w, &calm);
        if i >= 6 * n {
            let (p, th) = (omega * s.time, s.state.q.to_euler().1 - f.trim);
            for (k, v) in [s.state.pos.z - f.sinkage, th].iter().enumerate() {
                sum[k][0] += v * p.cos();
                sum[k][1] += v * p.sin();
            }
        }
    }
    sum.map(|c| c[0].hypot(c[1]) * 2.0 / (4 * n) as f64 / a)
}

#[test]
fn long_waves_carry_the_boat() {
    let omega = 0.35;
    let [heave, pitch] = response(&floating(true), omega, PI);
    close("Tauchen folgt der Welle", heave, 1.0, 0.02, 0.0);
    close("Stampfen folgt der Steigung", pitch, omega * omega / G, 0.03, 0.0);
}

/// Zeitbereich gegen Frequenzbereich: Tauchen und Stampfen von vorn, schräg und achtern
#[test]
fn motions_match_capytaine() {
    let table = rao();
    let top = [2, 3].map(|c| table.iter().map(|r| r[c]).fold(0.0, f64::max));
    let y = floating(true);
    let pick = |r: &&Vec<f64>| {
        [0.8, 1.4, 2.0, 2.4, 3.0].iter().any(|w| (w - r[0]).abs() < 1e-6) && [0.0, 120.0, 180.0].contains(&r[1])
    };
    std::thread::scope(|scope| {
        for r in table.iter().filter(pick) {
            let (y, top) = (&y, &top);
            scope.spawn(move || {
                let got = response(y, r[0], r[1] * DEG);
                for k in 0..2 {
                    let name = format!("ω {} Richtung {} {}", r[0], r[1], ["Tauchen", "Stampfen"][k]);
                    println!("{name}: {:.4} gegen {:.4}", got[k], r[2 + k]);
                    close(&name, got[k] / top[k], r[2 + k] / top[k], 0.0, 0.04);
                }
            });
        }
    });
}

/// In ruhigem Wasser ändert die Stufe das Gleichgewicht nicht
#[test]
fn calm_water_balance_is_unchanged() {
    let run = |sea: bool| {
        let mut s = Sim::new(floating(sea), SimState::at_rest(), 0.01);
        s.controls = Controls { flat: 0.95, ..Controls::default() };
        s.settle(&FlatWater, &LogWind::from_twa(10.0 * REF_KNOT, 60.0 * DEG), 600.0).expect("kein Gleichgewicht")
    };
    let (a, b) = (run(false), run(true));
    close("Fahrt", b.speed, a.speed, 2e-4, 0.0);
    close("Krängung", b.heel, a.heel, 1e-3, 0.0);
    close("Abdrift", b.leeway, a.leeway, 2e-3, 0.0);
}

/// Fünf Minuten Seegang von vorn: Bewegung bleibt beschränkt, das Boot segelt weiter
#[test]
fn irregular_sea_stays_bounded() {
    let sea = Waves::sea(&Jonswap { hs: 1.0, tp: 4.5, gamma: 3.3 }, PI, 2.0, DEEP, 32, 3);
    let mut s = Sim::new(floating(true), SimState::at_rest(), 0.01);
    s.controls = Controls { flat: 0.8, ..Controls::default() };
    let wind = LogWind::from_twa(14.0 * REF_KNOT, 52.0 * DEG);
    let (mut late, mut speed) = ([0.0f64; 2], 0.0);
    for i in 0..30_000 {
        s.step(&sea, &wind);
        let (roll, pitch, _) = s.state.q.to_euler();
        assert!(roll.abs() < 60.0 * DEG && pitch.abs() < 25.0 * DEG && s.state.pos.z.abs() < 2.0, "t {}", s.time);
        let half = i / 15_000;
        late[half] = late[half].max(pitch.abs());
        if half == 1 {
            speed += s.state.nu[0] / 15_000.0;
        }
    }
    assert!(late[1] < 1.5 * late[0], "Stampfen wächst: {late:?}");
    assert!(speed > 2.0, "Fahrt {speed}");
}

/// Der Wellendruck wird über einen Schritt gehalten: halbe Schrittweite, gleiches Ergebnis
#[test]
fn halving_the_step_changes_nothing_in_waves() {
    let y = floating(true);
    let run = |dt: f64| {
        let sea = Waves::sea(&Jonswap { hs: 1.0, tp: 4.0, gamma: 3.3 }, PI + 0.8, 2.0, DEEP, 24, 5);
        let mut s = Sim::new(y.clone(), SimState::at_rest(), dt);
        s.controls = Controls { flat: 0.8, ..Controls::default() };
        s.state.nu[0] = 3.0;
        let wind = LogWind::from_twa(12.0 * REF_KNOT, 60.0 * DEG);
        (0..20)
            .map(|_| {
                (0..(1.0 / dt).round() as usize).for_each(|_| s.step(&sea, &wind));
                let e = s.state.q.to_euler();
                [s.state.pos.z, e.0, e.1, s.state.nu[0]]
            })
            .collect::<Vec<_>>()
    };
    let (a, b) = std::thread::scope(|t| {
        let a = t.spawn(|| run(0.01));
        (a.join().unwrap(), run(0.005))
    });
    for (a, b) in a.iter().zip(&b) {
        close("Tauchen m", a[0], b[0], 0.0, 2e-3);
        close("Rollen", a[1], b[1], 0.0, 0.1 * DEG);
        close("Stampfen", a[2], b[2], 0.0, 0.05 * DEG);
        close("Fahrt", a[3], b[3], 0.0, 5e-3);
    }
}

/// Stampft das Boot, schwingt das Segel vor und zurück: Nickt der Bug nach unten, wirkt das wie mehr Fahrt an
/// der Höhe des Segels. Rein geometrisch, keine neuen Beiwerte. Gedämpft wird das Stampfen dadurch nicht: Mit mehr
/// Fahrtwind zieht das Segel stärker (docs/validierung.md, die Segelstreifen zeigen dasselbe)
#[test]
fn pitching_sails_feel_the_wind_of_their_own_motion() {
    let y = strips_of(&Boat::from_toml(&read("boats/obrigado.toml")).unwrap());
    let wind = LogWind::from_twa(14.0 * REF_KNOT, 50.0 * DEG);
    let sails = |u: f64, q: f64| {
        let mut s = Sim::new(y.clone(), SimState::at_rest(), 0.01);
        s.state.nu = [u, 0.0, 0.0, 0.0, q, 0.0];
        s.output(&FlatWater, &wind).loads[Component::Sails as usize]
    };
    let z = {
        let s = Sim::new(y.clone(), SimState::at_rest(), 0.01);
        y.aero.plan(s.controls.sail_set()).z_sails
    };
    for q in [-0.1, 0.1] {
        let (got, want) = (sails(3.0, q), sails(3.0 - q * z, 0.0));
        (0..6).for_each(|i| close("Segellast", got[i], want[i], 1e-9, 1e-6));
    }
}
