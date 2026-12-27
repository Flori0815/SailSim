//! Tiefes Eintauchen: Impulsmethode gegen geschlossene Lösungen und Grenzfälle.
mod common;
use common::*;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::hull::form::{HullForm, Resolution};
use sim_core::hull::immersion::*;
use sim_core::hull::mesh::Mesh;
use sim_core::math::*;
use sim_core::sim::*;
use sim_core::units::{DEG, REF_KNOT, RHO_WATER};
use sim_core::waves::*;
use std::f64::consts::PI;

const DEEP: f64 = f64::INFINITY;

fn obrigado() -> Yacht {
    strips_of(&Boat::from_toml(&read("boats/obrigado.toml")).unwrap())
        .with_seakeeping(&read("boats/obrigado_seakeeping.csv"))
        .unwrap()
}

/// Prisma mit Keilspant, 10 m lang, 45°, Spitze 0,5 m unter und Deck 1 m über der Wasserlinie
fn wedge() -> Mesh {
    let mut m = Mesh::default();
    for x in [-5.0, 5.0] {
        m.vertex(Vec3::new(x, 0.0, 0.5));
        m.vertex(Vec3::new(x, 1.5, -1.0));
        m.vertex(Vec3::new(x, -1.5, -1.0));
    }
    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        m.quad(a, a + 3, b + 3, b);
    }
    m
}

fn same(n: usize, height: f64, speed: f64) -> Vec<Wet> {
    vec![Wet { height: [height; 2], speed, ..Wet::default() }; n]
}

/// Keil mit gleichbleibender Geschwindigkeit: f = d/dt (½ρπ b²) w = ρπ b b' w² (von Kármán) mal (1+ψ)².
/// ψ nach Payne, 1+ψ = π/2 - β (1 - 2/π) (Kapsenberg Gl. 5.12), eine andere Formel als im Kern
#[test]
fn wedge_entry_matches_von_karman() {
    let strip = 0.5 * PI * RHO_WATER * 0.25;
    let s = Sections::new(&wedge(), strip * 10.0);
    close("Minderung", s.reduction(), 1.0, 1e-6, 0.0);
    let n = s.stations().count();
    for (h, w) in [(0.0, 1.0), (0.3, 2.0), (-0.2, 1.5)] {
        let p = s.plunge(0.0, 0.0, &same(n, h, w));
        let b: f64 = 0.5 + h;
        let payne = 0.5 * PI - 0.25 * PI * (1.0 - 2.0 / PI);
        close("Eintauchen", p.load[2], -RHO_WATER * PI * b * w * w * 10.0 * payne * payne, 0.10, 0.0);
        close("mitgerissene Masse", p.mass[2][2], strip * 4.0 * (b * b - 0.25) * 10.0, 0.01, 1.0);
        assert!(p.load[4].abs() < 1e-6 * p.load[2].abs());
        // Austauchen: nur Auftrieb, und der steht in der Druckintegration
        assert_eq!(s.plunge(0.0, 0.0, &same(n, h, -w)).load[2], 0.0);
    }
    // Über Deck wächst nichts mehr, über dem Wasser ist nichts da
    assert_eq!(s.plunge(0.0, 0.0, &same(n, 1.3, 1.0)).load[2], 0.0);
    assert_eq!(s.plunge(0.0, 0.0, &same(n, -0.8, 1.0)).load[2], 0.0);
}

/// Festgehaltener Keil in Wellen: Längskraft = k/ω mal Leistung, die die Welle an ihn verliert.
/// Vorgabe: Zusatzmasse, die der Geschwindigkeit nacheilt; `plunge` rechnet je Zeitpunkt
#[test]
fn drag_equals_lost_wave_power() {
    let s = Sections::new(&wedge(), 0.5 * PI * RHO_WATER * 0.25 * 10.0);
    let xs: Vec<f64> = s.stations().collect();
    let (k, omega): (f64, f64) = (0.2, 1.4);
    let n = 400;
    let (mut drag, mut power) = (0.0, 0.0);
    for i in 0..n {
        let t = 2.0 * PI / omega * i as f64 / n as f64;
        // Welle von vorn; Wasser v nach unten, Eintauchen so, dass die Masse zu- und abnimmt
        for (j, x) in xs.iter().enumerate() {
            let p = k * x + omega * t;
            let (v, grad) = (0.3 * p.cos(), -0.3 * k * p.sin());
            let h = |p: f64| 0.2 * (p - 0.7).sin();
            let one = |wet: Wet| {
                let mut all = vec![Wet { height: [0.0; 2], ..Wet::default() }; xs.len()];
                all[j] = wet;
                s.plunge(0.0, 0.0, &all)
            };
            let l = one(Wet { height: [h(p); 2], speed: -v, water_accel: 0.0, gradient: grad });
            drag -= l.load[0] / n as f64;
            // Impuls des Wassers a·(-v): seine Änderung ist die Kraft, die die Welle leisten muss
            let e = 1e-4;
            let m = |t: f64| {
                let p = k * x + omega * t;
                one(Wet { height: [h(p); 2], ..Wet::default() }).mass[2][2] * -0.3 * p.cos()
            };
            power -= (m(t + e) - m(t - e)) / (2.0 * e) * v / n as f64;
        }
    }
    assert!(power.abs() > 1.0);
    close("Längskraft", drag, k / omega * power, 0.01, 0.0);
}

/// Schnitte durch das Netz: an der Wasserlinie bleibt die lineare Zusatzmasse, die Breite passt
#[test]
fn sections_follow_the_hull() {
    let b = Boat::from_toml(&read("boats/obrigado.toml")).unwrap();
    let y = obrigado();
    let s = y.sections.as_ref().unwrap();
    let n = s.stations().count();
    let p = s.plunge(3.0, 0.1, &same(n, 0.0, 0.0));
    assert!(p.mass.iter().flatten().chain(&p.load).all(|v| v.abs() < 1e-9));
    let widest = (0..n).map(|i| s.half_beam(i, 0.0)).fold(0.0, f64::max);
    close("Breite", widest, 0.5 * b.hull.bwl, 0.01, 0.0);
    let deck = (0..n).map(|i| s.half_beam(i, 2.0)).fold(0.0, f64::max);
    close("Breite an Deck", deck, 0.5 * b.hull.boa, 0.02, 0.0);
    println!("räumliche Minderung {:.2}", s.reduction());
    assert!((0.4..1.0).contains(&s.reduction()));
    // Ganz aus dem Wasser bleibt vom Rumpf keine Zusatzmasse beim Tauchen
    let dry = s.plunge(0.0, 0.0, &same(n, -2.0, 0.0)).mass[2][2];
    close("ausgetaucht", dry, -y.sea.as_ref().unwrap().added_mass[2][2], 1e-6, 0.0);
    let _ = HullForm::fit(&b.hull, Resolution::default()).unwrap();
}

/// Nur Tauchen, Stampfen: mittlerer Widerstand, Tauch- und Stampfweg je Amplitude
fn tow(y: &Yacht, on: bool, a: f64, length: f64, dt: f64) -> [f64; 2] {
    use Component::*;
    let mut s = Sim::new(y.clone(), SimState::at_rest(), dt);
    for c in Component::ALL {
        s.enabled.set(
            c,
            matches!(c, Hydrostatics | Weight | Radiation | Diffraction | OwnWaves | Munk) || on && c == Immersion,
        );
    }
    s.locks.yaw = true;
    s.state.pos.z = s.yacht.floating.as_ref().unwrap().float_at(0.0).unwrap().sinkage;
    (s.state.nu[0], s.state.slow[0]) = (3.0, 3.0);
    let w = Waves::regular(a, length, PI, DEEP);
    let n = (2.0 * PI / (w.waves[0].omega + w.waves[0].k * 3.0) / s.dt).round() as usize;
    let calm = LogWind::from_twa(0.0, 0.0);
    let mut r = [[f64::MAX, f64::MIN]; 2];
    for i in 0..18 * n {
        s.step(&w, &calm);
        s.state.nu[0] = 3.0;
        if i >= 12 * n {
            for (r, v) in r.iter_mut().zip([s.state.pos.z, s.state.q.to_euler().1]) {
                *r = [r[0].min(v), r[1].max(v)];
            }
        }
    }
    r.map(|r| 0.5 * (r[1] - r[0]) / a)
}

/// Kleine Wellen: der Term ist von höherer Ordnung und verschwindet; hohe: er dämpft
#[test]
fn immersion_only_matters_in_high_waves() {
    let y = obrigado();
    let small = [tow(&y, false, 0.01, 15.0, 0.01), tow(&y, true, 0.01, 15.0, 0.01)];
    let high = [tow(&y, false, 0.4, 15.0, 0.01), tow(&y, true, 0.4, 15.0, 0.01)];
    println!("klein {small:?}, hoch {high:?}");
    for k in 0..2 {
        close("kleine Wellen", small[1][k], small[0][k], 0.03, 0.0);
        assert!(high[1][k] < high[0][k], "hohe Wellen: {high:?}");
    }
}

/// Auch in steilen Wellen hängt die Bewegung nicht am Zeitschritt
#[test]
fn time_step_does_not_matter() {
    let y = obrigado();
    let (coarse, fine) = (tow(&y, true, 0.5, 18.0, 0.01), tow(&y, true, 0.5, 18.0, 0.005));
    println!("{coarse:?} {fine:?}");
    for k in 0..2 {
        close("Zeitschritt", coarse[k], fine[k], 0.02, 0.0);
    }
}

#[test]
fn calm_sailing_is_unchanged() {
    let run = |on: bool| {
        let mut s = Sim::new(obrigado(), SimState::at_rest(), 0.01);
        s.enabled.set(Component::Immersion, on);
        s.controls = Controls { flat: 0.8, ..Controls::default() };
        s.settle(&FlatWater, &LogWind::from_twa(14.0 * REF_KNOT, 50.0 * DEG), 600.0).expect("kein Gleichgewicht")
    };
    let (a, b) = (run(false), run(true));
    close("Fahrt", b.speed, a.speed, 1e-3, 0.0);
    close("Krängung", b.heel, a.heel, 2e-3, 0.0);
}
