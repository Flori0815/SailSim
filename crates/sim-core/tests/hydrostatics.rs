//! Plan 6.1 und M2: Quader gegen Formel, Schwimmlage, Rumpfnetz der YD-41.
mod common;
use common::*;
use sim_core::body::*;
use sim_core::env::{FlatWater, WaterSurface};
use sim_core::hull::floating::Floating;
use sim_core::hull::form::{HullForm, Resolution};
use sim_core::hull::mesh::Mesh;
use sim_core::math::*;
use sim_core::units::*;

const L: f64 = 10.0;
const B: f64 = 3.0;
const T: f64 = 0.5;

/// Quader, Unterkante bei z = T, Oberkante bei z = −1,5
fn quader() -> Mesh {
    let mut m = Mesh::default();
    let mut p = |x: f64, y: f64, z: f64| m.vertex(Vec3::new(x * L / 2.0, y * B / 2.0, z));
    let (t, h) = (T, -1.5);
    let v = [
        p(1., 1., t),
        p(1., -1., t),
        p(-1., -1., t),
        p(-1., 1., t),
        p(1., 1., h),
        p(1., -1., h),
        p(-1., -1., h),
        p(-1., 1., h),
    ];
    for [a, b, c, d] in [[0, 3, 2, 1], [4, 5, 6, 7], [0, 4, 7, 3], [1, 2, 6, 5], [0, 1, 5, 4], [3, 7, 6, 2]] {
        m.quad(v[a], v[b], v[c], v[d]);
    }
    m
}

fn floating_box(zg: f64) -> Floating {
    Floating { mesh: quader(), mass: RHO_WATER * L * B * T, cog: Vec3::new(0.0, 0.0, zg) }
}

#[test]
fn box_buoyancy_matches_archimedes() {
    let m = quader();
    let (closure, vol) = m.closure_and_volume();
    assert!(closure.norm() < 1e-12);
    close("Volumen", vol, L * B * 2.0, 1e-12, 0.0);
    let p = m.pressure(Vec3::ZERO, Quat::default(), &FlatWater, 0.0);
    close("Auftrieb", -p.load[2], RHO_WATER * G * L * B * T, 1e-12, 0.0);
    close("benetzte Fläche", p.wetted_area, L * B + 2.0 * T * (L + B), 1e-12, 0.0);
    // ganz getaucht und beliebig gedreht: ρgV senkrecht nach oben im Volumenschwerpunkt
    let (pos, q) = (Vec3::new(4.0, 5.0, 20.0), Quat::from_euler(0.7, -0.4, 2.0));
    let (f, mo) = split(&m.pressure(pos, q, &FlatWater, 0.0).load);
    let up = q.unrotate(Vec3::Z * (-RHO_WATER * G * vol));
    assert!((f - up).norm() < 1e-9 * up.norm());
    assert!((mo - Vec3::new(0.0, 0.0, -0.5).cross(up)).norm() < 1e-9 * up.norm());
}

#[test]
fn box_gz_matches_wall_sided_formula() {
    // BM = B²/(12T); für senkrechte Wände exakt: GZ = sin φ (GM + ½ BM tan² φ)
    let (zg, bm) = (-0.3, B * B / (12.0 * T));
    let gm = bm - 0.5 * T + zg; // Auftriebsschwerpunkt T/2 unter Wasser, z nach unten
    let b = floating_box(zg);
    close("GM", b.gm().unwrap(), gm, 1e-5, 0.0);
    // Kante taucht aus bei tan φ = 2T/B, also 18,4°
    for deg in [5.0f64, 10.0, 18.0] {
        let phi = deg * DEG;
        let f = b.float_at(phi).unwrap();
        close(&format!("GZ {deg}°"), f.gz, phi.sin() * (gm + 0.5 * bm * phi.tan().powi(2)), 1e-8, 0.0);
        assert!(f.weight_error.abs() < 1e-8 && f.trim.abs() < 1e-9);
    }
}

#[test]
fn box_roll_period_matches_formula() {
    let b = floating_box(0.0); // Schwerpunkt in O: Rollen und Seitwärtsbewegung entkoppelt
    let ixx = b.mass * 1.0;
    let m = rigid_mass(b.mass, b.cog, [ixx, b.mass * 9.0, b.mass * 9.0]);
    let mut s = State { q: Quat::from_euler(0.02, 0.0, 0.0), ..State::default() };
    let dt = 0.005;
    let (mut crossings, mut t, mut last) = (vec![], 0.0, s.q.to_euler().0);
    while crossings.len() < 11 {
        s = rk4(&s, dt, |s| {
            let p = b.mesh.pressure(s.pos, s.q, &FlatWater, 0.0).load;
            let w = join(s.q.unrotate(Vec3::Z * (b.mass * G)), Vec3::ZERO);
            s.derivative(solve(&m, &add6(&add6(&p, &w), &scale6(&kirchhoff(&m, &s.nu), -1.0))))
        });
        t += dt;
        let roll = s.q.to_euler().0;
        if roll * last < 0.0 {
            crossings.push(t - dt * roll / (roll - last));
        }
        last = roll;
        assert!(t < 100.0, "keine Schwingung");
    }
    let period = (crossings[10] - crossings[0]) / 5.0;
    let gm = B * B / (12.0 * T) - 0.5 * T;
    // T = 2π k/√(g GM), k = 1 m
    close("Rollperiode", period, 2.0 * std::f64::consts::PI / (G * gm).sqrt(), 1e-3, 0.0);
}

/// Um h gehobener Wasserspiegel: prüft, dass das Netz `elevation` und
/// `dynamic_pressure` wirklich benutzt (Vorbereitung Seegang).
struct Raised(f64);
impl WaterSurface for Raised {
    fn elevation(&self, _: f64, _: f64, _: f64) -> f64 {
        self.0
    }
    fn dynamic_pressure(&self, _: Vec3, _: f64) -> f64 {
        RHO_WATER * G * self.0
    }
    fn velocity(&self, _: Vec3, _: f64) -> Vec3 {
        Vec3::ZERO
    }
}

#[test]
fn mesh_follows_the_water_surface() {
    let m = quader();
    let q = Quat::from_euler(0.2, 0.05, 0.3);
    let a = m.pressure(Vec3::ZERO, q, &FlatWater, 0.0);
    let b = m.pressure(Vec3::new(0.0, 0.0, -0.25), q, &Raised(0.25), 0.0);
    for i in 0..6 {
        close("Last", b.load[i], a.load[i], 1e-9, 1e-6);
    }
}

#[test]
fn hull_reproduces_main_dimensions() {
    let b = boat();
    let f = HullForm::fit(&b.hull, Resolution::default()).unwrap();
    let (vol, wsa, lcb) = f.below_water();
    close("Volumen", vol, b.hull.volume, 1e-6, 0.0);
    close("benetzte Fläche", wsa, b.hull.wetted_area, 1e-6, 0.0);
    close("LCB", lcb, b.hull.lcb, 0.0, 1e-6);
    let max = |g: fn(&Vec3) -> f64| f.hull.verts.iter().map(g).fold(f64::MIN, f64::max);
    close("Breite", 2.0 * max(|v| v.y), b.hull.boa, 1e-12, 0.0);
    close("Tiefgang", max(|v| v.z), b.hull.tc, 1e-12, 0.0);
    close("Länge", max(|v| v.x) + max(|v| -v.x), b.hull.loa, 1e-12, 0.0);
    let all = f.with_appendages(&b);
    let (closure, _) = all.closure_and_volume();
    assert!(closure.norm() < 1e-9, "Netz offen: {closure:?}");
    assert!((500..=2000).contains(&all.tris.len()), "{} Dreiecke", all.tris.len());
}

#[test]
fn lcb_can_be_shifted() {
    let mut b = boat();
    b.hull.lcb = -0.3;
    let f = HullForm::fit(&b.hull, Resolution::default()).unwrap();
    let (vol, _, lcb) = f.below_water();
    close("LCB", lcb, -0.3, 0.0, 1e-3);
    close("Volumen", vol, b.hull.volume, 1e-3, 0.0);
}

#[test]
fn yd41_floats_on_its_lines() {
    let y = yacht_mesh();
    let f = y.floating.as_ref().unwrap();
    let s = f.float_at(0.0).unwrap();
    // Plan 6.1: Verdrängung und Trimm auf 0,1 %
    assert!(s.weight_error.abs() < 1e-3);
    close("Trimm", s.trim, 0.0, 0.0, 1e-3);
    assert!(s.sinkage.abs() < 0.01, "Absenkung {} m", s.sinkage);
    close("GM", f.gm().unwrap(), y.boat.hull.gm, 1e-4, 0.0);
}

#[test]
fn yd41_mesh_is_fine_enough() {
    let b = boat();
    let gz = |res| {
        let mesh = HullForm::fit(&b.hull, res).unwrap().with_appendages(&b);
        let mut f = Floating { mesh, mass: b.hull.mass, cog: Vec3::ZERO };
        f.place_cog(b.hull.gm).unwrap();
        [10.0, 20.0, 30.0].map(|d| f.float_at(d * DEG).unwrap().gz)
    };
    let (a, f) = (gz(Resolution::default()), gz(Resolution { half_length: 28, below: 16, above: 8 }));
    for i in 0..3 {
        close("GZ grob/fein", a[i], f[i], 5e-3, 0.0);
    }
}

/// Das M2-Kriterium (5 % bis 30°) ist mit der Grundannahme NICHT erfüllt, siehe
/// docs/m2_bericht.md. Der Test hält die dokumentierten Werte fest, damit sie
/// sich nicht unbemerkt ändern. Er ist kein Nachweis des Kriteriums.
#[test]
fn yd41_gz_is_as_documented() {
    let y = yacht_mesh();
    let f = y.floating.as_ref().unwrap();
    for (deg, gz) in [(10.0, 0.381), (20.0, 0.630), (30.0, 0.775)] {
        close(&format!("GZ {deg}°"), f.float_at(deg * DEG).unwrap().gz, gz, 0.0, 1e-3);
    }
}
