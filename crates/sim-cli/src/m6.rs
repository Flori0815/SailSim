//! M6: Dehler 37 gegen die Testpolare, dann die Obrigado mit Fehlerband.
use crate::*;
use sim_core::boat::PropellerKind;
use sim_core::hull::floating::Floating;
use sim_core::hull::form::{HullForm, Resolution};
use sim_core::math::Vec3;
use sim_core::trim::{maximize_speed, steady, Steady};
use sim_core::units::{G, RHO_WATER};

/// Eintauchung 190 kg/cm (Yachting World 1/1995) als Wasserlinienfläche, m²
const WATERPLANE: f64 = 19000.0 / RHO_WATER;
const TWS: [f64; 9] = [4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0, 25.0];
const TWA: [f64; 13] = [35.0, 40.0, 45.0, 52.0, 60.0, 75.0, 90.0, 110.0, 120.0, 135.0, 150.0, 165.0, 180.0];
const SAMPLES: usize = 64;

pub fn load(name: &str) -> Res<Boat> {
    Ok(Boat::from_toml(&read(&format!("boats/{name}.toml"))?)?)
}

/// Benetzte Fläche aus der Wasserlinienfläche und GZ-Kurve aus dem Rumpfnetz
pub fn derive(mut b: Boat) -> Option<Boat> {
    let float = |b: &Boat| -> Option<Floating> {
        let mesh = HullForm::fit(&b.hull, Resolution::default()).ok()?.with_appendages(b);
        let mut f = Floating { mesh, mass: b.hull.mass, cog: Vec3::ZERO };
        f.place_cog(b.hull.gm).ok()?;
        Some(f)
    };
    // Die Wasserlinienfläche wächst mit der benetzten Fläche. Ist die zu klein für das
    // Volumen, gibt es keine Form: dann zählt sie ebenfalls als zu klein.
    let (mut lo, mut hi) = (16.0, 24.0);
    // auf 0,002 m² genau
    for _ in 0..12 {
        b.hull.wetted_area = 0.5 * (lo + hi);
        let area = float(&b).and_then(|f| f.stiffness()).map_or(0.0, |k| k.0 / (RHO_WATER * G));
        if area < WATERPLANE {
            lo = b.hull.wetted_area;
        } else {
            hi = b.hull.wetted_area;
        }
    }
    b.hull.wetted_area = hi;
    let f = float(&b)?;
    b.hull.gz_m = b.hull.gz_heel_deg.iter().map(|d| Some(f.float_at(d * DEG)?.gz)).collect::<Option<_>>()?;
    Some(b)
}

/// Aufrichtendes Moment je Grad (kg·m, wie im ORC-Zertifikat) und GM
fn moment(gm: f64, mass: f64) -> f64 {
    gm * mass * DEG.sin()
}

/// Unsichere Größen: Moment je Grad, Breite in der Wasserlinie, Spannweitenfaktor der Flügel, Masse
#[derive(Clone, Copy)]
struct Unknown {
    name: &'static str,
    range: [f64; 2],
    why: &'static str,
}

const UNKNOWN: [Unknown; 5] = [
    Unknown {
        name: "Aufrichtendes Moment, kg·m je Grad",
        range: [135.0, 155.0],
        why: "drei Vermessungen 149 bis 152, Flügelkiel unvermessen",
    },
    Unknown { name: "BWL, m", range: [2.9, 3.2], why: "aus der Zeichnung ±5 %" },
    Unknown {
        name: "Flügelkiel, Spannweitenfaktor", range: [1.0, 1.31], why: "wirkungslos bis theoretisches Optimum"
    },
    Unknown { name: "Masse, kg", range: [5800.0, 6900.0], why: "fast leer bis Urlaubsbeladung" },
    Unknown { name: "Propellernabe, m", range: [0.055, 0.12], why: "Faltpropeller bis Obergrenze der ORC" },
];

fn nominal(b: &Boat) -> [f64; 5] {
    [
        (moment(b.hull.gm, b.hull.mass) * 10.0).round() / 10.0,
        b.hull.bwl,
        b.keel.wings.map_or(1.0, |w| w.span_factor),
        b.hull.mass,
        b.propeller.map_or(0.0, |p| p.hub_diameter),
    ]
}

fn vary(base: &Boat, x: [f64; 5]) -> Option<Boat> {
    let mut b = base.clone();
    let (h, extra) = (&mut b.hull, x[3] - base.hull.mass);
    let sink = extra / (RHO_WATER * WATERPLANE);
    h.gm = x[0] / moment(1.0, x[3]);
    h.bwl = x[1];
    h.mass = x[3];
    h.volume += extra / RHO_WATER;
    h.tc += sink;
    h.draft_max += sink;
    h.section_area_max += sink * h.bwl;
    h.freeboard_fwd -= sink;
    h.freeboard_aft -= sink;
    b.jib.hbi -= sink;
    if let Some(w) = &mut b.keel.wings {
        w.span_factor = x[2];
    }
    if let Some(p) = &mut b.propeller {
        p.hub_diameter = x[4];
    }
    derive(b)
}

#[derive(Clone, Copy)]
struct Best {
    state: Steady,
    speed: f64,
    heel: f64,
    flat: f64,
    red: f64,
}

/// Schnellster Zustand über `flat` und `RED`, Winkel in Grad, Fahrt in Knoten
fn best(y: &Yacht, tws: f64, twa: f64) -> Option<Best> {
    let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
    let wind = LogWind::from_twa(tws * REF_KNOT, twa * DEG);
    // Hart am Wind bei wenig Wind liegt die Lösung weit unter 2,5 m/s
    [(2.5, 10.0), (1.2, 2.0)]
        .iter()
        .flat_map(|&(speed, heel)| {
            let start = Steady { speed, heel: heel * DEG, leeway: 2.0 * DEG };
            [[0.95, 1.9], [0.8, 1.6], [0.7, 0.9], [0.9, 0.8]].map(|x0| {
                maximize_speed(&mut sim, &wind, &start, &[(0.53, 1.0), (0.5, 2.0)], &x0, |s, x| {
                    (s.controls.flat, s.controls.red) = (x[0], x[1])
                })
            })
        })
        .flatten()
        .max_by(|a, b| a.1.speed.total_cmp(&b.1.speed))
        .map(|(x, s)| Best { state: s, speed: s.speed / REF_KNOT, heel: s.heel / DEG, flat: x[0], red: x[1] })
}

/// Wie `best`, aber vom Optimum eines ähnlichen Boots aus. Zehnmal schneller;
/// ein Test vergleicht beide.
fn best_near(y: &Yacht, tws: f64, twa: f64, known: Option<&Best>) -> Option<Best> {
    let Some(k) = known else { return best(y, tws, twa) };
    let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
    let wind = LogWind::from_twa(tws * REF_KNOT, twa * DEG);
    let set = |s: &mut Sim, x: &[f64; 2]| (s.controls.flat, s.controls.red) = (x[0], x[1]);
    maximize_speed(&mut sim, &wind, &k.state, &[(0.53, 1.0), (0.5, 2.0)], &[k.flat, k.red], set)
        .map(|(x, s)| Best { state: s, speed: s.speed / REF_KNOT, heel: s.heel / DEG, flat: x[0], red: x[1] })
        .or_else(|| best(y, tws, twa))
}

type Polar = Vec<Option<Best>>;

fn polar(b: Boat, t: &OrcTables, near: Option<&Polar>) -> Polar {
    let y = Yacht::new(b, t.clone());
    (0..TWA.len() * TWS.len())
        .map(|i| {
            let (w, a) = (TWS[i % TWS.len()], TWA[i / TWS.len()]);
            best_near(&y, w, a, near.and_then(|n| n[i].as_ref()))
        })
        .collect()
}

/// Halton-Folge: gleichmäßig verteilt und ohne Zufall wiederholbar
fn halton(mut i: usize, base: usize) -> f64 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= base as f64;
        r += f * (i % base) as f64;
        i /= base;
    }
    r
}

/// Fahrten in Knoten, Zeilen TWA, Spalten TWS: Format von qtVlm und OpenCPN
fn routing(v: impl Fn(usize) -> f64) -> String {
    let mut s = String::from("TWA\\TWS");
    TWS.iter().for_each(|w| s += &format!(";{w}"));
    s += "\n0";
    TWS.iter().for_each(|_| s += ";0");
    s.push('\n');
    for (i, a) in TWA.iter().enumerate() {
        s += &format!("{a}");
        (0..TWS.len()).for_each(|j| s += &format!(";{:.2}", v(i * TWS.len() + j)));
        s.push('\n');
    }
    s
}

pub fn report(out: Option<&String>) -> Res<()> {
    let t = tables()?;
    let mut s = String::from(
        "# M6: Dehler 37 und Obrigado\n\n\
         Erzeugt mit `sailsim report-m6 docs/m6_bericht.md`. Nicht von Hand ändern. Quellen und Annahmen: `boats/*.toml`, \
         Erläuterung in [validierung.md](validierung.md).\n\n\
         Gerechnet wird stationär mit ORC-Segelbeiwerten, der Hydrodynamik aus M1 und der GZ-Kurve des Rumpfnetzes. \
         `flat` und `RED` sind je Punkt auf höchste Fahrt optimiert.\n\n",
    );

    // --- Testboot
    let test = derive(load("dehler37_18")?).ok_or("Testboot schwimmt nicht")?;
    let y = Yacht::new(test, t.clone());
    let mut points = csv("validation/reference/dehler37_test.csv")?;
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let rows = parallel(&points, |r| [6.0, 6.5, 7.0].map(|w| best(&y, w, r[0]).map_or(f64::NAN, |b| b.speed)));
    let mut body = String::new();
    let (mut ok, mut mid, mut sum) = (0, 0, 0.0);
    // Relative Abweichung von beiden Referenzen über TWA, für das Fehlerband
    let mut errors: Vec<(f64, f64)> = vec![];
    for (r, v) in points.iter().zip(&rows) {
        // Abstand der Messung zum Band 6 bis 7 kn, bezogen auf die Messung
        let gap = 100.0 * if r[1] < v[0] { v[0] / r[1] - 1.0 } else { (v[2] / r[1] - 1.0).min(0.0) };
        let d = 100.0 * (v[1] / r[1] - 1.0);
        ok += (gap.abs() <= 10.0) as usize;
        mid += (d.abs() <= 10.0) as usize;
        sum += d / points.len() as f64;
        errors.push((r[0], d / 100.0));
        let _ = writeln!(
            body,
            "| {} | {:.2} | {:.2} | {:.2} | {:.2} | {d:+.1} | {gap:+.1} | {} |",
            r[0],
            r[1],
            v[0],
            v[1],
            v[2],
            if gap.abs() <= 10.0 { "ja" } else { "**nein**" }
        );
    }
    let n = points.len();
    let _ = write!(
        s,
        "## Testboot mit 1,80-m-Kiel gegen die gemessene Polare\n\n\
         Yachting World 1/1995, 6 bis 7 kn Wind. **{ok} von {n} Punkten liegen höchstens 10 % neben dem gerechneten Band \
         ({mid} von {n} gegen die Bandmitte 6,5 kn; mittlere Abweichung dort {sum:+.1} %).**\n\n\
         | TWA | gemessen kn | 6 kn | 6,5 kn | 7 kn | Δ zu 6,5 kn % | Abstand zum Band % | ok |\n\
         |--:|--:|--:|--:|--:|--:|--:|:-:|\n{body}"
    );

    // --- ORC-Zertifikat: gleicher Rumpf, Daten des Zertifikats
    let mut b = load("dehler37_18")?;
    let extra = 6319.0 - b.hull.mass;
    b.hull.mass = 6319.0;
    b.hull.volume += extra / RHO_WATER;
    b.hull.tc += extra / (RHO_WATER * WATERPLANE);
    b.hull.section_area_max += extra / (RHO_WATER * WATERPLANE) * b.hull.bwl;
    b.hull.draft_max = 1.865;
    b.keel.span = 1.865 - b.hull.tc;
    b.hull.gm = 152.2 / moment(1.0, b.hull.mass);
    b.main.roach = 40.32 / (0.5 * b.main.p * b.main.e) - 1.0;
    // Bei `lpg` < J bleibt die Fläche der Formel I·J/2: also J auf die Fläche setzen
    (b.jib.lpg, b.jib.j) = (24.28 / (0.5 * b.jib.i), 24.28 / (0.5 * b.jib.i));
    if let Some(c) = &mut b.crew {
        // Hebel: auf der Kante, halbe Breite 1,75 m minus Sitzposition (Annahme)
        (c.mass, c.arm) = (500.0, 1.4);
    }
    let y = Yacht::new(derive(b).ok_or("36 CWS schwimmt nicht")?, t.clone());
    let orc = csv("validation/reference/dehler36_orc.csv")?;
    let found = parallel(&orc, |r| best(&y, r[0], r[1]).map_or(f64::NAN, |b| b.speed));
    let delta: Vec<f64> = orc.iter().zip(&found).map(|(r, v)| 100.0 * (v / r[2] - 1.0)).collect();
    errors.extend(orc.iter().zip(&delta).map(|(r, d)| (r[1], d / 100.0)));
    let within = |lim: f64| delta.iter().filter(|d| d.abs() <= lim).count();
    let mean = delta.iter().sum::<f64>() / delta.len() as f64;
    let _ = write!(
        s,
        "\n## Derselbe Rumpf gegen ein ORC-Zertifikat\n\nDehler 36 CWS, Zertifikat 03420001HLM. Laut Yachting World hat die 37 \
         denselben Rumpf. Masse, Tiefgang, Moment, Segelflächen und Crewgewicht stehen im Zertifikat, alles andere stammt aus \
         `dehler37_18.toml`. Nichts ist angepasst. **{} von {} Punkten innerhalb 5 %, {} innerhalb 10 %, im Mittel {mean:+.1} %.** \
         Je Feld: gerechnet / ORC (Δ %).\n\n| TWS | Kreuzkurs | 52° | 60° | 75° | 90° |\n|--:|--:|--:|--:|--:|--:|\n",
        within(5.0),
        delta.len(),
        within(10.0)
    );
    for (i, five) in orc.chunks(5).enumerate() {
        let _ = write!(s, "| {} |", five[0][0]);
        for (k, r) in five.iter().enumerate() {
            let _ = write!(s, " {:.2} / {:.2} ({:+.1}) |", found[5 * i + k], r[2], delta[5 * i + k]);
        }
        s.push('\n');
    }
    // Kraftbilanz dort, wo die Abweichung groß ist
    let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
    let (tws, twa) = (orc[10][0], orc[10][1]);
    let wind = LogWind::from_twa(tws * REF_KNOT, twa * DEG);
    let b = best(&y, tws, twa).ok_or("kein Gleichgewicht")?;
    (sim.controls.flat, sim.controls.red) = (b.flat, b.red);
    steady(&mut sim, &wind, &b.state).ok_or("kein Gleichgewicht")?;
    let _ = write!(
        s,
        "\nHoch am Wind ist das Modell zu schnell. Kraftbilanz bei {tws} kn, {twa}° ({:.2} kn Fahrt, {:.0}° Krängung, `flat` {:.2}, \
         `RED` {:.2}):\n\n{}\n",
        b.speed,
        b.heel,
        b.flat,
        b.red,
        balance(&sim, &wind)
    );
    // Wie viel Zusatzwiderstand erklärt die Differenz? Fahrt festhalten, Segelkraft und Krängung nachführen
    let missing = |r: &[f64], v: f64| -> Option<[f64; 2]> {
        let wind = LogWind::from_twa(r[0] * REF_KNOT, r[1] * DEG);
        let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
        let b = best(&y, r[0], r[1])?;
        (sim.controls.flat, sim.controls.red) = (b.flat, b.red);
        steady(&mut sim, &wind, &b.state)?;
        let before: f64 = Component::ALL
            .iter()
            .filter(|c| sim.enabled.get(**c))
            .map(|c| sim.output(&FlatWater, &wind).track_loads[*c as usize][0])
            .sum();
        (0..3).for_each(|i| sim.state.nu[i] *= v / b.speed);
        let o = sim.output(&FlatWater, &wind);
        let propulsion = -o.track_loads[Component::Propulsion as usize][0];
        Some([
            Component::ALL.iter().filter(|c| sim.enabled.get(**c)).map(|c| o.track_loads[*c as usize][0]).sum::<f64>()
                - before,
            propulsion,
        ])
    };
    s.push_str("Überschüssiger Vortrieb, wenn das Boot auf die ORC-Fahrt gebremst wird (Kreuzkurs). \
         Propeller und Welle sind schon enthalten, die letzte Spalte zeigt ihren Widerstand:\n\n| TWS | ORC kn | Überschuss N | Propeller und Welle N |\n|--:|--:|--:|--:|\n");
    for five in orc.chunks(5) {
        let [x, p] = missing(&five[0], five[0][2]).ok_or("kein Gleichgewicht")?;
        let _ = writeln!(s, "| {} | {:.2} | {x:.0} | {p:.0} |", five[0][0], five[0][2]);
    }
    if std::env::var("NUR_TEST").is_ok() {
        println!("{s}");
        return Ok(());
    }

    // --- Obrigado: Nennwert, Empfindlichkeit, Fehlerband
    let base = load("obrigado")?;
    let x0 = nominal(&base);
    let mut cases = vec![x0];
    for (k, u) in UNKNOWN.iter().enumerate() {
        for v in u.range {
            let mut x = x0;
            x[k] = v;
            cases.push(x);
        }
    }
    let first = cases.len();
    cases.extend((1..=SAMPLES).map(|i| {
        core::array::from_fn(|k| {
            let [a, b] = UNKNOWN[k].range;
            a + (b - a) * halton(i, [2, 3, 5, 7, 11][k])
        })
    }));
    let first_polar = polar(vary(&base, x0).ok_or("Obrigado schwimmt nicht")?, &t, None);
    let rest = parallel(&cases[1..], |x| vary(&base, *x).map(|b| polar(b, &t, Some(&first_polar))));
    let mut all = vec![first_polar];
    for (x, p) in cases[1..].iter().zip(rest) {
        all.push(p.ok_or_else(|| format!("keine Rumpfform für {x:?}"))?);
    }
    let get = |c: usize, i: usize| all[c][i].map_or(0.0, |b| b.speed);
    let at = |tws: f64, twa: f64| {
        TWA.iter().position(|a| *a == twa).unwrap() * TWS.len() + TWS.iter().position(|w| *w == tws).unwrap()
    };
    // Band der Eingangsgrößen, erweitert um die Modellabweichung bei ähnlichem TWA (±10°)
    let band = |i: usize| -> [f64; 2] {
        let mut v: Vec<f64> = (first..all.len()).map(|c| get(c, i)).collect();
        v.sort_by(f64::total_cmp);
        let q = |q: f64| v[(q * (v.len() - 1) as f64).round() as usize];
        let near = errors.iter().filter(|e| (e.0 - TWA[i / TWS.len()]).abs() <= 10.0).map(|e| e.1);
        let (lo, hi) = near.fold((0.0f64, 0.0f64), |(a, b), e| (a.min(e), b.max(e)));
        [q(0.05) / (1.0 + hi), q(0.95) / (1.0 + lo)]
    };
    let inputs = (0..TWA.len() * TWS.len())
        .filter(|i| get(0, *i) > 0.0)
        .map(|i| {
            let mut v: Vec<f64> = (first..all.len()).map(|c| get(c, i)).collect();
            v.sort_by(f64::total_cmp);
            50.0 * (v[v.len() * 19 / 20] - v[v.len() / 20]) / get(0, i)
        })
        .fold(0.0, f64::max);

    s.push_str("\n## Obrigado: Polare mit Fehlerband\n\nFahrt in Knoten: Nennwert, darunter das Fehlerband. Es besteht aus der Streuung der \
         unsicheren Eingangsgrößen (90 % der Varianten) und der oben beobachteten Abweichung von Testpolare und ORC-Zertifikat bei \
         ähnlichem Windwinkel. Der Nennwert ist nicht korrigiert. „–“: kein Gleichgewicht.\n\n| TWA |");
    TWS.iter().for_each(|w| s += &format!(" {w} kn |"));
    s += &format!("\n|--:|{}\n", "--:|".repeat(TWS.len()));
    for (i, a) in TWA.iter().enumerate() {
        s += &format!("| {a} |");
        for j in 0..TWS.len() {
            let k = i * TWS.len() + j;
            s += &match all[0][k] {
                Some(b) => format!(" **{:.1}**<br>{:.1}–{:.1} |", b.speed, band(k)[0], band(k)[1]),
                None => " – |".into(),
            };
        }
        s.push('\n');
    }
    s.push_str("\nKrängung und Segel im Nennfall (Grad / `flat` / `RED`; RED 2 = voll, 1 = kleinste Fock, 0,8 = Groß auf 64 % Fläche):\n\n| TWA | 10 kn | 16 kn | 25 kn |\n|--:|--:|--:|--:|\n");
    for a in [40.0, 60.0, 90.0, 135.0] {
        let c = |w| all[0][at(w, a)].map_or("–".into(), |b| format!("{:.0}° / {:.2} / {:.2}", b.heel, b.flat, b.red));
        let _ = writeln!(s, "| {a} | {} | {} | {} |", c(10.0), c(16.0), c(25.0));
    }

    let probe = [(6.0, 45.0), (12.0, 45.0), (20.0, 45.0), (12.0, 90.0), (20.0, 135.0)];
    s.push_str("\n## Was die Unsicherheit ausmacht\n\nÄnderung der Fahrt in Prozent, wenn eine Größe allein auf ihre untere / obere Grenze gesetzt wird.\n\n| Größe | Nennwert | Bereich | Grund |");
    probe.iter().for_each(|(w, a)| s += &format!(" {w} kn, {a}° |"));
    s += &format!("\n|---|--:|:-:|---|{}\n", ":-:|".repeat(probe.len()));
    for (k, u) in UNKNOWN.iter().enumerate() {
        let _ = write!(s, "| {} | {} | {} bis {} | {} |", u.name, x0[k], u.range[0], u.range[1], u.why);
        for (w, a) in probe {
            let d = |c: usize| 100.0 * (get(c, at(w, a)) / get(0, at(w, a)) - 1.0);
            let _ = write!(s, " {:+.1} / {:+.1} |", d(1 + 2 * k), d(2 + 2 * k));
        }
        s.push('\n');
    }
    let _ = write!(
        s,
        "\n{SAMPLES} Varianten, in denen alle fünf Größen gleichzeitig und gleichverteilt schwanken (Halton-Folge), streuen \
         höchstens ±{inputs:.1} %. Der größere Teil des Bands kommt also aus der Modellabweichung. Nicht enthalten sind Seegang, \
         Bewuchs, Segelzustand und Rudergänger; ihr Einfluss ist hier nicht beziffert.\n\n"
    );
    // --- Propeller, Welle, Bugstrahltunnel
    let without = |propeller: bool, thruster: bool| {
        let mut b = base.clone();
        if !propeller {
            b.propeller = None;
        }
        if !thruster {
            b.bow_thruster = None;
        }
        b
    };
    let mut solid = base.clone();
    if let Some(p) = &mut solid.propeller {
        p.kind = PropellerKind::Solid;
    }
    let kinds = [
        ("ohne beides", without(false, false)),
        ("nur Welle und Drehflügelpropeller", without(true, false)),
        ("nur Bugstrahltunnel", without(false, true)),
        ("**beides (Obrigado)**", base.clone()),
        ("zum Vergleich: Festpropeller, blockiert", solid),
    ];
    let speeds = parallel(&kinds, |(_, b)| {
        let y = Yacht::new(b.clone(), t.clone());
        probe.map(|(w, a)| best_near(&y, w, a, all[0][at(w, a)].as_ref()).map_or(f64::NAN, |b| b.speed))
    });
    s.push_str("## Propeller, Welle und Bugstrahltunnel\n\nWiderstandsfläche nach ORC (Welle, Propeller) und Stuntz (Tunnel), Widerstand bei 6 kn, dazu die Fahrt in Knoten und die Änderung in Prozent gegen das Boot ohne beides.\n\n| Fall | Fläche cm² | N bei 6 kn |");
    probe.iter().for_each(|(w, a)| s += &format!(" {w} kn, {a}° |"));
    s += &format!("\n|---|--:|--:|{}\n", "--:|".repeat(probe.len()));
    for ((name, b), v) in kinds.iter().zip(&speeds) {
        let area: f64 = b.propulsion_area().iter().sum();
        let _ = write!(s, "| {name} | {:.0} | {:.0} |", 1e4 * area, 0.5 * RHO_WATER * (6.0 * REF_KNOT).powi(2) * area);
        for (v, v0) in v.iter().zip(&speeds[0]) {
            let _ = write!(s, " {v:.2} ({:+.1}) |", 100.0 * (v / v0 - 1.0));
        }
        s.push('\n');
    }
    s.push('\n');
    // --- Kontrolle in sechs Freiheitsgraden
    let six = strips(false, |b| *b = base.clone())?;
    let runs = parallel(&probe, |&(w, a)| {
        let quasi = all[0][at(w, a)]?;
        let (mut sim, wind) = start(&six, w, a, quasi.flat, quasi.red);
        sim.settle(&FlatWater, &wind, 400.0).map(|r| (quasi, r))
    });
    s.push_str(
        "## Kontrolle in sechs Freiheitsgraden\n\nDieselbe Obrigado mit Rumpfnetz sowie Kiel und Ruder als Streifen, frei gerechnet \
         mit Autopilot aus der Ruhe, gleiche Segelstellung.\n\n| TWS | TWA | stationär kn | 6 DOF kn | Δ % | Krängung ° stationär / 6 DOF | Abdrift ° |\n\
         |--:|--:|--:|--:|--:|--:|--:|\n",
    );
    for ((w, a), r) in probe.iter().zip(runs) {
        let Some((q, r)) = r else {
            let _ = writeln!(s, "| {w} | {a} | kein Gleichgewicht | | | | |");
            continue;
        };
        let v = r.speed / REF_KNOT;
        let d = 100.0 * (v / q.speed - 1.0);
        let _ = writeln!(
            s,
            "| {w} | {a} | {:.2} | {v:.2} | {d:+.1} | {:.1} / {:.1} | {:.1} |",
            q.speed,
            q.heel,
            r.heel / DEG,
            r.leeway / DEG
        );
    }
    s.push_str(
        "\n\
         ## Dateien für Routing\n\n\
         `polars/obrigado.csv` (Nennwert), `polars/obrigado_low.csv` und `polars/obrigado_high.csv` (Rand des Bands). \
         Semikolon-Tabelle, TWA in Grad je Zeile, TWS in Knoten auf 10 m Höhe je Spalte. 0 = nicht segelbar.\n",
    );
    fs::create_dir_all("polars")?;
    fs::write("polars/obrigado.csv", routing(|i| get(0, i)))?;
    fs::write("polars/obrigado_low.csv", routing(|i| band(i)[0]))?;
    fs::write("polars/obrigado_high.csv", routing(|i| band(i)[1]))?;
    match out {
        Some(p) => fs::write(p, s)?,
        None => println!("{s}"),
    }
    eprintln!("Testpolare: {ok}/{n} am Band, {mid}/{n} zur Mitte");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boat(name: &str) -> Boat {
        // Tests laufen im Verzeichnis des Crates, die Daten liegen in der Wurzel
        std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).unwrap();
        load(name).unwrap()
    }

    /// Die abgeleiteten Zahlen in den TOML-Dateien müssen zum Rumpfnetz passen
    #[test]
    fn boat_files_match_the_mesh() {
        for name in ["dehler37_18", "obrigado"] {
            let (file, mesh) = (boat(name), derive(boat(name)).unwrap());
            assert!((file.hull.wetted_area - mesh.hull.wetted_area).abs() < 0.01, "{name} {}", mesh.hull.wetted_area);
            for (a, b) in file.hull.gz_m.iter().zip(&mesh.hull.gz_m) {
                assert!((a - b).abs() < 0.002, "{name} {:?}", mesh.hull.gz_m);
            }
        }
    }

    /// Abschnitt 7.4 des Plans: erst das Testboot, Wind 6 bis 7 kn als Band, 10 %.
    /// Seit Propeller und Welle mitrechnen, verfehlt 150° das Band knapp (docs/validierung.md)
    #[test]
    fn test_polar_within_ten_percent() {
        let boat = boat("dehler37_18");
        let y = Yacht::new(boat, tables().unwrap());
        let mut missed = vec![];
        for r in csv("validation/reference/dehler37_test.csv").unwrap() {
            let [lo, hi] = [6.0, 7.0].map(|w| best(&y, w, r[0]).unwrap().speed);
            if !(r[1] > lo / 1.1 && r[1] < hi / 0.9) {
                missed.push(r[0]);
            }
        }
        assert_eq!(missed, [150.0]);
    }

    #[test]
    fn warm_start_finds_the_same_optimum() {
        let base = boat("obrigado");
        let t = tables().unwrap();
        let [near, far] =
            [nominal(&base), [135.0, 3.2, 1.0, 6900.0, 0.12]].map(|x| Yacht::new(vary(&base, x).unwrap(), t.clone()));
        for (w, a) in [(4.0, 35.0), (6.0, 45.0), (12.0, 45.0), (25.0, 60.0), (20.0, 90.0), (10.0, 135.0), (25.0, 180.0)]
        {
            let known = best(&near, w, a);
            let (x, y) = (best_near(&far, w, a, known.as_ref()), best(&far, w, a));
            let [x, y] = [x, y].map(|b| b.map_or(0.0, |b| b.speed));
            assert!((x - y).abs() < 0.01 * y.max(1.0), "{w} kn {a}°: {x} statt {y}");
        }
    }

    /// Flügel: bei Seitenkraft weniger induzierter Widerstand, aufrecht mehr Reibung
    #[test]
    fn wings_trade_friction_for_induced_drag() {
        let (with, mut plain) = (boat("obrigado"), boat("obrigado"));
        let t = tables().unwrap();
        plain.keel.wings = None;
        let [w, p] = [with, plain].map(|b| Yacht::new(b, t.clone()));
        // 20° Krängung: der Krängungsfaktor des induzierten Widerstands ist dort 1
        let f = |y: &Yacht, leeway: f64| y.hydro.forces(3.0, 20.0 * DEG, leeway, leeway, None);
        assert!(f(&w, 0.0).appendage_friction > f(&p, 0.0).appendage_friction);
        let [a, b] = [&w, &p].map(|y| f(y, 0.06));
        assert!(a.side > b.side, "Seitenkraft {} statt {}", a.side, b.side);
        assert!(a.induced / (a.side * a.side) < b.induced / (b.side * b.side));
    }
}
