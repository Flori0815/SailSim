//! Schnellster Trimm der Obrigado mit Code 0, mit und ohne Fock dahinter.
use crate::*;
use sim_core::aero::strips::SailTrim;
use sim_core::trim::*;

const TRIMS: &str = "validation/code0_trim.csv";
const WINDS: [f64; 3] = [6.0, 10.0, 14.0];
const ANGLES: [f64; 6] = [50.0, 60.0, 75.0, 90.0, 110.0, 135.0];
/// Fock, Code 0
const SETS: [(f64, f64); 3] = [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];

/// Schoten Groß, Fock, Code 0; Twist innen, Code 0; Wölbung Groß, Code 0. Untergrenze der
/// Schot des Code 0: Holepunkt an der Fußreling, atan(1,5 m / 8,3 m Unterliek)
const BOUNDS: [(f64, f64); 7] = [
    (0.0, 85.0 * DEG),
    (8.0 * DEG, 85.0 * DEG),
    (10.0 * DEG, 85.0 * DEG),
    (0.0, 30.0 * DEG),
    (0.0, 30.0 * DEG),
    (0.04, 0.14),
    (0.04, 0.16),
];

fn set(s: &mut Sim, x: &[f64; 7]) {
    s.controls.trim = SailTrim { sheet: [x[0], x[1], x[2]], twist: [x[3], x[3], x[4]], camber: [x[5], 0.12, x[6]] };
}

pub fn trims() -> Res<()> {
    let boat = Boat::from_toml(&read("boats/obrigado.toml")?)?;
    let y = Yacht::new(boat, tables()?).with_sails(&read("foils/sail.csv")?)?;
    let jobs: Vec<(f64, f64, (f64, f64))> =
        WINDS.iter().flat_map(|w| ANGLES.iter().flat_map(move |a| SETS.map(|s| (*w, *a, s)))).collect();
    let rows = parallel(&jobs, |(w, a, (furl, code0))| {
        let t0 = std::time::Instant::now();
        let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
        (sim.controls.furl, sim.controls.code0) = (*furl, *code0);
        let wind = LogWind::from_twa(w * REF_KNOT, a * DEG);
        let start = Steady { speed: 2.8, heel: 8.0 * DEG, leeway: 2.0 * DEG };
        let awa = (w * (a * DEG).sin()).atan2(start.speed / REF_KNOT + w * (a * DEG).cos());
        // Anstellung am Unterliek je Segel, dazu Twist
        let guess = |inner: f64, outer: f64, twist: f64| {
            let x = [
                awa - (inner + 10.0) * DEG,
                awa - (inner + 4.0) * DEG,
                awa - outer * DEG,
                twist * DEG,
                twist * DEG,
                0.10,
                0.13,
            ];
            core::array::from_fn(|i| x[i].clamp(BOUNDS[i].0, BOUNDS[i].1))
        };
        let (x, s) = [guess(14.0, 22.0, 8.0), guess(20.0, 26.0, 12.0), guess(8.0, 14.0, 12.0)]
            .iter()
            .filter_map(|x0| maximize_speed(&mut sim, &wind, &start, &BOUNDS, x0, set))
            .max_by(|a, b| a.1.speed.total_cmp(&b.1.speed))?;
        eprintln!(
            "{w} kn, {a}°, Fock {furl}, Code 0 {code0}: {:.2} kn nach {:.0} s",
            s.speed / REF_KNOT,
            t0.elapsed().as_secs_f64()
        );
        let d = |v: f64| v / DEG;
        Some(format!(
            "{w},{a},{furl},{code0},{:.3},{:.2},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.3},0.12,{:.3}\n",
            s.speed / REF_KNOT,
            d(s.heel),
            d(x[0]),
            d(x[1]),
            d(x[2]),
            d(x[3]),
            d(x[3]),
            d(x[4]),
            x[5],
            x[6]
        ))
    });
    let mut out = String::from(
        "# Obrigado, schnellster Trimm je Segelgarderobe (furl = Fock, code0), Hydrodynamik der Stufe A; erzeugt mit `sailsim trim-code0`\n\
         tws_kn,twa_deg,furl,code0,v_kn,heel_deg,sheet_main,sheet_jib,sheet_code0,twist_main,twist_jib,twist_code0,camber_main,camber_jib,camber_code0\n",
    );
    for (j, r) in jobs.iter().zip(rows) {
        match r {
            Some(r) => out += &r,
            None => eprintln!("kein Gleichgewicht bei {j:?}"),
        }
    }
    fs::write(TRIMS, out)?;
    Ok(())
}
