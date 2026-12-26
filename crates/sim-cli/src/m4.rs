//! M4: Trimm der Segelstreifen optimieren und gegen die Referenz berichten.
use crate::*;
use sim_core::aero::strips::SailTrim;
use sim_core::trim::{apply, best_sail_trim, Steady};

const TRIMS: &str = "validation/m4_trim.csv";
const DT: f64 = 0.01;

fn with_sails(y: Yacht, sealed: bool) -> Res<Yacht> {
    let mut y = y.with_sails(&read("foils/sail.csv")?)?;
    y.sails.as_mut().ok_or("keine Segel")?.sealed = sealed;
    Ok(y)
}

/// Stufe M4 mit allen Freiheitsgraden
pub fn full(fit_gz: bool) -> Res<Yacht> {
    with_sails(strips(fit_gz, |_| {})?, true)
}

/// Sucht je Referenzpunkt den schnellsten Trimm mit der Hydrodynamik der Referenz
/// (M1) und schreibt `TRIMS`. Vier Punkte zusätzlich mit freiem Spalt unter der Fock.
pub fn trims() -> Res<()> {
    let points = csv("validation/reference/yd41_polar.csv")?;
    let boats = [with_sails(yacht()?, false)?, with_sails(yacht()?, true)?];
    let mut jobs: Vec<(usize, &Vec<f64>)> = points.iter().map(|r| (1, r)).collect();
    jobs.extend(points.iter().filter(|r| r[1] == 40.0).map(|r| (0, r)));
    let rows = parallel(&jobs, |(k, r)| {
        let mut sim = Sim::new(boats[*k].clone(), SimState::at_rest(), DEFAULT_DT);
        let wind = LogWind::from_twa(r[0] * REF_KNOT, r[1] * DEG);
        let guess = Steady { speed: r[2] * REF_KNOT, heel: r[3] * DEG, leeway: r[4] * DEG };
        let (x, s) = best_sail_trim(&mut sim, &wind, &guess)?;
        Some(format!(
            "{},{},{k},{:.4},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.4},{:.4},{:.4}\n",
            r[0],
            r[1],
            s.speed / REF_KNOT,
            s.heel / DEG,
            s.leeway / DEG,
            x[0] / DEG,
            x[1] / DEG,
            x[2] / DEG,
            x[3] / DEG,
            x[4],
            x[5],
            x[6]
        ))
    });
    let mut out = String::from(
        "# Schnellster Trimm der Segelstreifen, Hydrodynamik der Referenz; erzeugt mit `sailsim trim-m4`\n\
         tws_kn,twa_deg,sealed,v_kn,heel_deg,leeway_deg,sheet_main,sheet_jib,twist_main,twist_jib,camber_main,camber_jib,red\n",
    );
    for (j, r) in jobs.iter().zip(rows) {
        out += &r.ok_or_else(|| format!("kein Trimm für {} / {}", j.1[0], j.1[1]))?;
    }
    fs::write(TRIMS, out)?;
    Ok(())
}

fn set_trim(sim: &mut Sim, t: &[f64]) {
    apply(sim, &[t[6] * DEG, t[7] * DEG, t[8] * DEG, t[9] * DEG, t[10], t[11], t[12]]);
}

struct Point {
    dv: f64,
    dh: f64,
    rudder: f64,
}

impl Point {
    /// Plan 6.3, M4
    fn ok(&self) -> bool {
        self.dv.abs() <= 5.0 && self.dh.abs() <= 3.0
    }
    fn mark(&self) -> &str {
        if self.ok() {
            "ja"
        } else {
            "**nein**"
        }
    }
}

fn sail(y: &Yacht, r: &[f64], t: &[f64], lock_yaw: bool) -> Option<Point> {
    let (mut sim, wind) = start(y, r[0], r[1], 1.0, 2.0);
    set_trim(&mut sim, t);
    sim.dt = DT;
    sim.state.nu[0] = r[2] * REF_KNOT;
    sim.rest_booms(&wind);
    sim.locks.yaw = lock_yaw;
    let e = sim.settle(&FlatWater, &wind, 400.0)?;
    Some(Point {
        dv: 100.0 * (e.speed / REF_KNOT / r[2] - 1.0),
        dh: e.heel / DEG - r[3],
        rudder: sim.state.rudder / DEG,
    })
}

/// Auftriebs- und Widerstandsfläche (m²), Gleitzahl aus Kräften längs und quer
fn areas(drive: f64, side: f64, awa: f64, aws: f64) -> (f64, f64) {
    let q = 0.5 * sim_core::units::RHO_AIR * aws * aws;
    let (s, c) = awa.sin_cos();
    ((drive * s + side * c) / q, (side * s - drive * c) / q)
}

pub fn report(out: Option<&String>) -> Res<()> {
    let points = csv("validation/reference/yd41_polar.csv")?;
    let trims = csv(TRIMS)?;
    let trim = |r: &[f64], sealed: f64| {
        trims.iter().find(|t| t[0] == r[0] && t[1] == r[1] && t[2] == sealed).ok_or("Trimm fehlt: sailsim trim-m4")
    };
    let y = full(true)?;
    let pairs: Vec<(&Vec<f64>, &Vec<f64>)> =
        points.iter().map(|r| Ok((r, trim(r, 1.0)?))).collect::<Result<_, &str>>()?;
    let runs = parallel(&pairs, |(r, t)| (sail(&y, r, t, true), sail(&y, r, t, false)));
    let steady: Vec<Point> =
        pairs.iter().map(|(r, t)| Point { dv: 100.0 * (t[3] / r[2] - 1.0), dh: t[4] - r[3], rudder: 0.0 }).collect();
    let good = |p: &Option<Point>| p.as_ref().is_some_and(Point::ok);
    let n = [
        steady.iter().filter(|p| p.ok()).count(),
        runs.iter().filter(|p| good(&p.0)).count(),
        runs.iter().filter(|p| good(&p.1)).count(),
    ];
    let mut s = format!(
        "# M4: Segelstreifen, YD-41\n\n\
         Erzeugt mit `sailsim trim-m4` (Trimm, `{TRIMS}`) und `sailsim report-m4 docs/m4_bericht.md`. Nicht von Hand ändern.\n\n\
         **Kriterium M4 (Fahrt 5 %, Krängung 3°): {}.** {} von 24 Punkten mit sechs Freiheitsgraden, {} mit gesperrtem \
         Gieren, {} stationär mit der Hydrodynamik der Referenz. Erläuterung in [validierung.md](validierung.md).\n\n\
         ## Polare\n\n\
         Trimm je Punkt auf höchste Fahrt optimiert. „Stationär“ tauscht nur die Segel gegen die Referenz und ist der \
         reinste Vergleich. Die 6-DOF-Spalten enthalten zusätzlich die Abweichungen aus M3. Ruder positiv = leegierig.\n\n\
         | TWS | TWA | stationär: Fahrt Δ % | Krängung Δ ° | ok | gesperrt: Fahrt Δ % | Krängung Δ ° | ok | frei: Fahrt Δ % | Krängung Δ ° | Ruder ° | ok |\n\
         |--:|--:|--:|--:|:-:|--:|--:|:-:|--:|--:|--:|:-:|\n",
        if n[2] == 24 { "erfüllt" } else { "NICHT an allen Punkten erfüllt" },
        n[2],
        n[1],
        n[0]
    );
    for (((r, _), p), (lock, free)) in pairs.iter().zip(&steady).zip(&runs) {
        let none = "kein Gleichgewicht | –";
        let l = lock
            .as_ref()
            .map_or(format!("{none} | **nein**"), |p| format!("{:+.1} | {:+.1} | {}", p.dv, p.dh, p.mark()));
        let f = free.as_ref().map_or(format!("{none} | – | **nein**"), |p| {
            format!("{:+.1} | {:+.1} | {:.1} | {}", p.dv, p.dh, p.rudder, p.mark())
        });
        let _ = writeln!(s, "| {} | {} | {:+.1} | {:+.1} | {} | {l} | {f} |", r[0], r[1], p.dv, p.dh, p.mark());
    }

    s.push_str(
        "\n## Trimm und Segelkräfte\n\n\
         Winkel in Grad, Groß / Fock. CL·A und CD·A in m² aus den Kräften im jeweiligen Optimum, Streifen gegen ORC \
         mit `flat` und `RED` der Referenz bei derselben Anströmung.\n\n\
         | TWS | TWA | AWA | Schot | Twist | Wölbung % | RED | CL·A | ORC | CD·A | ORC | CL/CD | ORC |\n\
         |--:|--:|--:|:-:|:-:|:-:|--:|--:|--:|--:|--:|--:|--:|\n",
    );
    let quasi = with_sails(yacht()?, true)?;
    for (r, t) in &pairs {
        let (mut sim, wind) = start(&quasi, r[0], r[1], r[5], 2.0);
        set_trim(&mut sim, t);
        // Zustand des Optimums nachstellen: Nord ist der Kurs der Bahn
        let at = Steady { speed: t[3] * REF_KNOT, heel: t[4] * DEG, leeway: t[5] * DEG };
        let found = sim_core::trim::steady(&mut sim, &wind, &at).is_some();
        let o = sim.output(&FlatWater, &wind);
        let sum = |c: &[Component], o: &Output| {
            let f = |i: usize| c.iter().map(|c| o.track_loads[*c as usize][i]).sum::<f64>();
            areas(f(0), f(1) / o.heel.cos(), o.aero.awa, o.aero.aws)
        };
        let (l, d) = sum(&[Component::Main, Component::Jib], &o);
        sim.yacht.sails = None;
        sim.controls.red = r[6];
        let (l0, d0) = sum(&[Component::Sails], &sim.output(&FlatWater, &wind));
        let strip = if found {
            format!("{l:.0} | {l0:.0} | {d:.1} | {d0:.1} | {:.1} | {:.1}", l / d, l0 / d0)
        } else {
            format!("– | {l0:.0} | – | {d0:.1} | – | {:.1}", l0 / d0)
        };
        let _ = writeln!(
            s,
            "| {} | {} | {:.0} | {:.0} / {:.0} | {:.0} / {:.0} | {:.0} / {:.0} | {:.2} | {strip} |",
            r[0],
            r[1],
            o.aero.awa / DEG,
            t[6],
            t[7],
            t[8],
            t[9],
            100.0 * t[10],
            100.0 * t[11],
            t[12]
        );
    }

    s.push_str(
        "\n## Unterliek der Fock\n\n\
         Grundannahme: Die Fock schließt mit dem Deck ab, die Zirkulation läuft durch den Rumpf bis zur Wasserfläche. \
         Vergleich mit freiem Spalt, stationär, Trimm jeweils neu optimiert.\n\n\
         | TWS | TWA | geschlossen: Fahrt Δ % | freier Spalt: Fahrt Δ % |\n|--:|--:|--:|--:|\n",
    );
    for r in points.iter().filter(|r| r[1] == 40.0) {
        let dv = |k: f64| -> Res<f64> { Ok(100.0 * (trim(r, k)?[3] / r[2] - 1.0)) };
        let _ = writeln!(s, "| {} | {} | {:+.1} | {:+.1} |", r[0], r[1], dv(1.0)?, dv(0.0)?);
    }

    s.push_str("\n## Wende\n\nTWS 10 kn, TWA 45°, feste Schoten 5° / 11°. Bei t = 0 springt der Sollkurs um 90°.\n\n");
    s += &maneuver(&y, 45.0, 90.0, [(0.0, [5.0, 11.0]), (0.0, [5.0, 11.0])]);
    s.push_str(
        "\n## Halse\n\nTWS 10 kn, TWA 150°. Bei t = 0 werden die Schoten auf 10° dichtgeholt, der Sollkurs springt um \
         60°; bei 15 s werden sie wieder gefiert.\n\n",
    );
    s += &maneuver(&y, 150.0, -60.0, [(0.0, [10.0, 10.0]), (15.0, [70.0, 70.0])]);

    let (r, t) = pairs[10];
    let (mut sim, wind) = start(&y, r[0], r[1], 1.0, 2.0);
    set_trim(&mut sim, t);
    sim.dt = DT;
    sim.state.nu[0] = r[2] * REF_KNOT;
    sim.rest_booms(&wind);
    sim.settle(&FlatWater, &wind, 400.0).ok_or("kein Gleichgewicht")?;
    let _ = write!(
        s,
        "\n## Kraftbilanz, TWS {} kn, TWA {}°\n\nMomente im Körpersystem um O.\n\n{}",
        r[0],
        r[1],
        balance(&sim, &wind)
    );
    match out {
        Some(p) => fs::write(p, s)?,
        None => println!("{s}"),
    }
    eprintln!("Kriterium M4: {}/24 mit 6 DOF, {}/24 gesperrt, {}/24 stationär", n[2], n[1], n[0]);
    Ok(())
}

/// 90 s Anlauf, dann Kurswechsel; `sheets`: Zeitpunkt und Schotwinkel Groß, Fock
fn maneuver(y: &Yacht, twa: f64, turn: f64, sheets: [(f64, [f64; 2]); 2]) -> String {
    let (mut sim, wind) = start(y, 10.0, twa, 1.0, 2.0);
    let before = sheets[1].1;
    let set = |sim: &mut Sim, a: [f64; 2]| {
        sim.controls.trim = SailTrim {
            sheet: [a[0] * DEG, a[1] * DEG, 0.0],
            twist: [12.0 * DEG, 15.0 * DEG, 15.0 * DEG],
            camber: [0.12; 3],
        };
    };
    set(&mut sim, before);
    sim.dt = DT;
    sim.state.nu[0] = 3.0;
    sim.rest_booms(&wind);
    let mut jump = 0.0f64;
    let run = |sim: &mut Sim, t: f64, jump: &mut f64| {
        let mut last = sim.output(&FlatWater, &wind).accel;
        for _ in 0..(t / DT).round() as usize {
            sim.step(&FlatWater, &wind);
            let a = sim.output(&FlatWater, &wind).accel;
            *jump = (0..6).fold(*jump, |j, i| j.max((a[i] - last[i]).abs()));
            last = a;
        }
    };
    run(&mut sim, 90.0, &mut 0.0);
    sim.controls.course = turn * DEG;
    set(&mut sim, sheets[0].1);
    let mut s = String::from(
        "| t s | Fahrt kn | Kurs ° | Baum ° | Fock ° | Ruder ° | Rollwinkel ° |\n|--:|--:|--:|--:|--:|--:|--:|\n",
    );
    let mut at = 0.0;
    for t in [0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 15.0, 20.0, 30.0, 60.0, 120.0] {
        run(&mut sim, t - at, &mut jump);
        at = t;
        let (roll, _, yaw) = sim.state.q.to_euler();
        let v = sim.output(&FlatWater, &wind).speed / REF_KNOT;
        let (b, r) = (sim.state.boom.map(|b| b / DEG), sim.state.rudder / DEG);
        let _ =
            writeln!(s, "| {t} | {v:.2} | {:.0} | {:.0} | {:.0} | {r:.0} | {:.1} |", yaw / DEG, b[0], b[1], roll / DEG);
        if t == sheets[1].0 {
            set(&mut sim, sheets[1].1);
        }
    }
    let _ = writeln!(s, "\nGrößte Änderung einer Beschleunigung je Schritt (10 ms): {jump:.3} m/s² bzw. rad/s².");
    s
}
