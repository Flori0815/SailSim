//! ORC-Tabellen, aus Text gelesen. Die Dateien selbst liegen nicht im Repo,
//! siehe `scripts/fetch_orc.sh`.
use crate::interp::{interval, Cubic, Linear};

/// Beiwerte eines Segels über dem scheinbaren Windwinkel (Grad).
#[derive(Clone, Debug)]
pub struct SailCoeffs {
    /// quadratischer viskoser Widerstand
    pub kp: f64,
    cd: Cubic,
    cl: Cubic,
}

impl SailCoeffs {
    /// (cl, cd)
    pub fn eval(&self, awa_deg: f64) -> (f64, f64) {
        let a = awa_deg.clamp(0.0, 180.0);
        (self.cl.eval(a), self.cd.eval(a))
    }
}

/// Restwiderstand je Verdrängungsgewicht (×1000) über Fn, LVR, BTR.
#[derive(Clone, Debug)]
pub struct ResiduarySurface {
    fn_: Vec<f64>,
    lvr: Vec<f64>,
    btr: Vec<f64>,
    data: Vec<f64>,
}

impl ResiduarySurface {
    /// Trilinear, außerhalb linear extrapoliert (wie HydroMod.__load_data).
    pub fn eval(&self, fn_: f64, lvr: f64, btr: f64) -> f64 {
        let cell = |x: &[f64], t: f64| {
            let i = interval(x, t);
            (i, (t - x[i]) / (x[i + 1] - x[i]))
        };
        let (i, a) = cell(&self.fn_, fn_);
        let (j, b) = cell(&self.lvr, lvr);
        let (k, c) = cell(&self.btr, btr);
        let mut sum = 0.0;
        for (di, wa) in [(0, 1.0 - a), (1, a)] {
            for (dj, wb) in [(0, 1.0 - b), (1, b)] {
                for (dk, wc) in [(0, 1.0 - c), (1, c)] {
                    let at = ((i + di) * self.lvr.len() + j + dj) * self.btr.len() + k + dk;
                    sum += wa * wb * wc * self.data[at];
                }
            }
        }
        sum
    }
}

#[derive(Clone, Debug)]
pub struct OrcTables {
    pub main: SailCoeffs,
    pub jib: SailCoeffs,
    pub fcdmult: Linear,
    pub kheff: Linear,
    /// Restwiderstandsbeiwert des Kiels über Fn
    pub rrk: Linear,
    pub residuary: ResiduarySurface,
}

/// Zeilen als Zahlen; leere Felder werden NaN. Erste Zeile ist Kommentar.
fn rows(text: &str) -> Result<Vec<Vec<f64>>, String> {
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.split(',')
                .map(|c| match c.trim() {
                    "" => Ok(f64::NAN),
                    c => c.parse().map_err(|e| format!("'{c}': {e}")),
                })
                .collect()
        })
        .collect()
}

fn sail(text: &str) -> Result<SailCoeffs, String> {
    let r = rows(text)?;
    let [head, awa, cd, cl] = r.as_slice() else {
        return Err(format!("Segeltabelle: 4 Zeilen erwartet, {} gefunden", r.len()));
    };
    Ok(SailCoeffs { kp: head[0], cd: Cubic::new(awa, cd)?, cl: Cubic::new(awa, cl)? })
}

fn curve(text: &str) -> Result<Linear, String> {
    let r = rows(text)?;
    if r.len() < 2 {
        return Err("Kurve: 2 Zeilen erwartet".into());
    }
    Linear::new(&r[0], &r[1])
}

// Aufbau der Tabelle, HydroMod.__load_data: 24 Blöcke (Fn 0,125…0,7) zu je
// 43 Zeilen (Titel, BTR-Kopf, 41 LVR-Zeilen) mit 42 Spalten (LVR + 41 BTR).
const N_FN: usize = 24;
const N_GRID: usize = 41;

fn surface(text: &str) -> Result<ResiduarySurface, String> {
    let lines: Vec<&str> = text.lines().skip(1).filter(|l| !l.trim().is_empty()).collect();
    if lines.len() != N_FN * (N_GRID + 2) {
        return Err(format!("Restwiderstand: {} Zeilen, erwartet {}", lines.len(), N_FN * (N_GRID + 2)));
    }
    let nums = |l: &str, skip: usize| -> Result<Vec<f64>, String> {
        let v: Result<Vec<f64>, _> = l.split(',').skip(skip).map(|c| c.trim().parse()).collect();
        let v = v.map_err(|e| format!("Restwiderstand, Zeile '{l:.40}': {e}"))?;
        if v.len() != N_GRID + 1 - skip {
            return Err(format!("Restwiderstand: {} Spalten", v.len()));
        }
        Ok(v)
    };
    let btr = nums(lines[1], 1)?;
    let mut lvr = Vec::new();
    // bei Fn = 0 kein Widerstand
    let mut data = vec![0.0; N_GRID * N_GRID];
    for (b, block) in lines.chunks(N_GRID + 2).enumerate() {
        for l in &block[2..] {
            let v = nums(l, 0)?;
            if b == 0 {
                lvr.push(v[0]);
            }
            data.extend_from_slice(&v[1..]);
        }
    }
    let mut fn_ = vec![0.0];
    fn_.extend((0..N_FN).map(|i| 0.125 + i as f64 * (0.7 - 0.125) / (N_FN - 1) as f64));
    Ok(ResiduarySurface { fn_, lvr, btr, data })
}

impl OrcTables {
    pub fn parse(main: &str, jib: &str, fcdmult: &str, kheff: &str, rrk: &str, res: &str) -> Result<Self, String> {
        let at = |n: &'static str| move |e: String| format!("{n}: {e}");
        Ok(Self {
            main: sail(main).map_err(at("main"))?,
            jib: sail(jib).map_err(at("jib"))?,
            fcdmult: curve(fcdmult).map_err(at("fcdmult"))?,
            kheff: curve(kheff).map_err(at("kheff"))?,
            rrk: curve(rrk).map_err(at("rrk"))?,
            residuary: surface(res)?,
        })
    }
}
