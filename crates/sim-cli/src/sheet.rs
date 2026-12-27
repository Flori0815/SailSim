//! Kennlinie der Segel bei fester Schot, schreibt crates/sim-core/src/aero/sheet.csv
use crate::*;
use sim_core::aero::strips::{SailTrim, SAILS};
use sim_core::env::WindField;
use sim_core::math::split;
use sim_core::trim::{best_sail_trim, Steady};

const TWA: [f64; 9] = [40.0, 50.0, 60.0, 75.0, 90.0, 105.0, 120.0, 135.0, 155.0];
/// Windwinkel, auf die der Trimm umgerechnet wird
const TRIM: [f64; 9] = [25.0, 32.0, 40.0, 50.0, 60.0, 75.0, 90.0, 110.0, 140.0];
const OFF: [f64; 15] = [-30.0, -20.0, -15.0, -12.0, -9.0, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0, 12.0, 15.0, 20.0, 30.0];
/// Mäßiger Wind: volle Segel, Krängung zählt schon mit
const TWS: f64 = 10.0;

pub fn write() -> Res<()> {
    let b = Boat::from_toml(&read("boats/obrigado.toml")?)?;
    let y = strips(false, |x| *x = b.clone())?.with_sails(&read("foils/sail.csv")?)?;
    let jobs: Vec<_> = [false, true].iter().flat_map(|c| TWA.map(|a| (*c, a))).collect();
    let curves = parallel(&jobs, |(code0, twa)| {
        let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
        if *code0 {
            (sim.controls.furl, sim.controls.code0) = (0.0, 1.0);
        }
        let wind = LogWind::from_twa(TWS * REF_KNOT, twa * DEG);
        let (x, s) = [(5.5, 12.0), (6.5, 8.0), (4.5, 5.0)].iter().find_map(|(v, h)| {
            best_sail_trim(&mut sim, &wind, &Steady { speed: v * REF_KNOT, heel: h * DEG, leeway: 3.0 * DEG })
        })?;
        sim_core::trim::apply(&mut sim, &x);
        let trim = sim.controls.trim;
        let set = sim.controls.sail_set();
        // Anströmung am Segel ohne Krängung, mit dem Windprofil über die Höhe
        let v = s.speed;
        let flow = |off: f64, p: Vec3| {
            let w = wind.velocity(Vec3::new(0.0, 0.0, p.z), 0.0) - Vec3::X * v;
            let (sin, cos) = (off * DEG).sin_cos();
            // Wind von Steuerbord: raumer heißt, die Strömung dreht nach vorn
            Vec3::new(w.x * cos - w.y * sin, w.x * sin + w.y * cos, 0.0)
        };
        let z = sim.yacht.aero.plan(set).z_sails;
        let mean = flow(0.0, Vec3::new(0.0, 0.0, -z));
        let awa = mean.y.abs().atan2(-mean.x) / DEG;
        let c = OFF.map(|off| forces(&sim, set, &trim, |p| flow(off, p), z));
        Some((awa, c.map(|f| [f[0] / c[7][0], f[1] / c[7][1]]), c[7], x))
    });
    let mut out = String::from(
        "# Obrigado: Auftrieb und Widerstand der Segel bei fester Schot, bezogen auf den Trimm. Erzeugt mit `sailsim sheet`\n\
         # code0: 0 = Groß und Fock, 1 = Groß und Code 0. trimm: scheinbarer Windwinkel des Trimms, ab: Abweichung, Grad\n\
         code0,trimm,ab,auftrieb,widerstand\n",
    );
    for (k, curves) in curves.chunks(TWA.len()).enumerate() {
        let mut known: Vec<_> = curves.iter().flatten().collect();
        known.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (awa, c, f, x) in &known {
            let row: Vec<String> = c.iter().map(|r| format!("{:.2}/{:.2}", r[0], r[1])).collect();
            println!(
                "code0 {k} AWA {awa:.0}° L/D {:.1} Schot {:.0}/{:.0}: {}",
                f[0] / f[1],
                x[0] / DEG,
                x[1] / DEG,
                row.join(" ")
            );
        }
        for t in TRIM {
            let i = known.partition_point(|c| c.0 <= t).clamp(1, known.len() - 1);
            let (a, b) = (known[i - 1], known[i]);
            let f = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            for (j, off) in OFF.iter().enumerate() {
                let r = [0, 1].map(|n| a.1[j][n] + f * (b.1[j][n] - a.1[j][n]));
                let _ = writeln!(out, "{k},{t},{off},{:.3},{:.3}", r[0], r[1]);
            }
        }
    }
    fs::write("crates/sim-core/src/aero/sheet.csv", out)?;
    Ok(())
}

/// Auftrieb und Widerstand gegen die Anströmung in Schwerpunkthöhe, Mittel über die Zeit nach dem Einschwingen
fn forces(
    sim: &Sim,
    set: sim_core::aero::strips::SailSet,
    trim: &SailTrim,
    flow: impl Fn(Vec3) -> Vec3 + Copy,
    z: f64,
) -> [f64; 2] {
    const STEP: f64 = 0.01;
    let sails = sim.yacht.sails.as_ref().expect("Segelstreifen");
    let boom = sails.boom_rest(set, trim, flow);
    let rig = sails.rig(set, &boom, trim, flow);
    let mut gamma = [0.0; sim_core::aero::strips::N_SAIL];
    let mean = flow(Vec3::new(0.0, 0.0, -z));
    let e = mean * (1.0 / mean.norm());
    let mut sum = [0.0; 2];
    for i in 0..3000 {
        let l = sails.evaluate(&rig, &gamma, &boom, trim, flow, 4.0 * STEP);
        gamma.iter_mut().zip(l.gamma_rate).for_each(|(g, r)| *g += STEP * r);
        if i >= 2000 {
            let f = (0..SAILS).fold(Vec3::ZERO, |a, k| a + split(&l.load[k]).0);
            // Auftrieb quer zur Strömung, nach Lee und vorn positiv
            let side = f.x * e.y.abs() - f.y * e.x * e.y.signum();
            sum[0] += side / 1000.0;
            sum[1] += f.dot(e) / 1000.0;
        }
    }
    sum
}
