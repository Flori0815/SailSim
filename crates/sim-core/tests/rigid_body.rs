//! Plan 6.1: Starrkörper ohne Kräfte, Zusatzmassen, Zwangsbedingungen.
mod common;
use common::close;
use sim_core::body::*;
use sim_core::math::*;

fn free_body() -> Mat6 {
    // Schwerpunkt bewusst weit neben O
    rigid_mass(6500.0, Vec3::new(0.4, -0.2, 0.7), [1.6e4, 6.3e4, 6.5e4])
}

fn run(mass: &Mat6, mut s: State, dt: f64, n: usize) -> State {
    for _ in 0..n {
        s = rk4(&s, dt, |s| {
            let rhs = scale6(&kirchhoff(mass, &s.nu), -1.0);
            s.derivative(solve(mass, &rhs))
        });
    }
    s
}

fn start() -> State {
    State { nu: [3.0, 0.5, -0.2, 0.6, 0.3, -0.4], ..State::default() }
}

#[test]
fn free_gyro_conserves_energy_and_momentum() {
    let m = free_body();
    let s0 = start();
    let s1 = run(&m, s0, 0.005, 12_000); // 60 s
    close("Energie", energy(&m, &s1.nu), energy(&m, &s0.nu), 1e-9, 0.0);
    let (p0, l0) = world_momentum(&m, &s0);
    let (p1, l1) = world_momentum(&m, &s1);
    assert!((p1 - p0).norm() < 1e-8 * p0.norm(), "Impuls {p0:?} -> {p1:?}");
    assert!((l1 - l0).norm() < 1e-8 * l0.norm(), "Drehimpuls {l0:?} -> {l1:?}");
}

#[test]
fn added_mass_coriolis_does_no_work() {
    let mut a = free_body();
    for (n, z, m) in [(Vec3::Y, 1.2, 1500.0), (Vec3::Z, 0.0, 9000.0), (Vec3::X, 0.0, 400.0)] {
        add_mass_element(&mut a, m, Vec3::new(-1.0, 0.0, z), n);
    }
    let nu = [3.0, 0.5, -0.2, 0.6, 0.3, -0.4];
    let c = kirchhoff(&a, &nu);
    let power: f64 = (0..6).map(|i| c[i] * nu[i]).sum();
    assert!(power.abs() < 1e-9, "Leistung {power}");
}

#[test]
fn spheroid_added_mass_matches_integral_definition() {
    // Unabhängig von der geschlossenen Form: Lamb §114 definiert
    // α = a b² ∫₀^∞ dλ / ((a²+λ)^{3/2} (b²+λ)),  k1 = α/(2−α).
    // Substitution λ = x²/(1−x)², Mittelpunktsregel.
    let numeric = |a: f64, b: f64| {
        let n = 20_000;
        let sum: f64 = (0..n)
            .map(|i| {
                let x = (i as f64 + 0.5) / n as f64;
                let l = (x / (1.0 - x)).powi(2);
                let jac = 2.0 * x / (1.0 - x).powi(3);
                jac / ((a * a + l).powf(1.5) * (b * b + l))
            })
            .sum();
        let alpha = a * b * b * sum / n as f64;
        alpha / (2.0 - alpha)
    };
    for (a, b) in [(1.0, 0.95), (2.0, 1.0), (5.95, 0.8)] {
        close(&format!("a/b = {}", a / b), spheroid_k1(a, b), numeric(a, b), 1e-6, 0.0);
    }
    // Kugel: k = 1/2
    close("Kugel", spheroid_k1(1.0, 0.9999), 0.5, 1e-3, 0.0);
}

#[test]
fn rk4_is_fourth_order() {
    let m = free_body();
    let fine = run(&m, start(), 0.0025, 4000).nu;
    let err = |dt: f64, n| {
        let c = run(&m, start(), dt, n).nu;
        (0..6).map(|i| (c[i] - fine[i]).abs()).fold(0.0, f64::max)
    };
    let ratio = err(0.08, 125) / err(0.04, 250);
    assert!((12.0..20.0).contains(&ratio), "Fehlerverhältnis {ratio}, erwartet 16");
}

#[test]
fn constraints_hold_locked_axes_and_do_no_work() {
    let m = free_body();
    let locks = Locks { heave: true, pitch: true, yaw: true };
    let mut s = State { q: Quat::from_euler(0.4, 0.0, 0.7), ..State::default() };
    // zulässige Geschwindigkeit: im Horizont gleiten und rollen
    let v = s.q.unrotate(Vec3::new(3.0, 1.0, 0.0));
    s.nu = [v.x, v.y, v.z, 0.3, 0.0, 0.0];
    let e0 = energy(&m, &s.nu);
    for _ in 0..4000 {
        s = rk4(&s, 0.005, |s| {
            let rhs = scale6(&kirchhoff(&m, &s.nu), -1.0);
            s.derivative(constrained_accel(&m, &rhs, s, &locks, 0.0).0)
        });
    }
    let (_, pitch, yaw) = s.q.to_euler();
    close("z", s.pos.z, 0.0, 0.0, 1e-8);
    close("Stampfwinkel", pitch, 0.0, 0.0, 1e-8);
    close("Kurs", yaw, 0.7, 0.0, 1e-8);
    close("Energie", energy(&m, &s.nu), e0, 1e-8, 0.0);
}
