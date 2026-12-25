//! Kommandozeile: Zeitreihen und Validierungsbericht. Aus dem Repo-Wurzelverzeichnis starten.
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::sim::*;
use sim_core::tables::OrcTables;
use sim_core::units::{DEG, REF_KNOT};
use std::fmt::Write as _;
use std::fs;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "\
sailsim report [datei.md]                      Vergleich aller 24 Punkte mit Python-VPP
sailsim series TWS TWA FLAT RED SEKUNDEN       Zeitreihe aus der Ruhe als CSV (10 Hz)
sailsim balance TWS TWA FLAT RED               Gleichgewicht mit Kraftbilanz
TWS in Knoten (0,5144 m/s wie in der Referenz), TWA in Grad, positiv = Wind von Steuerbord.";

fn read(path: &str) -> Res<String> {
    fs::read_to_string(path).map_err(|e| format!("{path}: {e} (ORC-Tabellen: scripts/fetch_orc.sh)").into())
}

fn yacht() -> Res<Yacht> {
    let t = |n: &str| read(&format!("data/orc/{n}"));
    let tables = OrcTables::parse(
        &t("main.dat")?,
        &t("jib.dat")?,
        &t("fcdmult.dat")?,
        &t("kheff.dat")?,
        &t("rrk.dat")?,
        &t("ORCi_Drag_Surfaces.csv")?,
    )?;
    Ok(Yacht::new(Boat::from_toml(&read("boats/yd41.toml")?)?, tables))
}

fn start(y: &Yacht, tws: f64, twa: f64, flat: f64, red: f64) -> (Sim, LogWind) {
    let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
    sim.controls = Controls { flat, red, course: 0.0 };
    (sim, LogWind::from_twa(tws * REF_KNOT, twa * DEG))
}

fn csv(path: &str) -> Res<Vec<Vec<f64>>> {
    read(path)?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').map(|v| Ok(v.parse()?)).collect())
        .collect()
}

fn balance(sim: &Sim, wind: &LogWind) -> String {
    let o = sim.output(&FlatWater, wind);
    let mut s = String::from("| Komponente | längs N | nach Lee N | krängend N·m |\n|---|---:|---:|---:|\n");
    let mut sum = [0.0; 3];
    for c in Component::ALL {
        let l = o.track_loads[c as usize];
        let on = sim.enabled.get(c);
        let note = if on { "" } else { " (abgeschaltet)" };
        let _ = writeln!(s, "| {}{note} | {:.1} | {:.1} | {:.0} |", c.label(), l[0], l[1], l[3]);
        if on {
            for (t, v) in sum.iter_mut().zip([l[0], l[1], l[3]]) {
                *t += v;
            }
        }
    }
    // + 0.0 macht aus -0.0 eine 0.0
    let r = |v: f64, k: f64| (v * k).round() / k + 0.0;
    let _ = writeln!(s, "| **Summe** | {:.1} | {:.1} | {:.0} |", r(sum[0], 10.0), r(sum[1], 10.0), r(sum[2], 1.0));
    s
}

fn report(out: Option<&String>) -> Res<bool> {
    let y = yacht()?;
    let mut s = String::from(
        "# M1: Vergleich mit Python-VPP, YD-41, Groß + J1\n\n\
         Erzeugt mit `cargo run --release -p sim-cli -- report docs/m1_bericht.md`. Nicht von Hand ändern.\n\n\
         Jeder Punkt startet aus der Ruhe und läuft bis zum Gleichgewicht. `flat` und `RED` kommen aus der Referenz, \
         Tauchen, Stampfen und Gieren sind gesperrt. Kalibrierfaktoren: keine.\n\n\
         ## Widerstand aufrecht, ohne Seitenkraft (Grenze 0,5 %)\n\n\
         | kn | Restwiderstand N | Referenz | Reibung N | Referenz | größte Abw. % |\n|---:|---:|---:|---:|---:|---:|\n",
    );
    let mut ok = true;
    for r in csv("validation/reference/yd41_resistance.csv")? {
        let h = y.hydro.forces(r[0] * REF_KNOT, 0.0, 0.0, 0.0, None);
        let rv = h.hull_friction + h.appendage_friction;
        let e = 100.0 * (h.residuary / r[2] - 1.0).abs().max((rv / r[3] - 1.0).abs());
        ok &= e <= 0.5;
        let _ = writeln!(s, "| {} | {:.1} | {:.1} | {rv:.1} | {:.1} | {e:.4} |", r[0], h.residuary, r[2], r[3]);
    }
    s.push_str(
        "\n## Polare (Grenzen: Fahrt 1 %, Krängung 0,5°, Abdrift 0,2°)\n\n\
         | TWS | TWA | flat | RED | Fahrt kn | Ref. | Δ % | Krängung ° | Ref. | Δ ° | Abdrift ° | Ref. | Δ ° | Einschwingen s | ok |\n\
         |--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|:-:|\n",
    );
    let (mut worst, mut n_ok, mut n, mut munk) = ([0.0f64; 3], 0, 0, [0.0f64; 3]);
    let mut balances = String::new();
    for r in csv("validation/reference/yd41_polar.csv")? {
        n += 1;
        let (mut sim, wind) = start(&y, r[0], r[1], r[5], r[6]);
        let Some(e) = sim.settle(&FlatWater, &wind, 1200.0) else {
            let _ = writeln!(s, "| {} | {} | kein Gleichgewicht in 1200 s |", r[0], r[1]);
            continue;
        };
        let (v, heel, lee) = (e.speed / REF_KNOT, e.heel / DEG, e.leeway / DEG);
        let d = [100.0 * (v / r[2] - 1.0), heel - r[3], lee - r[4]];
        let good = d[0].abs() <= 1.0 && d[1].abs() <= 0.5 && d[2].abs() <= 0.2;
        n_ok += good as usize;
        for (w, x) in worst.iter_mut().zip(d) {
            *w = w.max(x.abs());
        }
        let _ = writeln!(
            s,
            "| {} | {} | {:.3} | {:.3} | {v:.3} | {:.3} | {:.4} | {heel:.2} | {:.2} | {:.4} | {lee:.2} | {:.2} | {:.4} | {:.0} | {} |",
            r[0], r[1], r[5], r[6], r[2], d[0].abs(), r[3], d[1].abs(), r[4], d[2].abs(), e.time,
            if good { "ja" } else { "**nein**" }
        );
        if (r[0], r[1]) == (10.0, 40.0) || (r[0], r[1]) == (20.0, 90.0) {
            let _ = write!(balances, "\n### TWS {} kn, TWA {}°\n\n{}", r[0], r[1], balance(&sim, &wind));
        }
        // Wirkung des Munk-Moments, das der Referenz fehlt
        sim.enabled.set(Component::Munk, true);
        if let Some(m) = sim.settle(&FlatWater, &wind, 1200.0) {
            let dm = [100.0 * (m.speed / e.speed - 1.0), (m.heel - e.heel) / DEG, (m.leeway - e.leeway) / DEG];
            for (w, x) in munk.iter_mut().zip(dm) {
                *w = w.max(x.abs());
            }
        }
    }
    ok &= n == 24 && n_ok == n;
    let _ = write!(
        s,
        "\n**{n_ok} von {n} Punkten innerhalb der Grenzen.** Größte Abweichung: Fahrt {:.4} %, Krängung {:.4}°, Abdrift {:.4}°.\n\n\
         Mit eingeschaltetem Munk-Moment (fehlt in der Referenz, in M1 aus) ändern sich die Gleichgewichte um höchstens \
         {:.2} % Fahrt, {:.2}° Krängung, {:.2}° Abdrift.\n\n## Kraftbilanz, Beispiele\n{balances}",
        worst[0], worst[1], worst[2], munk[0], munk[1], munk[2]
    );
    match out {
        Some(p) => fs::write(p, s)?,
        None => println!("{s}"),
    }
    eprintln!("{n_ok}/{n} Punkte ok, Widerstand und Polare {}", if ok { "bestanden" } else { "NICHT bestanden" });
    Ok(ok)
}

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let nums = |n: usize| -> Res<Vec<f64>> {
        if args.len() != n + 1 {
            return Err(USAGE.into());
        }
        args[1..].iter().map(|a| Ok(a.parse()?)).collect()
    };
    match args.first().map(String::as_str) {
        Some("report") => {
            if !report(args.get(1))? {
                std::process::exit(1);
            }
        }
        Some("series") => {
            let a = nums(5)?;
            let (mut sim, wind) = start(&yacht()?, a[0], a[1], a[2], a[3]);
            let comps = Component::ALL.iter().flat_map(|c| ["Fx", "Fy", "Mx"].map(|k| format!("{c:?}_{k}")));
            let head: Vec<String> = SNAPSHOT_FIELDS.iter().map(|f| f.to_string()).chain(comps).collect();
            println!("{}", head.join(","));
            for _ in 0..(a[4] * 10.0) as usize {
                for _ in 0..(0.1 / DEFAULT_DT).round() as usize {
                    sim.step(&FlatWater, &wind);
                }
                let row: Vec<String> = sim.snapshot(&FlatWater, &wind).iter().map(|v| format!("{v:?}")).collect();
                println!("{}", row.join(","));
            }
        }
        Some("balance") => {
            let a = nums(4)?;
            let (mut sim, wind) = start(&yacht()?, a[0], a[1], a[2], a[3]);
            let e = sim.settle(&FlatWater, &wind, 1200.0).ok_or("kein Gleichgewicht in 1200 s")?;
            println!(
                "Fahrt {:.3} kn, Krängung {:.2}°, Abdrift {:.2}° nach {:.0} s\n",
                e.speed / REF_KNOT,
                e.heel / DEG,
                e.leeway / DEG,
                e.time
            );
            println!("{}", balance(&sim, &wind));
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}
