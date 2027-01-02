//! Kommandozeile: Zeitreihen und Validierungsbericht. Aus dem Repo-Wurzelverzeichnis starten.
mod code0;
mod m4;
mod m6;
mod m7;
mod pitching;
mod polars;
mod sheet;

use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::hull::floating::Floating;
use sim_core::hull::form::{HullForm, Resolution};
use sim_core::math::{Quat, Vec3};
use sim_core::sim::*;
use sim_core::tables::OrcTables;
use sim_core::units::{DEG, REF_KNOT};
use sim_core::waves::{Jonswap, Waves};
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::fs;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "\
sailsim report [datei.md]                      Vergleich aller 24 Punkte mit Python-VPP
sailsim report-m2 [datei.md]                   Rumpfnetz: Schwimmlage, GZ, Empfindlichkeit, Polare
sailsim report-m3 [datei.md]                   Streifen, 6 DOF: Polare, Rollen, Drehkreis, Wende
sailsim trim-m4                                Trimm der Segelstreifen optimieren, schreibt validation/m4_trim.csv
sailsim trim-code0                             Trimm mit Code 0 (Obrigado), schreibt validation/code0_trim.csv
sailsim report-m4 [datei.md]                   Segelstreifen: Polare, Kräfte gegen ORC, Wende, Halse
sailsim report-m7 [datei.md]                   Seegang: Bewegungen, Zusatzwiderstand, Fahrt
sailsim wave-drag                              Zusatzwiderstand der Obrigado je Fahrt, Winkel und Wellenlänge
sailsim polars                                 Polaren für Routing, schreibt polars/ (vorher scripts/fetch_orc_flying.sh)
sailsim mesh BOOT                             Rumpfnetz für tools/seakeeping.py
sailsim residuary BOOT                        Restwiderstand je Froude-Zahl für tools/own_wave.py
sailsim tow                                    nur die Schleppversuche aus report-m7
sailsim motion                                 Rollen und Beschleunigung im Seegang, schreibt polars/obrigado_motion.json
                                               und boats/obrigado_sail_flutter.csv (Wind am Segel, für polars)
sailsim sheet                                  Auftrieb und Widerstand bei fester Schot, schreibt aero/sheet.csv
sailsim sail-pitch                             Vortrieb beim erzwungenen Stampfen: Streifen gegen Beiwerte
sailsim breakers                               Einfluss der Brecher auf die Fahrt
sailsim report-m6 [datei.md]                   Dehler 37 gegen Testpolare, Obrigado mit Fehlerband, schreibt polars/
sailsim series[-netz|-6dof|-segel] TWS TWA FLAT RED SEKUNDEN  Zeitreihe aus der Ruhe als CSV (10 Hz)
sailsim series-see TWS TWA FLAT RED SEKUNDEN HS TP               dasselbe im Seegang, YD-41, ohne Kopfzeile
sailsim balance[-netz|-6dof|-segel] TWS TWA FLAT RED               Gleichgewicht mit Kraftbilanz
TWS in Knoten (0,5144 m/s wie in der Referenz), TWA in Grad, positiv = Wind von Steuerbord.";

fn read(path: &str) -> Res<String> {
    fs::read_to_string(path).map_err(|e| format!("{path}: {e} (ORC-Tabellen: scripts/fetch_orc.sh)").into())
}

fn yacht() -> Res<Yacht> {
    Ok(Yacht::new(boat()?, tables()?))
}

fn boat() -> Res<Boat> {
    Ok(Boat::from_toml(&read("boats/yd41.toml")?)?)
}

fn tables() -> Res<OrcTables> {
    let t = |n: &str| read(&format!("data/orc/{n}"));
    Ok(OrcTables::parse(
        &t("main.dat")?,
        &t("jib.dat")?,
        &t("fcdmult.dat")?,
        &t("kheff.dat")?,
        &t("rrk.dat")?,
        &t("ORCi_Drag_Surfaces.csv")?,
    )?)
}

/// Endung "-netz": Rumpfnetz (M2), "-6dof": dazu Streifen (M3), "-segel": dazu Segelstreifen
/// (M4) im Grundtrimm, sonst GZ-Kurve (M1)
fn stage(cmd: &str) -> Res<Yacht> {
    if cmd.ends_with("-netz") {
        Ok(Yacht::with_mesh(boat()?, tables()?)?)
    } else if cmd.ends_with("-segel") {
        m4::full(false)
    } else if cmd.ends_with("-6dof") {
        strips(false, |_| {})
    } else {
        yacht()
    }
}

/// `fit_gz`: Stabilität auf die GZ-Vorgabe heben, nur für den Vergleich
fn strips(fit_gz: bool, change: impl Fn(&mut Boat)) -> Res<Yacht> {
    let mut b = boat()?;
    change(&mut b);
    let (k, r) = (read("foils/naca0020.csv")?, read("foils/naca0010.csv")?);
    Ok(Yacht::with_strips(b, tables()?, [&k, &r], fit_gz)?)
}

/// Restwiderstand aufrecht je Froude-Zahl, für `tools/own_wave.py`
fn residuary(name: &str) -> Res<()> {
    let y = Yacht::with_mesh(Boat::from_toml(&read(&format!("boats/{name}.toml"))?)?, tables()?)?;
    for i in 4..=12 {
        let froude = 0.05 * i as f64;
        let v = froude * (sim_core::units::G * y.boat.hull.lwl).sqrt();
        println!("{froude:.2} {:.1}", y.hydro.forces(v, 0.0, 0.0, 0.0, None).residuary);
    }
    Ok(())
}

/// Rumpf ohne Anhänge und Massendaten für tools/seakeeping.py
fn mesh(name: &str) -> Res<()> {
    let b = Boat::from_toml(&read(&format!("boats/{name}.toml"))?)?;
    let hull = HullForm::fit(&b.hull, Resolution { half_length: 20, below: 10, above: 2 })?.hull;
    let y = Yacht::with_mesh(b, tables()?)?;
    let f = y.floating.as_ref().ok_or("kein Netz")?;
    let (heave, pitch) = f.stiffness().ok_or("schwimmt nicht")?;
    let d = &y.boat.dynamics;
    println!("mass {} cog {} {} {} k {} {} {}", f.mass, f.cog.x, f.cog.y, f.cog.z, d.kxx, d.kyy, d.kzz);
    println!("stiffness {heave} {pitch}");
    hull.verts.iter().for_each(|v| println!("v {} {} {}", v.x, v.y, v.z));
    hull.tris.iter().for_each(|t| println!("t {} {} {}", t[0], t[1], t[2]));
    // Kiel und Ruder stehen im Gesamtnetz hinter dem Rumpf
    let n = HullForm::fit(&y.boat.hull, Resolution::default())?.hull.verts.len();
    for t in f.mesh.tris.iter().filter(|t| t[0] >= n) {
        let p = t.map(|i| f.mesh.verts[i]).map(|v| format!("{} {} {}", v.x, v.y, v.z));
        println!("a {}", p.join(" "));
    }
    Ok(())
}

fn start(y: &Yacht, tws: f64, twa: f64, flat: f64, red: f64) -> (Sim, LogWind) {
    let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
    sim.controls = Controls { flat, red, course: 0.0, ..Controls::default() };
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
    let axes: &[(usize, &str)] = if sim.yacht.strips.is_some() {
        &[(0, "längs N"), (1, "nach Lee N"), (3, "krängend N·m"), (5, "abfallend N·m")]
    } else {
        &[(0, "längs N"), (1, "nach Lee N"), (3, "krängend N·m")]
    };
    let mut s = String::from("| Komponente |");
    axes.iter().for_each(|a| s += &format!(" {} |", a.1));
    s += &format!("\n|---|{}\n", "---:|".repeat(axes.len()));
    // + 0.0 macht aus -0.0 eine 0.0
    let num = |v: f64| format!(" {:.0} |", v.round() + 0.0);
    let mut sum = vec![0.0; axes.len()];
    for c in Component::ALL {
        let l = o.track_loads[c as usize];
        if l.iter().all(|v| *v == 0.0) {
            continue;
        }
        let on = sim.enabled.get(c);
        s += &format!("| {}{} |", c.label(), if on { "" } else { " (abgeschaltet)" });
        for (t, a) in sum.iter_mut().zip(axes) {
            s += &num(l[a.0]);
            *t += if on { l[a.0] } else { 0.0 };
        }
        s.push('\n');
    }
    s += "| **Summe** |";
    sum.iter().for_each(|v| s += &num(*v));
    s.push('\n');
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
    let (mut worst, mut n_ok, mut n) = ([0.0f64; 3], 0, 0);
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
    }
    ok &= n == 24 && n_ok == n;
    let _ = write!(
        s,
        "\n**{n_ok} von {n} Punkten innerhalb der Grenzen.** Größte Abweichung: Fahrt {:.4} %, Krängung {:.4}°, Abdrift {:.4}°.\n\n\
         ## Kraftbilanz, Beispiele\n{balances}",
        worst[0], worst[1], worst[2]
    );
    match out {
        Some(p) => fs::write(p, s)?,
        None => println!("{s}"),
    }
    eprintln!("{n_ok}/{n} Punkte ok, Widerstand und Polare {}", if ok { "bestanden" } else { "NICHT bestanden" });
    Ok(ok)
}

fn report_m2(out: Option<&String>) -> Res<()> {
    let base = boat()?;
    let y = Yacht::with_mesh(base.clone(), tables()?)?;
    let f = y.floating.as_ref().ok_or("kein Netz")?;
    let form = HullForm::fit(&base.hull, Resolution::default())?;
    let rest = f.float_at(0.0).ok_or("schwimmt nicht")?;
    let gz = |f: &Floating, deg: f64| f.float_at(deg * DEG).map(|r| r.gz).ok_or("schwimmt nicht");

    let mut s = String::from(
        "# M2: Rumpfnetz der YD-41\n\n\
         Erzeugt mit `cargo run --release -p sim-cli -- report-m2 docs/m2_bericht.md`. Nicht von Hand ändern.\n\n",
    );
    let mut table = String::from("| Krängung ° | GZ Netz m | GZ Vorgabe m | Δ % | ok |\n|--:|--:|--:|--:|:-:|\n");
    let mut met = true;
    for (d, want) in base.hull.gz_heel_deg.iter().zip(&base.hull.gz_m).skip(1) {
        let g = gz(f, *d)?;
        let e = 100.0 * (g / want - 1.0);
        let ok = if *d > 30.0 {
            "–"
        } else if e.abs() <= 5.0 {
            "ja"
        } else {
            met = false;
            "**nein**"
        };
        let _ = writeln!(table, "| {d} | {g:.3} | {want:.3} | {e:+.1} | {ok} |");
    }
    let _ = write!(
        s,
        "**Kriterium M2 (GZ bis 30° auf 5 %): {}.** Erläuterung in [validierung.md](validierung.md).\n\n\
         ## Form und Schwimmlage\n\n\
         | Größe | Wert |\n|---|--:|\n\
         | Dreiecke mit Kiel und Ruder | {} |\n\
         | Exponent Spant / Wasserlinie / Tiefgang | {:.2} / {:.2} / {:.2} |\n\
         | Fehler Auftrieb gegen Gewicht | {:.0e} |\n\
         | Absenkung gegen Konstruktionswasserlinie | {:.1} mm |\n\
         | Trimm in Ruhe | {:.3}° |\n\
         | Schwerpunkt unter der Wasserlinie (aus GM) | {:.3} m |\n\
         | GM | {:.3} m |\n\n\
         ## Hebelarm\n\n{table}\n",
        if met { "erfüllt" } else { "NICHT erfüllt" },
        f.mesh.tris.len(),
        form.section_exp,
        form.waterline_exp,
        form.draft_exp,
        rest.weight_error.abs().max(1e-9),
        rest.sinkage * 1e3,
        rest.trim.abs() / DEG,
        f.cog.z,
        f.gm().ok_or("schwimmt nicht")?,
    );

    s.push_str(
        "## Empfindlichkeit gegen unbekannte Größen\n\n\
         Jeweils nur die genannten Werte geändert, GZ in m und Abweichung von der Vorgabe. Keine dieser Varianten \
         wird verwendet.\n\n| Variante | 10° | 20° | 30° | alle ≤ 5 % |\n|---|--:|--:|--:|:-:|\n",
    );
    type Change = fn(&mut Boat);
    let variants: [(&str, Change); 13] = [
        ("Grundannahme", |_| {}),
        ("GM 2,40 statt 2,303 m", |b| b.hull.gm = 2.4),
        ("benetzte Fläche 27,0 statt 28,2 m²", |b| b.hull.wetted_area = 27.0),
        ("benetzte Fläche 30,0 m²", |b| b.hull.wetted_area = 30.0),
        ("Hauptspantfläche 1,10 statt 1,051 m²", |b| b.hull.section_area_max = 1.1),
        ("BOA 3,7 statt 4,2 m", |b| b.hull.boa = 3.7),
        ("Spiegel 3,2 m breit", |b| b.hull.transom_beam = 3.2),
        ("LCB 0,4 m achterlicher", |b| b.hull.lcb = -0.4),
        ("Überwasserspant bauchig, Exponent 2", |b| b.hull.topside_exp = 2.0),
        ("Überwasserspant bauchig, Exponent 3", |b| b.hull.topside_exp = 3.0),
        ("Exponent 2 und GM 2,40", |b| {
            b.hull.topside_exp = 2.0;
            b.hull.gm = 2.4;
        }),
        ("Exponent 2 und benetzte Fläche 27,0", |b| {
            b.hull.topside_exp = 2.0;
            b.hull.wetted_area = 27.0;
        }),
        ("Exponent 3 und benetzte Fläche 30,0", |b| {
            b.hull.topside_exp = 3.0;
            b.hull.wetted_area = 30.0;
        }),
    ];
    for (name, change) in variants {
        let mut b = base.clone();
        change(&mut b);
        let mesh = HullForm::fit(&b.hull, Resolution::default())?.with_appendages(&b);
        let mut v = Floating { mesh, mass: b.hull.mass, cog: Vec3::ZERO };
        v.place_cog(b.hull.gm)?;
        let mut all = true;
        let _ = write!(s, "| {name} |");
        for (d, want) in [(10.0, 0.4), (20.0, 0.73), (30.0, 0.96)] {
            let g = gz(&v, d)?;
            let e = 100.0 * (g / want - 1.0);
            all &= e.abs() <= 5.0;
            let _ = write!(s, " {g:.3} ({e:+.0} %) |");
        }
        let _ = writeln!(s, " {} |", if all { "ja" } else { "nein" });
    }

    s.push_str(
        "\n## Polare mit Rumpfnetz\n\n\
         Zur Einordnung, kein Kriterium. `flat` und `RED` aus der Referenz, also nicht für die geringere Stabilität \
         neu getrimmt. Tauchen und Stampfen frei, Gieren gesperrt. Zeitschritt 10 ms.\n\n\
         | TWS | TWA | Fahrt kn | Δ zur Referenz % | Krängung ° | Δ ° | Trimm ° | Absenkung mm |\n\
         |--:|--:|--:|--:|--:|--:|--:|--:|\n",
    );
    let points = csv("validation/reference/yd41_polar.csv")?;
    // Punkte sind unabhängig: vier Threads, Reihenfolge bleibt erhalten
    let rows: Vec<String> = std::thread::scope(|t| {
        let y = &y;
        let jobs: Vec<_> = (0..4)
            .map(|k| {
                let mine: Vec<_> = points.iter().skip(k).step_by(4).collect();
                t.spawn(move || mine.into_iter().map(|r| mesh_row(y, r)).collect::<Vec<_>>())
            })
            .collect();
        let done: Vec<Vec<String>> = jobs.into_iter().map(|j| j.join().expect("Thread")).collect();
        (0..points.len()).map(|i| done[i % 4][i / 4].clone()).collect()
    });
    s.extend(rows);
    match out {
        Some(p) => fs::write(p, s)?,
        None => println!("{s}"),
    }
    eprintln!("GZ-Kriterium M2: {}", if met { "erfüllt" } else { "NICHT erfüllt" });
    Ok(())
}

fn mesh_row(y: &Yacht, r: &[f64]) -> String {
    let (mut sim, wind) = start(y, r[0], r[1], r[5], r[6]);
    sim.dt = 0.01;
    match sim.settle(&FlatWater, &wind, 600.0) {
        Some(e) => format!(
            "| {} | {} | {:.2} | {:+.1} | {:.1} | {:+.1} | {:.2} | {:.0} |\n",
            r[0],
            r[1],
            e.speed / REF_KNOT,
            100.0 * (e.speed / REF_KNOT / r[2] - 1.0),
            e.heel / DEG,
            e.heel / DEG - r[3],
            sim.state.q.to_euler().1 / DEG,
            sim.state.pos.z * 1e3
        ),
        None => format!("| {} | {} | kein Gleichgewicht in 600 s | | | | | |\n", r[0], r[1]),
    }
}

/// Rechnet unabhängige Fälle auf vier Threads, Reihenfolge bleibt erhalten
fn parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let f = &f;
    let mut done: Vec<(usize, R)> = std::thread::scope(|t| {
        let jobs: Vec<_> = (0..4)
            .map(|k| {
                t.spawn(move || items.iter().enumerate().skip(k).step_by(4).map(|(i, x)| (i, f(x))).collect::<Vec<_>>())
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("Thread")).collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

struct Point {
    dv: f64,
    dh: f64,
    rudder: f64,
    leeway: f64,
}

impl Point {
    /// Plan 6.3, M3
    fn ok(&self) -> bool {
        self.dv.abs() <= 3.0 && self.dh.abs() <= 2.0
    }
}

/// Gleichgewicht gegen eine Zeile der Referenz, gestartet mit deren Fahrt
fn compare(y: &Yacht, r: &[f64], lock_yaw: bool) -> Option<Point> {
    let (mut sim, wind) = start(y, r[0], r[1], r[5], r[6]);
    sim.dt = 0.01;
    sim.state.nu[0] = r[2] * REF_KNOT;
    sim.locks.yaw = lock_yaw;
    let e = sim.settle(&FlatWater, &wind, 500.0)?;
    Some(Point {
        dv: 100.0 * (e.speed / REF_KNOT / r[2] - 1.0),
        dh: e.heel / DEG - r[3],
        rudder: sim.state.rudder / DEG,
        leeway: e.leeway / DEG,
    })
}

fn report_m3(out: Option<&String>) -> Res<()> {
    let points = csv("validation/reference/yd41_polar.csv")?;
    let y = strips(true, |_| {})?;
    let both = parallel(&points, |r| (compare(&y, r, true), compare(&y, r, false)));
    let good = |p: &Option<Point>| p.as_ref().is_some_and(Point::ok);
    let (n_lock, n_free) = (both.iter().filter(|b| good(&b.0)).count(), both.iter().filter(|b| good(&b.1)).count());

    let mut s = format!(
        "# M3: Sechs Freiheitsgrade, Kiel und Ruder als Streifen, YD-41\n\n\
         Erzeugt mit `cargo run --release -p sim-cli -- report-m3 docs/m3_bericht.md`. Nicht von Hand ändern.\n\n\
         **Kriterium M3 (Fahrt 3 %, Krängung 2°): {}.** {n_free} von 24 Punkten mit freiem Gieren, {n_lock} von 24 \
         ohne Giergleichgewicht wie in der Referenz. Erläuterung in [validierung.md](validierung.md).\n\n\
         ## Polare\n\n\
         `flat` und `RED` aus der Referenz, Stabilität auf deren GZ-Kurve gehoben, Start mit deren Fahrt. Ruder positiv = \
         dreht nach Luv, das Boot ist also leegierig. Gieren gesperrt heißt Ruder mittschiffs.\n\n\
         | TWS | TWA | gesperrt: Fahrt Δ % | Krängung Δ ° | ok | frei: Fahrt Δ % | Krängung Δ ° | Ruder ° | Abdrift ° | Ref. ° | ok |\n\
         |--:|--:|--:|--:|:-:|--:|--:|--:|--:|--:|:-:|\n",
        if n_free == 24 { "erfüllt" } else { "NICHT an allen Punkten erfüllt" }
    );
    let mark = |p: &Point| if p.ok() { "ja" } else { "**nein**" };
    for (r, (lock, free)) in points.iter().zip(&both) {
        let l = lock
            .as_ref()
            .map_or("– | – | **nein**".into(), |p| format!("{:+.2} | {:+.2} | {}", p.dv, p.dh, mark(p)));
        let f = free.as_ref().map_or(format!("kein Gleichgewicht | – | – | – | {:.2} | **nein**", r[4]), |p| {
            format!("{:+.2} | {:+.2} | {:.1} | {:.2} | {:.2} | {}", p.dv, p.dh, p.rudder, p.leeway, r[4], mark(p))
        });
        let _ = writeln!(s, "| {} | {} | {l} | {f} |", r[0], r[1]);
    }

    s.push_str(
        "\n## Empfindlichkeit gegen den Segeldruckpunkt\n\n\
         `sail_x` ist unbekannt, Grundannahme 1,41 m vor O. Fahrt Δ % / Krängung Δ ° / Ruder °; fett = verfehlt.\n\n\
         | sail_x m | 6/40 | 6/52 | 10/40 | 14/40 | 20/75 | 20/90 |\n|--:|:-:|:-:|:-:|:-:|:-:|:-:|\n",
    );
    let probe: Vec<&Vec<f64>> = [(6., 40.), (6., 52.), (10., 40.), (14., 40.), (20., 75.), (20., 90.)]
        .iter()
        .filter_map(|p| points.iter().find(|r| (r[0], r[1]) == *p))
        .collect();
    let xs = [1.41, 1.0, 0.6, 0.2];
    let cases: Vec<(f64, &Vec<f64>)> = xs.iter().flat_map(|x| probe.iter().map(move |r| (*x, *r))).collect();
    let res = parallel(&cases, |(x, r)| {
        let mut y = y.clone();
        y.boat.dynamics.sail_x = *x;
        match compare(&y, r, false) {
            Some(p) if p.ok() => format!("{:+.1} / {:+.1} / {:.1}", p.dv, p.dh, p.rudder),
            Some(p) => format!("**{:+.1} / {:+.1} / {:.1}**", p.dv, p.dh, p.rudder),
            None => "**kein Gleichgewicht**".into(),
        }
    });
    for (x, row) in xs.iter().zip(res.chunks(probe.len())) {
        let _ = writeln!(s, "| {x} | {} |", row.join(" | "));
    }

    // Manöver mit der Stabilität des Netzes, ohne GZ-Anpassung
    let own = strips(false, |_| {})?;
    let calm = LogWind::from_twa(0.0, 0.0);
    s.push_str(
        "\n## Rollabklingen\n\nOhne Wind aus 10° losgelassen, Stabilität des Rumpfnetzes. Umkehrpunkte in Grad.\n\n\
         | Anfangsfahrt m/s | halbe Perioden s | Umkehrpunkte |\n|--:|---|---|\n",
    );
    for v in [0.0, 1.0, 2.0, 3.0] {
        let mut st = SimState::at_rest();
        st.q = Quat::from_euler(10.0 * DEG, 0.0, 0.0);
        st.nu[0] = v;
        let mut sim = Sim::new(own.clone(), st, 0.01);
        let (mut a, mut b, mut turns) = (10.0, 10.0, vec![(0.0, 10.0)]);
        while turns.len() < 6 && sim.time < 30.0 {
            sim.step(&FlatWater, &calm);
            let c = sim.state.q.to_euler().0 / DEG;
            if (b - a) * (c - b) < 0.0 {
                turns.push((sim.time - sim.dt, b));
            }
            (a, b) = (b, c);
        }
        let t: Vec<_> = turns.windows(2).map(|w| format!("{:.2}", w[1].0 - w[0].0)).collect();
        let p: Vec<_> = turns.iter().map(|t| format!("{:.2}", t.1)).collect();
        let _ = writeln!(s, "| {v} | {} | {} |", t.join(", "), p.join(" → "));
    }

    s.push_str(
        "\n## Drehkreis\n\nOhne Wind und Antrieb, Anfangsfahrt 3 m/s, Werte nach 15 s.\n\n\
         | Ruder ° | Fahrt m/s | Drehrate °/s | Durchmesser / LüA | Abdrift ° |\n|--:|--:|--:|--:|--:|\n",
    );
    for deg in [10.0, 20.0, 30.0] {
        let mut st = SimState::at_rest();
        st.nu[0] = 3.0;
        let mut sim = Sim::new(own.clone(), st, 0.01);
        sim.controls.helm = Helm::Rudder(deg * DEG);
        for _ in 0..1500 {
            sim.step(&FlatWater, &calm);
        }
        let (o, r) = (sim.output(&FlatWater, &calm), sim.state.nu[5]);
        let d = 2.0 * o.speed / r / own.boat.hull.loa;
        let _ = writeln!(s, "| {deg} | {:.2} | {:.1} | {d:.1} | {:.1} |", o.speed, r / DEG, o.leeway.abs() / DEG);
    }

    s.push_str(
        "\n## Wende\n\nTWS 10 kn, TWA 45°, `flat` 0,94; bei t = 0 springt der Sollkurs um 90°.\n\n\
         | t s | Fahrt kn | Kurs ° | Ruder ° | Rollwinkel ° | Drehrate °/s |\n|--:|--:|--:|--:|--:|--:|\n",
    );
    let (mut sim, wind) = start(&y, 10.0, 45.0, 0.94, 2.0);
    sim.dt = 0.01;
    sim.state.nu[0] = 3.0;
    let run = |sim: &mut Sim, t: f64| (0..(t / 0.01).round() as usize).for_each(|_| sim.step(&FlatWater, &wind));
    run(&mut sim, 120.0);
    sim.controls.course = 90.0 * DEG;
    let mut at = 0.0;
    for t in [0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 15.0, 20.0, 30.0, 60.0, 120.0] {
        run(&mut sim, t - at);
        at = t;
        let (roll, _, yaw) = sim.state.q.to_euler();
        let v = sim.output(&FlatWater, &wind).speed / REF_KNOT;
        let (rud, r) = (sim.state.rudder / DEG, sim.state.nu[5] / DEG);
        let _ = writeln!(s, "| {t} | {v:.2} | {:.0} | {rud:.0} | {:.1} | {r:.1} |", yaw / DEG, roll / DEG);
    }

    let (mut sim, wind) = start(&y, 6.0, 40.0, points[0][5], points[0][6]);
    sim.dt = 0.01;
    sim.state.nu[0] = 2.5;
    sim.settle(&FlatWater, &wind, 500.0).ok_or("kein Gleichgewicht")?;
    let _ = write!(
        s,
        "\n## Kraftbilanz am größten Fahrtverlust, TWS 6 kn, TWA 40°\n\n\
         Momente im Körpersystem um O. Das Ruder drückt nach Lee und muss vom Kiel mitgetragen werden.\n\n{}",
        balance(&sim, &wind)
    );
    match out {
        Some(p) => fs::write(p, s)?,
        None => println!("{s}"),
    }
    eprintln!("Kriterium M3: {n_free}/24 mit freiem Gieren, {n_lock}/24 mit gesperrtem");
    Ok(())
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
        Some("report-m2") => report_m2(args.get(1))?,
        Some("report-m3") => report_m3(args.get(1))?,
        Some("mesh") => mesh(args.get(1).ok_or("Name des Boots fehlt")?)?,
        Some("residuary") => residuary(args.get(1).ok_or("Name des Boots fehlt")?)?,
        Some("report-m7") => m7::report(args.get(1))?,
        Some("tow") => println!("{}", m7::towing(&m7::yacht("obrigado")?)?),
        Some("motion") => m7::motion()?,
        Some("report-m6") => m6::report(args.get(1))?,
        Some("trim-m4") => m4::trims()?,
        Some("breakers") => println!("{}", m7::breakers(&m7::yacht("obrigado")?)),
        Some("sheet") => sheet::write()?,
        Some("sail-pitch") => pitching::report()?,
        Some("wave-drag") => polars::wave_drag()?,
        Some("polars") => polars::write()?,
        Some("trim-code0") => code0::trims()?,
        Some("report-m4") => m4::report(args.get(1))?,
        Some(cmd @ ("series" | "series-netz" | "series-6dof" | "series-segel")) => {
            let a = nums(5)?;
            let (mut sim, wind) = start(&stage(cmd)?, a[0], a[1], a[2], a[3]);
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
        // Seegang wie die Oberfläche ihn erzeugt, für den Vergleich mit WASM
        Some("series-see") => {
            let a = nums(7)?;
            let y = Yacht::with_seakeeping(stage("-segel")?, &read("boats/yd41_seakeeping.csv")?)?;
            let (mut sim, wind) = start(&y, a[0], a[1], a[2], a[3]);
            let sea =
                Waves::sea(&Jonswap { hs: a[5], tp: a[6], gamma: 3.3 }, a[1] * DEG + PI, 2.0, f64::INFINITY, 32, 1);
            for _ in 0..(a[4] * 10.0) as usize {
                for _ in 0..(0.1 / DEFAULT_DT).round() as usize {
                    sim.step(&sea, &wind);
                }
                let row: Vec<String> = sim.snapshot(&sea, &wind).iter().map(|v| format!("{v:?}")).collect();
                println!("{}", row.join(","));
            }
        }
        Some(cmd @ ("balance" | "balance-netz" | "balance-6dof" | "balance-segel")) => {
            let a = nums(4)?;
            let (mut sim, wind) = start(&stage(cmd)?, a[0], a[1], a[2], a[3]);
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
