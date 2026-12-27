//! M7: Seegang. Bewegungen gegen Capytaine, Zusatzwiderstand gegen die Energiebilanz,
//! Obrigado unter Segeln.
use crate::*;
use sim_core::env::WaterSurface;
use sim_core::math::{split, Vec6};
use sim_core::waves::{Jonswap, Waves};
use std::f64::consts::PI;

const DEEP: f64 = f64::INFINITY;
const DT: f64 = 0.01;

pub fn yacht(name: &str) -> Res<Yacht> {
    let b = Boat::from_toml(&read(&format!("boats/{name}.toml"))?)?;
    Ok(strips(false, |x| *x = b.clone())?.with_seakeeping(&read(&format!("boats/{name}_seakeeping.csv"))?)?)
}

fn only(sim: &mut Sim, on: &[Component]) {
    Component::ALL.iter().for_each(|c| sim.enabled.set(*c, on.contains(c)));
}

/// Tauchen (m/m) und Stampfen (rad/m) ohne Fahrt, Kurs gehalten
fn response(y: &Yacht, omega: f64, dir: f64) -> [f64; 2] {
    let mut s = Sim::new(y.clone(), SimState::at_rest(), 0.02);
    only(&mut s, &[Component::Hydrostatics, Component::Weight, Component::Radiation, Component::Diffraction]);
    s.locks.yaw = true;
    let f = y.floating.as_ref().and_then(|f| f.float_at(0.0)).expect("Boot schwimmt nicht");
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
            let p = omega * s.time;
            for (c, v) in sum.iter_mut().zip([s.state.pos.z - f.sinkage, s.state.q.to_euler().1 - f.trim]) {
                *c = [c[0] + v * p.cos(), c[1] + v * p.sin()];
            }
        }
    }
    sum.map(|c| c[0].hypot(c[1]) * 2.0 / (4 * n) as f64 / a)
}

pub struct Tow {
    /// davon Druckintegration, Strahlung, Beugung, eigene Wellen an der Wasserlinie, tiefes Eintauchen
    parts: [f64; 5],
    /// mittlere Bremskraft, N
    drag: f64,
    /// Zusatzwiderstand aus der abgestrahlten Energie, N
    pub energy: f64,
    heave: f64,
    pitch: f64,
    /// Wasserstand am Bug vom tiefsten bis zum höchsten Wert, mit eigenen Wellen, m
    bow: f64,
}

fn tow(y: &Yacht, sections: &[Vec<f64>], speed: f64, wave: Option<(f64, f64)>) -> Tow {
    tow_at(y, sections, speed, wave, 0.0)
}

/// Schleppversuch: Fahrt festgehalten, Tauchen und Stampfen frei. `mu`: woher die Welle
/// kommt, vom Bug aus, 0 bis unter 90°; schräg sind Rollen und Querbewegung festgehalten.
pub fn tow_at(y: &Yacht, sections: &[Vec<f64>], speed: f64, wave: Option<(f64, f64)>, mu: f64) -> Tow {
    let mut s = Sim::new(y.clone(), SimState::at_rest(), DT);
    only(
        &mut s,
        &[
            Component::Hydrostatics,
            Component::Weight,
            Component::Radiation,
            Component::Diffraction,
            Component::OwnWaves,
            Component::Immersion,
            Component::Munk,
        ],
    );
    s.locks.yaw = true;
    s.state.nu[0] = speed;
    s.state.slow[0] = speed;
    let (a, length) = wave.unwrap_or((0.0, 10.0));
    let w = Waves::regular(a, length, PI + mu, DEEP);
    let (k, omega) = (w.waves[0].k, w.waves[0].omega);
    let encounter = omega + k * speed * mu.cos();
    let calm = LogWind::from_twa(0.0, 0.0);
    let n = (2.0 * PI / encounter / DT).round() as usize;
    // Abschnitte: Lage, Breite, b' = b - U da/dx bei der Begegnungsfrequenz
    let mut xs: Vec<f64> = sections.iter().map(|r| r[1]).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    let dx = xs[1] - xs[0];
    let at = |x: f64, col: usize| {
        let v: Vec<(f64, f64)> = sections.iter().filter(|r| r[1] == x).map(|r| (r[0], r[col])).collect();
        let i = v.partition_point(|p| p.0 < encounter).clamp(1, v.len() - 1);
        let f = ((encounter - v[i - 1].0) / (v[i].0 - v[i - 1].0)).clamp(0.0, 1.0);
        v[i - 1].1 + f * (v[i].1 - v[i - 1].1)
    };
    // Enden: Zusatzmasse null vor dem Bug und hinter dem Heck
    let mass = |i: isize| if i < 0 || i as usize >= xs.len() { 0.0 } else { at(xs[i as usize], 2) };
    let damping: Vec<f64> = (0..xs.len())
        .map(|i| at(xs[i], 3) - speed * (mass(i as isize + 1) - mass(i as isize - 1)) / (2.0 * dx))
        .collect();
    let (settle, count) = (12 * n, 8 * n);
    let (mut force, mut square) = (0.0, vec![0.0; xs.len()]);
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    let depth = 0.5 * y.boat.hull.tc;
    let mut parts = [0.0; 5];
    let mut bow = (f64::MAX, f64::MIN);
    for i in 0..settle + count {
        s.step(&w, &calm);
        s.state.nu[0] = speed;
        if mu != 0.0 {
            [1, 3, 5].iter().for_each(|j| s.state.nu[*j] = 0.0);
        }
        if i < settle {
            continue;
        }
        let o = s.output(&w, &calm);
        let sum = Component::ALL
            .iter()
            .filter(|c| s.enabled.get(**c))
            .fold([0.0; 6], |a: Vec6, c| core::array::from_fn(|j| a[j] + o.loads[*c as usize][j]));
        force -= s.state.q.rotate(split(&sum).0).x / count as f64;
        let named = [
            Component::Hydrostatics,
            Component::Radiation,
            Component::Diffraction,
            Component::OwnWaves,
            Component::Immersion,
        ];
        for (p, c) in parts.iter_mut().zip(named) {
            *p -= s.state.q.rotate(split(&o.loads[c as usize]).0).x / count as f64;
        }
        if let Some(sea) = &y.sea {
            let levels = sea.levels(&w, s.state.pos, s.state.q, speed, s.time);
            let x = 0.5 * y.boat.hull.lwl;
            let p = s.state.pos + s.state.q.rotate(Vec3::new(x, 0.0, 0.0));
            let own = sea.own_at(&sea.own(&levels, &s.state.memory, speed), x);
            let h = p.z + w.elevation(p.x, p.y, s.time) + 0.5 * (own[0] + own[1]);
            bow = (bow.0.min(h), bow.1.max(h));
        }
        let (v, r) = split(&s.state.nu);
        for (x, q) in xs.iter().zip(&mut square) {
            let p = Vec3::new(*x, 0.0, depth);
            let water = s.state.q.unrotate(w.velocity(s.state.pos + s.state.q.rotate(p), s.time));
            let rel = v.z - r.y * x - water.z;
            *q += rel * rel / count as f64;
        }
        for (j, m) in [s.state.pos.z, s.state.q.to_euler().1].iter().enumerate() {
            (lo[j], hi[j]) = (lo[j].min(*m), hi[j].max(*m));
        }
    }
    // Leistung ½ b' V² je Länge, je Begegnungsperiode kommt das Boot eine Wellenlänge
    // gegen die Welle voran: R λ = T_e ∫ ½ b' V² dx, also R = k/(2 ω_e) ∫ b' V² dx. Die Kraft
    // wirkt in Laufrichtung der Welle, längs bleibt davon cos μ
    let energy =
        k * mu.cos() / (2.0 * encounter) * damping.iter().zip(&square).map(|(b, q)| b * 2.0 * q * dx).sum::<f64>();
    Tow {
        bow: bow.1 - bow.0,
        parts,
        drag: force,
        energy,
        heave: 0.5 * (hi[0] - lo[0]) / a,
        pitch: 0.5 * (hi[1] - lo[1]) / (a * k),
    }
}

struct Trip {
    speed: f64,
    roll: f64,
    pitch: f64,
    /// Effektivwert der Senkrechtbeschleunigung am Bug, in g
    bow: f64,
    /// Dasselbe im Cockpit, 0,3 Wasserlinienlängen hinter der Mitte (Setzung)
    cockpit: f64,
    /// Schwankung des scheinbaren Winds am Segel längs und quer durch die Bewegung des Boots, m/s
    flutter: [f64; 2],
    /// mehr als 45° vom Kurs abgekommen
    broach: bool,
    /// Brecher, die den Rumpf treffen, je Stunde
    hits: f64,
    /// Größte Längskraft eines Brechers, N
    blow: f64,
}

/// Wie schnell die Schoten dem Wind folgen, s (Setzung): Fahrtensegler stellen auf den Wind der letzten Minute,
/// nicht auf die einzelne Welle oder Bö
pub const TRIM_TIME: f64 = 60.0;

/// Drei Minuten unter Segeln mit Autopilot, ausgewertet ab der ersten Minute
fn trip(y: &Yacht, tws: f64, twa: f64, sails: [f64; 2], sea: &impl WaterSurface, breaking: bool) -> Option<Trip> {
    let (mut s, wind) = start(y, tws, twa, sails[0], sails[1]);
    s.enabled.set(Component::Breaking, breaking);
    s.dt = DT;
    s.state.nu[0] = 2.5;
    s.state.slow[0] = 2.5;
    let (skip, count) = (6000, 12000);
    let bow = Vec3::new(0.5 * y.boat.hull.lwl, 0.0, 0.0);
    let cockpit = Vec3::new(-0.3 * y.boat.hull.lwl, 0.0, 0.0);
    let mut last = [0.0; 2];
    let (mut m, mut v) = ([0.0; 4], [0.0; 6]);
    let from = |s: &Sim| (s.state.pos.x, s.state.pos.y);
    let (mut origin, mut broach) = ((0.0, 0.0), false);
    // Treffer mit weniger als 1 s Pause gehören zum selben Kamm
    let (mut hits, mut blow, mut quiet) = (0, 0.0_f64, 0);
    s.trim_now(&wind);
    s.controls.main_in_hand = true;
    for i in 0..skip + count {
        // Anfahren: sofort nachtrimmen, danach folgen die Schoten nur noch dem Mittel
        s.controls.trim_time = if i < skip / 2 { 5.0 } else { TRIM_TIME };
        s.step(sea, &wind);
        let (vb, w) = split(&s.state.nu);
        let up = [bow, cockpit].map(|p| s.state.q.rotate(vb + w.cross(p)).z);
        let e = s.state.q.to_euler();
        if !e.0.is_finite() || e.0.abs() > 80.0 * DEG {
            return None;
        }
        broach |= e.2.abs() > 45.0 * DEG;
        if i == skip {
            origin = from(&s);
        }
        if i > skip {
            let o = s.output(sea, &wind);
            let (sin, cos) = o.aero.awa.sin_cos();
            for (x, k, n) in [(e.0, 0, 0), (e.1, 1, 1), (o.aero.aws * cos, 2, 4), (o.aero.aws * sin, 3, 5)] {
                m[k] += x / count as f64;
                v[n] += x * x / count as f64;
            }
            let f = o.loads[Component::Breaking as usize];
            if f.iter().any(|f| *f != 0.0) {
                hits += usize::from(quiet > 100);
                quiet = 0;
                blow = blow.max(f[0].abs());
            }
            quiet += 1;
            for k in 0..2 {
                v[2 + k] += ((up[k] - last[k]) / DT).powi(2) / count as f64;
            }
        }
        last = up;
    }
    let p = from(&s);
    let sd = |k: usize| (v[k] - m[k] * m[k]).max(0.0).sqrt() / DEG;
    Some(Trip {
        speed: (p.0 - origin.0).hypot(p.1 - origin.1) / (count as f64 * DT) / REF_KNOT,
        roll: sd(0),
        pitch: sd(1),
        bow: v[2].sqrt() / sim_core::units::G,
        cockpit: v[3].sqrt() / sim_core::units::G,
        flutter: [(2, 4), (3, 5)].map(|(k, n)| (v[n] - m[k] * m[k]).max(0.0).sqrt()),
        broach,
        hits: hits as f64 * 3600.0 / (count as f64 * DT),
        blow,
    })
}

const HS: [f64; 5] = [0.0, 0.5, 1.0, 2.0, 3.0];
const TP: [f64; 6] = [3.0, 4.0, 5.0, 6.0, 8.0, 11.0];
/// Woher die Wellen kommen, vom Bug aus, und der Windwinkel dazu. Gegen die Welle ist es ein Kreuzkurs
const FROM: [(f64, f64); 5] = [(0.0, 45.0), (45.0, 45.0), (90.0, 90.0), (135.0, 135.0), (180.0, 165.0)];
pub const FLUTTER: &str = "boats/obrigado_sail_flutter.csv";
/// Steiler als Hs / Lp = 0,06 rechnet die lineare Theorie nichts Brauchbares und die See bricht (Setzung).
/// Höhere Wellen bekommen die Bewegung der höchsten erlaubten, mit der Höhe hochgerechnet
const STEEP: f64 = 0.06;

/// Bewegung unter Segeln im Seegang für die Komfortskala des Törnplaners, schreibt polars/obrigado_motion.json
pub fn motion() -> Res<()> {
    let y = yacht("obrigado")?;
    let mut jobs = vec![];
    for hs in &HS[1..] {
        for tp in TP {
            for from in FROM {
                jobs.extend((1..=3).map(|seed| (*hs, tp, from, seed)));
            }
        }
    }
    // Ein Reff bei 16 kn: Die Segel dämpfen das Rollen, das Tuch dafür ist typisch. Am Wind so getrimmt, dass
    // das Boot in glattem Wasser unter den 25° der Segelwahl bleibt (23°)
    let runs = parallel(&jobs, |(hs, tp, (from, twa), seed)| {
        let most = STEEP * sim_core::units::G * tp * tp / (2.0 * PI);
        let sails = match *twa {
            a if a > 100.0 => [1.0, 2.0],
            a if a > 60.0 => [0.75, 1.5],
            _ => [0.65, 1.5],
        };
        let j = Jonswap { hs: hs.min(most), tp: *tp, gamma: 3.3 };
        let t = trip(&y, 16.0, *twa, sails, &Waves::sea(&j, from * DEG + PI, 2.0, f64::INFINITY, 32, *seed), true)?;
        let k = hs / hs.min(most);
        Some([k * t.roll, k * t.pitch, k * t.cockpit * sim_core::units::G, k * t.flutter[0], k * t.flutter[1]])
    });
    // Mittel der drei Seegänge
    let cells: Vec<[f64; 5]> = runs
        .chunks(3)
        .map(|r| {
            let ok: Vec<_> = r.iter().flatten().collect();
            core::array::from_fn(|i| ok.iter().map(|v| v[i]).sum::<f64>() / ok.len() as f64)
        })
        .collect();
    let lost = runs.iter().filter(|r| r.is_none()).count();
    let list = |i: usize, digits: usize| {
        let zero = vec!["0".to_string(); TP.len() * FROM.len()];
        zero.into_iter().chain(cells.iter().map(|c| format!("{:.digits$}", c[i]))).collect::<Vec<_>>().join(",")
    };
    fs::write(
        "polars/obrigado_motion.json",
        format!(
            "{{\"boat\":\"Obrigado\",\"source\":\"sailsim motion\",\n\"note\":\"Effektivwerte unter Segeln in JONSWAP-Seegang. Feld [hs][tp][from], from = woher die Wellen kommen, vom Bug aus. roll und pitch in Grad, heave = Senkrechtbeschleunigung im Cockpit in m/s².\",\n\"hs\":{HS:?},\"tp\":{TP:?},\"from\":{:?},\n\"roll\":[{}],\n\"pitch\":[{}],\n\"heave\":[{}]}}\n",
            FROM.map(|f| f.0),
            list(0, 1),
            list(1, 1),
            list(2, 2)
        ),
    )?;
    let mut out = String::from(
        "# Obrigado: Schwankung des scheinbaren Winds am Segel durch die Bewegung im Seegang, Effektivwert längs und quer, m/s.\n\
         # Erzeugt mit `sailsim motion`, bei 16 kn Wind. from: woher die Wellen kommen, vom Bug aus\nhs_m,tp_s,from_deg,laengs,quer\n",
    );
    let seas = HS[1..].iter().flat_map(|h| TP.iter().flat_map(move |t| FROM.iter().map(move |f| (h, t, f.0))));
    for ((h, t, f), c) in seas.zip(&cells) {
        let _ = writeln!(out, "{h},{t},{f},{:.2},{:.2}", c[3], c[4]);
    }
    fs::write(FLUTTER, out)?;
    println!("{} Fahrten, {lost} gekentert", runs.len());
    Ok(())
}

/// Steile See am Wind, mit und ohne den Stoß brechender Wellen
pub fn breakers(y: &Yacht) -> String {
    let seas = [(0.5, 2.5), (1.0, 4.0), (1.5, 4.5), (2.0, 5.0)];
    const SEEDS: u64 = 6;
    let jobs: Vec<_> = seas
        .iter()
        .flat_map(|h| [true, false].map(|b| (*h, b)))
        .flat_map(|c| (1..=SEEDS).map(move |n| (c, n)))
        .collect();
    let trips = parallel(&jobs, |(((hs, tp), breaking), seed)| {
        let j = Jonswap { hs: *hs, tp: *tp, gamma: 3.3 };
        trip(y, 16.0, 45.0, [0.7, 1.5], &Waves::sea(&j, 45.0 * DEG + PI, 2.0, f64::INFINITY, 32, *seed), *breaking)
    });
    let mut s = String::from(
        "\n## Brechende Wellen\n\n16 kn, 45°, je Zeile sechs Seegänge zu zwei Minuten, einmal mit und einmal ohne den Stoß der Brecher. \
         Unterschied der Fahrt als Mittel der Paare mit Standardfehler.\n\n\
         | Hs m / Tp s | Hs / Wellenlänge | Brecher am Rumpf je Stunde | größte Längskraft N | Fahrt ohne kn | Fahrt mit kn | Unterschied kn |\n\
         |:-:|--:|--:|--:|--:|--:|--:|\n",
    );
    for ((hs, tp), t) in seas.iter().zip(trips.chunks(2 * SEEDS as usize)) {
        let (with, without) = t.split_at(SEEDS as usize);
        let pairs: Vec<_> = with.iter().flatten().zip(without.iter().flatten()).collect();
        let n = pairs.len() as f64;
        let mean = |f: &dyn Fn(&(&Trip, &Trip)) -> f64| pairs.iter().map(f).sum::<f64>() / n;
        let d = mean(&|p| p.0.speed - p.1.speed);
        let error = (mean(&|p| (p.0.speed - p.1.speed - d).powi(2)) / (n - 1.0)).sqrt();
        let _ = writeln!(
            s,
            "| {hs} / {tp} | {:.3} | {:.0} | {:.0} | {:.2} | {:.2} | {d:+.2} ± {error:.2} |",
            hs / (sim_core::units::G * tp * tp / (2.0 * PI)),
            mean(&|p| p.0.hits),
            with.iter().flatten().map(|t| t.blow).fold(0.0, f64::max),
            mean(&|p| p.1.speed),
            mean(&|p| p.0.speed),
        );
    }
    s
}

/// Schleppversuche: gegen die Energiebilanz und gegen Messungen
pub fn towing(y: &Yacht) -> Res<String> {
    // --- Zusatzwiderstand
    let sections = csv("validation/reference/obrigado_sections.csv")?;
    let speed = 5.0 * REF_KNOT;
    let still = tow(y, &sections, speed, None);
    let cases: Vec<(f64, f64)> =
        [6.0, 8.0, 10.0, 12.0, 15.0, 20.0, 30.0].iter().map(|r| (0.1, *r)).chain([(0.2, 12.0), (0.2, 15.0)]).collect();
    let mut s = String::from(
        "\n## Zusatzwiderstand gegen die Welle\n\nSchleppversuch bei 5 kn. „Simulation“: mittlere Kraft der Simulation gegenüber ruhigem \
         Wasser. „Energie“: abgestrahlte Leistung nach dem Ansatz von Gerritsma und Beukelman mit der Dämpfung je Rumpfabschnitt aus \
         Capytaine. Bewegungen je Amplitude beziehungsweise je Wellensteigung.\n\n\
         | Wellenlänge m | Amplitude m | Tauchen | Stampfen | Simulation N | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie N | Verhältnis |\n\
         |--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|\n",
    );
    for ((a, l), t) in cases.iter().zip(parallel(&cases, |c| tow(y, &sections, speed, Some(*c)))) {
        let d = t.drag - still.drag;
        let _ = writeln!(
            s,
            "| {l} | {a} | {:.2} | {:.2} | {d:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.2} |",
            t.heave,
            t.pitch,
            t.parts[0] - still.parts[0],
            t.parts[1] - still.parts[1],
            t.parts[2] - still.parts[2],
            t.parts[3] - still.parts[3],
            t.parts[4] - still.parts[4],
            t.energy,
            d / t.energy
        );
    }

    // --- Gegen Messungen im Schlepptank
    let mut sections = sections;
    sections.extend(csv("validation/reference/obrigado_sections_high.csv")?);
    let l = y.boat.hull.lwl;
    let speed = 0.325 * (9.81 * l).sqrt();
    // Amplitude wie im Tank, 25 mm bei 1,71 m Wasserlinie
    let a = 0.025 / 1.71 * l;
    let still = tow(y, &sections, speed, None);
    let table = csv("validation/reference/delft_added_resistance.csv")?;
    let runs = parallel(&table, |r| tow(y, &sections, speed, Some((a, r[0] * l))));
    let _ = write!(
        s,
        "\n## Zusatzwiderstand gegen Messungen\n\nZwei Yachtrümpfe der Delfter Reihe im Schlepptank (Bordogna 2013), Froude-Zahl 0,325, \
         für die Obrigado also {:.1} kn und {a:.2} m Amplitude. R/(ρ g L a²). Die Obrigado (Breite/Länge {:.2}) ist keiner der beiden \
         Rümpfe (0,36 und 0,24); der Vergleich zeigt Größe und Verlauf, nicht mehr.\n\n\
         | Wellenlänge/LWL | Tank, breit | Tank, schmal | Simulation | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie |\n\
         |--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|\n",
        speed / REF_KNOT,
        y.boat.hull.bwl / l
    );
    let unit = sim_core::units::RHO_WATER * 9.81 * l * a * a;
    for (r, t) in table.iter().zip(&runs) {
        let p: Vec<String> = (0..5).map(|k| format!("{:.2}", (t.parts[k] - still.parts[k]) / unit)).collect();
        let _ = writeln!(
            s,
            "| {} | {:.2} | {:.2} | **{:.2}** | {} | {:.2} |",
            r[0],
            r[1],
            r[2],
            (t.drag - still.drag) / unit,
            p.join(" | "),
            t.energy / unit
        );
    }

    let _ = write!(
        s,
        "\nBewegungen dazu, Modell 43 (breit): Tauchen je Amplitude, Stampfwinkel mal LWL/(2π a).\n\n\
         | Wellenlänge/LWL | Tauchen Tank | Simulation | Stampfen Tank | Simulation |\n|--:|--:|--:|--:|--:|\n"
    );
    for (r, t) in csv("validation/reference/delft_motions.csv")?.iter().zip(&runs) {
        let _ =
            writeln!(s, "| {} | {:.2} | **{:.2}** | {:.2} | **{:.2}** |", r[0], r[1], t.heave, r[2], t.pitch / r[0]);
    }

    // --- Hohe Wellen
    let high = [(13.5, 0.13), (13.5, 0.25), (13.5, 0.4), (18.0, 0.13), (18.0, 0.3), (18.0, 0.5)].into_iter().chain([
        (27.0, 0.13),
        (27.0, 0.5),
        (27.0, 0.8),
        (36.0, 0.5),
        (36.0, 1.0),
    ]);
    let cases: Vec<(f64, f64, bool)> = high.flat_map(|(l, a)| [(l, a, false), (l, a, true)]).collect();
    let mut linear = y.clone();
    linear.sections = None;
    let runs = parallel(&cases, |(l, a, deep)| tow(if *deep { y } else { &linear }, &sections, speed, Some((*a, *l))));
    let _ = write!(
        s,
        "\n## Hohe Wellen\n\nWie oben bei {:.1} kn, mit wachsender Höhe, ohne und mit tiefem Eintauchen. R/(ρ g L a²); bliebe die \
         Kraft quadratisch, stünde je Wellenlänge immer dieselbe Zahl. Beiwert am Bug nach Hengelmolen und Wellens (2022): \
         R L/(ρ g B² (H/2)²) mit der Wasserhöhe H am Bug, dort im Tank über Fahrt und Steilheit fast konstant.\n\n\
         | Wellenlänge m | Höhe m | Tauchen ohne | mit | Stampfen ohne | mit | R N ohne | mit | R/(ρ g L a²) ohne | mit | Wasser am Bug m | Beiwert am Bug |\n\
         |--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|\n",
        speed / REF_KNOT
    );
    for (c, t) in cases.chunks(2).zip(runs.chunks(2)) {
        let (length, a) = (c[0].0, c[0].1);
        let unit = sim_core::units::RHO_WATER * 9.81 * l * a * a;
        let [r, q] = [&t[0], &t[1]].map(|t| t.drag - still.drag);
        let _ = writeln!(
            s,
            "| {length} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {r:.0} | {q:.0} | {:.2} | **{:.2}** | {:.2} | {:.2} |",
            2.0 * a,
            t[0].heave,
            t[1].heave,
            t[0].pitch,
            t[1].pitch,
            r / unit,
            q / unit,
            t[1].bow,
            q * l / (sim_core::units::RHO_WATER * 9.81 * y.boat.hull.bwl.powi(2) * (0.5 * t[1].bow).powi(2))
        );
    }
    Ok(s)
}

pub fn report(out: Option<&String>) -> Res<()> {
    let y = yacht("obrigado")?;
    let mut s = String::from(
        "# M7: Seegang, Obrigado\n\nErzeugt mit `sailsim report-m7 docs/m7_bericht.md`. Nicht von Hand ändern. Erläuterung in \
         [validierung.md](validierung.md).\n\n## Bewegungen ohne Fahrt gegen Capytaine\n\nZeitbereich (Druckintegration, Gedächtnis, \
         Beugung) gegen Frequenzbereich. Tauchen in m je m Wellenamplitude, Stampfen in Grad je m.\n\n\
         | Wellenlänge m | Richtung | Tauchen | Capytaine | Stampfen | Capytaine |\n|--:|---|--:|--:|--:|--:|\n",
    );
    let table = csv("validation/reference/obrigado_rao.csv")?;
    let top = [2, 3].map(|c| table.iter().map(|r| r[c]).fold(0.0, f64::max));
    let rows: Vec<&Vec<f64>> = table
        .iter()
        .filter(|r| [0.8, 1.4, 2.0, 2.4, 3.0].iter().any(|w| (w - r[0]).abs() < 1e-6))
        .filter(|r| [0.0, 120.0, 180.0].contains(&r[1]))
        .collect();
    let mut worst = [0.0f64; 2];
    for (r, v) in rows.iter().zip(parallel(&rows, |r| response(&y, r[0], r[1] * DEG))) {
        let name = if r[1] == 0.0 {
            "von achtern"
        } else if r[1] == 180.0 {
            "von vorn"
        } else {
            "60° von vorn"
        };
        for k in 0..2 {
            worst[k] = worst[k].max((v[k] - r[2 + k]).abs() / top[k]);
        }
        let _ = writeln!(
            s,
            "| {:.0} | {name} | {:.3} | {:.3} | {:.2} | {:.2} |",
            2.0 * PI * 9.81 / (r[0] * r[0]),
            v[0],
            r[2],
            v[1] / DEG,
            r[3] / DEG
        );
    }
    let _ = writeln!(
        s,
        "\nGrößte Abweichung, bezogen auf den Höchstwert: Tauchen {:.1} %, Stampfen {:.1} %.",
        100.0 * worst[0],
        100.0 * worst[1]
    );

    s.push_str(&towing(&y)?);

    // --- Unter Segeln
    let seas = [(0.0, 3.0), (0.5, 3.0), (1.0, 4.0), (1.5, 5.0)];
    let legs =
        [(10.0, 45.0, [1.0, 2.0]), (16.0, 45.0, [0.7, 1.5]), (16.0, 90.0, [0.8, 1.5]), (16.0, 135.0, [1.0, 2.0])];
    let rows: Vec<_> = legs
        .iter()
        .flat_map(|l| seas.iter().map(move |h| (*l, *h, DEEP)))
        .chain([(legs[1], (1.0, 4.0), 8.0)])
        .collect();
    let seeds = |hs: f64| if hs == 0.0 { 1 } else { 3 };
    let jobs: Vec<_> = rows.iter().flat_map(|r| (1..=seeds(r.1 .0)).map(move |n| (*r, n))).collect();
    let trips = parallel(&jobs, |(((tws, twa, sails), (hs, tp), depth), seed)| {
        let j = Jonswap { hs: *hs, tp: *tp, gamma: 3.3 };
        trip(&y, *tws, *twa, *sails, &Waves::sea(&j, twa * DEG + PI, 2.0, *depth, 32, *seed), true)
    });
    s.push_str(
        "\n## Unter Segeln\n\nWindsee aus der Windrichtung (JONSWAP, 32 Wellen, Streuung cos²), Autopilot, ORC-Segel mit festem Trimm. \
         Je Zeile drei verschiedene Seegänge zu zwei Minuten; Fahrt als Mittel mit Spanne, Schwankungen als Standardabweichung. \
         Sonnenschuss: mehr als 45° vom Kurs abgekommen.\n\n\
         | TWS kn | TWA | flat / RED | Hs m / Tp s | Fahrt kn | gegen ruhig % | Rollen ° | Stampfen ° | Bug g | Brecher/h | Sonnenschüsse |\n\
         |--:|--:|:-:|:-:|--:|--:|--:|--:|--:|--:|--:|\n",
    );
    let mut trips = trips.into_iter();
    let mut calm = vec![];
    for ((tws, twa, sails), (hs, tp), depth) in &rows {
        let n = seeds(*hs) as usize;
        let t: Vec<Trip> = trips.by_ref().take(n).flatten().collect();
        let mean = |f: fn(&Trip) -> f64| t.iter().map(f).sum::<f64>() / t.len() as f64;
        let v = mean(|t| t.speed);
        if *hs == 0.0 {
            calm.push((*tws, *twa, v));
        }
        let base = calm.iter().find(|c| (c.0, c.1) == (*tws, *twa)).map_or(f64::NAN, |c| c.2);
        let range = t.iter().map(|t| (t.speed - v).abs()).fold(0.0, f64::max);
        let sea = if *hs == 0.0 {
            "ruhig".into()
        } else {
            format!("{hs} / {tp}{}", if depth.is_finite() { ", 8 m tief" } else { "" })
        };
        let _ = writeln!(
            s,
            "| {tws} | {twa} | {} / {} | {sea} | {v:.2} ± {range:.2} | {:+.1} | {:.1} | {:.1} | {:.2} | {:.0} | {}{} |",
            sails[0],
            sails[1],
            100.0 * (v / base - 1.0),
            mean(|t| t.roll),
            mean(|t| t.pitch),
            mean(|t| t.bow),
            mean(|t| t.hits),
            t.iter().filter(|t| t.broach).count(),
            if t.len() < n { format!(", {} gekentert", n - t.len()) } else { String::new() }
        );
    }
    match out {
        Some(p) => fs::write(p, s)?,
        None => println!("{s}"),
    }
    Ok(())
}
