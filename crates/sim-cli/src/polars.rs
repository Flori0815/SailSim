//! Polaren der Obrigado für Wetterrouting: je Segelgarderobe über Wind und Seegang.
//!
//! Stationär mit den Kräften der Stufe A und ORC-Beiwerten (geprüft in M6). Der Seegang wirkt
//! als mittlerer Zusatzwiderstand nach Gerritsma und Beukelman. Alles gilt gegenüber dem
//! Die Schoten stehen: Getrimmt wird nach dem Mittel des Winds, und die Segelkraft ist das Mittel über das, was
//! schneller schwankt (Böen und die Bewegung des Boots, `Flutter`). Alles gilt gegenüber dem
//! Wasser; Strom verrechnet die Abfrage (`polars/polar.js`).
use crate::*;
use sim_core::aero::strips::SailSet;
use sim_core::interp::Linear;
use sim_core::trim::{maximize_speed, Steady};

const DRAG: &str = "boats/obrigado_wave_drag.csv";
const TWS: [f64; 14] = [3.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 25.0, 30.0, 35.0];
const TWA: [f64; 19] = [
    30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0, 140.0, 150.0, 160.0, 170.0,
    180.0,
];
const HS: [f64; 7] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
const TP: [f64; 6] = [3.0, 4.0, 5.0, 6.0, 8.0, 11.0];
const FROM: [f64; 5] = [0.0, 45.0, 90.0, 135.0, 180.0];

struct Sails {
    id: &'static str,
    name: &'static str,
    set: SailSet,
}

/// Groß, Fock, Code 0: verbliebene Vorlieksanteile
const fn sails(id: &'static str, name: &'static str, main: f64, jib: f64, code0: f64) -> Sails {
    Sails { id, name, set: SailSet { main, overlap: 1.0, jib, code0 } }
}

const SAILS: [Sails; 8] = [
    sails("voll", "Groß voll, Fock", 1.0, 1.0, 0.0),
    sails("reff1", "1. Reff, Fock", 0.88, 1.0, 0.0),
    sails("reff1_fock80", "1. Reff, Fock 80 %", 0.88, 0.8, 0.0),
    sails("reff2_fock80", "2. Reff, Fock 80 %", 0.76, 0.8, 0.0),
    sails("reff2_fock60", "2. Reff, Fock 60 %", 0.76, 0.6, 0.0),
    sails("reff2_fock40", "2. Reff, Fock 40 %", 0.76, 0.4, 0.0),
    sails("code0", "Groß voll, Code 0", 1.0, 0.0, 1.0),
    sails("fock", "nur Fock", 0.0, 1.0, 0.0),
];

const SPEEDS: [f64; 9] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
const MU: [f64; 5] = [0.0, 20.0, 40.0, 60.0, 75.0];
const LENGTHS: [f64; 15] = [4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0, 14.0, 17.0, 20.0, 25.0, 32.0, 45.0, 70.0, 110.0];

/// Zusatzwiderstand je Amplitude² in regelmäßigen Wellen
pub fn wave_drag() -> Res<()> {
    let y = m7::yacht("obrigado")?;
    // Beide Tabellen haben dieselben Abschnitte; Lage gerundet gleich
    let mut sections = csv("validation/reference/obrigado_sections.csv")?;
    let xs: Vec<f64> = sections[..12].iter().map(|r| r[1]).collect();
    for (i, mut r) in csv("validation/reference/obrigado_sections_high.csv")?.into_iter().enumerate() {
        if (r[1] - xs[i % 12]).abs() > 1e-3 {
            return Err("Abschnitte der beiden Tabellen verschieden".into());
        }
        r[1] = xs[i % 12];
        sections.push(r);
    }
    let jobs: Vec<_> = SPEEDS.iter().flat_map(|v| MU.iter().flat_map(move |m| LENGTHS.map(|l| (*v, *m, l)))).collect();
    let a = 0.05;
    let r =
        parallel(&jobs, |(v, m, l)| m7::tow_at(&y, &sections, v * REF_KNOT, Some((a, *l)), m * DEG).energy / (a * a));
    let mut out = String::from(
        "# Obrigado: mittlerer Zusatzwiderstand nach Gerritsma und Beukelman je Wellenamplitude², N/m². Erzeugt mit `sailsim wave-drag`\n\
         # mu: woher die Welle kommt, vom Bug aus. Ab 90° null gesetzt\nv_kn,mu_deg,laenge_m,r\n",
    );
    for ((v, m, l), r) in jobs.iter().zip(r) {
        let _ = writeln!(out, "{v},{m},{l},{r:.0}");
    }
    fs::write(DRAG, out)?;
    Ok(())
}

/// Lineare Interpolation über ein vollständiges Raster, am Rand festgehalten
fn cell(x: &[f64], t: f64) -> (usize, f64) {
    let i = x.partition_point(|a| *a <= t).clamp(1, x.len() - 1);
    (i - 1, ((t - x[i - 1]) / (x[i] - x[i - 1])).clamp(0.0, 1.0))
}

struct WaveDrag(Vec<f64>);

impl WaveDrag {
    fn load() -> Res<Self> {
        let r: Vec<f64> = csv(DRAG)?.iter().map(|r| r[3]).collect();
        if r.len() != SPEEDS.len() * MU.len() * LENGTHS.len() {
            return Err(format!("{DRAG} passt nicht zum Raster").into());
        }
        Ok(Self(r))
    }
    /// regelmäßige Welle, N/m²; `v` in Knoten, `mu` in Grad
    fn regular(&self, v: f64, mu: f64, length: f64) -> f64 {
        if mu >= 90.0 {
            return 0.0;
        }
        // Zwischen 75° und 90° gegen null
        let tail = ((90.0 - mu) / 15.0).min(1.0);
        let ((i, a), (j, b), (k, c)) = (cell(&SPEEDS, v), cell(&MU, mu), cell(&LENGTHS, length));
        let mut sum = 0.0;
        for (di, wa) in [(0, 1.0 - a), (1, a)] {
            for (dj, wb) in [(0, 1.0 - b), (1, b)] {
                for (dk, wc) in [(0, 1.0 - c), (1, c)] {
                    sum += wa * wb * wc * self.0[((i + di) * MU.len() + j + dj) * LENGTHS.len() + k + dk];
                }
            }
        }
        tail * sum.max(0.0)
    }
    /// Seegang mit Hs = 1 m, JONSWAP und cos²-Streuung wie in der Simulation, N
    fn sea(&self, v: f64, tp: f64, from: f64) -> f64 {
        const N: usize = 40;
        let waves = Jonswap { hs: 1.0, tp, gamma: 3.3 }.frequencies(N);
        let (mut sum, mut weight) = (0.0, 0.0);
        for t in 0..36 {
            let theta = -87.5 + 5.0 * t as f64;
            let w = (theta * DEG).cos().powi(2);
            let mu = (from + theta).abs();
            let mu = if mu > 180.0 { 360.0 - mu } else { mu };
            for omega in &waves {
                sum += w * self.regular(v, mu, 2.0 * PI * sim_core::units::G / (omega * omega));
            }
            weight += w * N as f64;
        }
        // Σ a² = 2 m0 = Hs²/8
        sum / weight / 8.0
    }
}

/// Schwankung des Winds am Segel, die niemand austrimmt, m/s
struct Flutter(Vec<[f64; 2]>);

/// Höhen der Tabelle, Perioden und Richtungen wie `TP` und `FROM`
const FLUTTER_HS: [f64; 4] = [0.5, 1.0, 2.0, 3.0];

impl Flutter {
    fn load() -> Res<Self> {
        let r = csv(m7::FLUTTER)?;
        if r.len() != FLUTTER_HS.len() * TP.len() * FROM.len() {
            return Err(format!("{} passt nicht zum Raster", m7::FLUTTER).into());
        }
        Ok(Self(r.iter().map(|r| [r[3], r[4]]).collect()))
    }
    /// Durch die Bewegung im Seegang, längs und quer zum Boot. Zwischen den Höhen linear, darüber im Verhältnis
    fn boat(&self, hs: f64, sea: usize) -> [f64; 2] {
        let at = |i: usize| self.0[i * TP.len() * FROM.len() + sea];
        let n = FLUTTER_HS.len();
        let i = FLUTTER_HS.partition_point(|h| *h <= hs);
        match i {
            0 => at(0).map(|v| v * hs / FLUTTER_HS[0]),
            i if i == n => at(n - 1).map(|v| v * hs / FLUTTER_HS[n - 1]),
            i => {
                let k = (hs - FLUTTER_HS[i - 1]) / (FLUTTER_HS[i] - FLUTTER_HS[i - 1]);
                core::array::from_fn(|c| at(i - 1)[c] + k * (at(i)[c] - at(i - 1)[c]))
            }
        }
    }
    /// Böigkeit, soweit sie schneller ist als das Trimmen (`m7::TRIM_TIME`). Spektrum über See nach ISO 19901-1
    /// (Frøya, Andersen und Løvseth 2006), Formel und Grenzen 1/600 bis 0,5 Hz aus
    /// https://sima.sintef.no/docs/5.0/simo/modelling/environment/wind_spectra.html. Gemessen ist es bei mehr als
    /// 14 m/s, darunter fortgesetzt. Quer dieselbe Stärke wie längs (Setzung)
    fn gusts(tws: f64) -> f64 {
        let u = tws * REF_KNOT;
        let (lo, hi, n) = ((1.0 / 600.0f64).ln(), 0.5f64.ln(), 400);
        let step = (hi - lo) / n as f64;
        let var: f64 = (0..n)
            .map(|i| {
                let f = (lo + (i as f64 + 0.5) * step).exp();
                let s = 320.0 * (u / 10.0).powi(2)
                    / (1.0 + (172.0 * f * (u / 10.0).powf(-0.75)).powf(0.468)).powf(5.0 / (3.0 * 0.468));
                let w = 2.0 * PI * f * m7::TRIM_TIME;
                s * f * step * w * w / (1.0 + w * w)
            })
            .sum();
        var.sqrt()
    }
}

/// Stufen der Schwankung quer zum scheinbaren Wind, m/s, für die gerechnet wird
const LEVELS: [f64; 6] = [0.0, 0.5, 1.0, 1.5, 2.5, 4.0];

/// Fahrt kn, Krängung und Abdrift in Grad über dem Zusatzwiderstand
struct Curve(Vec<[f64; 4]>);

const DRAGS: [f64; 13] = [0.0, 40.0, 100.0, 180.0, 280.0, 400.0, 550.0, 750.0, 1000.0, 1300.0, 1700.0, 2300.0, 3200.0];

fn curve(y: &Yacht, set: &SailSet, tws: f64, twa: f64, flutter: f64) -> Curve {
    let mut sim = Sim::new(y.clone(), SimState::at_rest(), DEFAULT_DT);
    (sim.controls.reef, sim.controls.furl, sim.controls.code0) = (set.main, set.jib, set.code0);
    sim.controls.flutter = [flutter; 2];
    let wind = LogWind::from_twa(tws * REF_KNOT, twa * DEG);
    let mut out: Vec<[f64; 4]> = vec![];
    let mut last: Option<(f64, Steady)> = None;
    for d in DRAGS {
        sim.wave_drag = d;
        let mut starts = vec![];
        if let Some((flat, s)) = last {
            starts.push((flat, s));
        }
        if d == 0.0 {
            for (speed, heel) in [(2.5, 10.0), (1.2, 2.0), (3.2, 20.0), (0.6, 1.0)] {
                for flat in [0.95, 0.7] {
                    starts.push((flat, Steady { speed, heel: heel * DEG, leeway: 2.0 * DEG }));
                }
            }
        }
        let best = starts
            .iter()
            .filter_map(|(flat, s)| {
                maximize_speed(&mut sim, &wind, s, &[(0.53, 1.0)], &[*flat], |s, x| s.controls.flat = x[0])
            })
            .max_by(|a, b| a.1.speed.total_cmp(&b.1.speed));
        let Some((x, s)) = best else { break };
        // Mehr Widerstand kann nicht schneller machen: sonst hing der Punkt davor an einem Nebenoptimum
        let v = out.last().map_or(f64::INFINITY, |p| p[1]).min(s.speed / REF_KNOT);
        out.push([d, v, s.heel / DEG, s.leeway / DEG]);
        last = Some((x[0], s));
    }
    Curve(out)
}

/// Kein Gleichgewicht: legt sich zu weit auf die Seite oder macht keine Fahrt. Die Krängung
/// steht für „nicht segelbar“, die Segelwahl schließt sie damit aus
const NOT_SAILABLE: [f64; 3] = [0.0, 90.0, 0.0];

impl Curve {
    fn at(&self, d: f64) -> [f64; 3] {
        let n = self.0.len();
        if n == 0 {
            return NOT_SAILABLE;
        }
        let end = self.0[n - 1];
        if d >= end[0] || n == 1 {
            // Kein Gleichgewicht mehr: bis zur nächsten Stufe auf null
            let next = DRAGS.get(n).copied().unwrap_or(2.0 * end[0]);
            let k = ((next - d) / (next - end[0])).clamp(0.0, 1.0);
            return [k * end[1], end[2], end[3]];
        }
        let xs: Vec<f64> = self.0.iter().map(|p| p[0]).collect();
        core::array::from_fn(|i| {
            Linear::new(&xs, &self.0.iter().map(|p| p[i + 1]).collect::<Vec<_>>()).map_or(0.0, |l| l.eval(d))
        })
    }
    /// Höchste Fahrt, bei der der Zusatzwiderstand zur Fahrt passt; `r`: N über `SPEEDS`
    fn in_waves(&self, r: &Linear) -> [f64; 3] {
        if self.0.is_empty() {
            return NOT_SAILABLE;
        }
        let gap = |v: f64| self.at(r.eval(v).max(0.0))[0] - v;
        let top = self.at(0.0)[0];
        const N: usize = 60;
        let mut hi = top;
        for i in (0..N).rev() {
            let lo = top * i as f64 / N as f64;
            if gap(lo) >= 0.0 {
                let (mut a, mut b) = (lo, hi);
                for _ in 0..30 {
                    let m = 0.5 * (a + b);
                    if gap(m) >= 0.0 {
                        a = m;
                    } else {
                        b = m;
                    }
                }
                let p = self.at(r.eval(a).max(0.0));
                return [a, p[1], p[2]];
            }
            hi = lo;
        }
        [0.0; 3]
    }
}

fn list(x: &[f64]) -> String {
    x.iter().map(f64::to_string).collect::<Vec<_>>().join(",")
}

pub fn write() -> Res<()> {
    let b = m6::derive(m6::load("obrigado")?).ok_or("Boot schwimmt nicht")?;
    let c = b.code0.ok_or("kein Code 0")?;
    let mut y = Yacht::new(b, tables()?);
    y.aero = y
        .aero
        .with_flying(&c, &read("data/orc/flying.csv").map_err(|e| format!("{e}, scripts/fetch_orc_flying.sh"))?)?;
    let jobs: Vec<_> = SAILS.iter().flat_map(|s| TWS.iter().flat_map(move |w| TWA.map(|a| (s, *w, a)))).collect();
    let curves = parallel(&jobs, |(s, w, a)| LEVELS.map(|f| curve(&y, &s.set, *w, *a, f)));
    let flutter = Flutter::load()?;
    let points: Vec<_> = jobs.iter().map(|(_, w, a)| (*w, *a)).zip(&curves).collect();

    // N bei Hs = 1 m über der Fahrt, je Periode und Richtung
    let drag = WaveDrag::load()?;
    let mut knots = vec![0.0];
    knots.extend(SPEEDS);
    let seas: Vec<(f64, f64)> = TP.iter().flat_map(|t| FROM.map(|f| (*t, f))).collect();
    let unit: Vec<Vec<f64>> = parallel(&seas, |(t, f)| knots.iter().map(|v| drag.sea(*v, *t, *f)).collect());

    let cells = parallel(&points, |((tws, twa), levels)| {
        let gusts = Flutter::gusts(*tws);
        // Scheinbarer Windwinkel aus der Fahrt in glattem Wasser
        let v = levels[0].at(0.0)[0];
        let awa = (tws * (twa * DEG).sin()).atan2(tws * (twa * DEG).cos() + v);
        let mut out = vec![];
        for h in HS {
            for (k, u) in unit.iter().enumerate() {
                let r = Linear::new(&knots, &u.iter().map(|x| x * h * h).collect::<Vec<_>>()).expect("Raster");
                // Nur was quer zum scheinbaren Wind schwankt, dreht ihn
                let [long, side] = flutter.boat(h, k);
                let s = (gusts.powi(2) + (long * awa.sin()).powi(2) + (side * awa.cos()).powi(2)).sqrt();
                let (i, f) = cell(&LEVELS, s);
                // Schwankung kostet nur. Im Mittel der Kräfte steckt auch ihre Energie: Bei wenig Wind schaukelte sich
                // das Boot sonst voran, und bei viel Wind trüge es mehr Tuch. Darum höchstens die Fahrt und mindestens
                // die Krängung der ruhigeren Stufen
                let calmest = |n: usize| {
                    levels[..=n]
                        .iter()
                        .map(|c| if h == 0.0 { c.at(0.0) } else { c.in_waves(&r) })
                        .reduce(|a, b| match (a == NOT_SAILABLE, a[0] < b[0]) {
                            (true, _) => a,
                            (_, slower) => {
                                let [v, _, leeway, ..] = if slower { a } else { b };
                                [v, a[1].max(b[1]), leeway]
                            }
                        })
                        .expect("Stufe 0")
                };
                let (a, b) = (calmest(i), calmest(i + 1));
                out.push(match (a == NOT_SAILABLE, b == NOT_SAILABLE) {
                    (false, false) => core::array::from_fn(|n| a[n] + f * (b[n] - a[n])),
                    (true, _) => a,
                    (_, true) => {
                        if f < 0.5 {
                            a
                        } else {
                            b
                        }
                    }
                });
            }
        }
        out
    });

    let mut s = format!(
        "{{\"boat\":\"Obrigado\",\"source\":\"sailsim polars\",\n\"note\":\"Winkel gegen das Wasser: Wind übers Wasser, twa zum Kurs durchs Wasser, wave = woher die Wellen kommen, vom Bug aus. Feld [sail][tws][twa][hs][tp][wave], speed in 1/100 kn, heel und leeway in 1/10 Grad. heel 900: nicht segelbar.\",\n\
         \"tws\":[{}],\"twa\":[{}],\"hs\":[{}],\"tp\":[{}],\"wave\":[{}],\n\"sails\":[",
        list(&TWS), list(&TWA), list(&HS), list(&TP), list(&FROM)
    );
    s += &SAILS
        .iter()
        .map(|k| {
            format!(
                "{{\"id\":\"{}\",\"name\":\"{}\",\"main\":{},\"jib\":{},\"code0\":{}}}",
                k.id, k.name, k.set.main, k.set.jib, k.set.code0
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    s.push(']');
    for (i, (name, scale)) in [("speed", 100.0), ("heel", 10.0), ("leeway", 10.0)].iter().enumerate() {
        let _ = write!(s, ",\n\"{name}\":[");
        let all: Vec<String> = cells.iter().flatten().map(|p| ((p[i] * scale).round() as i64).to_string()).collect();
        s += &all.join(",");
        s.push(']');
    }
    s += "}\n";
    fs::write("polars/obrigado.json", s)?;

    let failed = curves.iter().filter(|c| c[0].0.is_empty()).count();
    eprintln!(
        "{} Zellen, {failed} von {} Windpunkten ohne Gleichgewicht",
        cells.iter().map(Vec::len).sum::<usize>(),
        jobs.len()
    );
    Ok(())
}
