//! Groß und Fock als gemeinsame Traglinie (Stufe B, Plan 5.4).
//!
//! Winkel in Körperebenen quer zum Mast: 0 = nach achtern, positiv = nach
//! Steuerbord. Ein Baum bei −20° steht also nach Backbord, der Wind von Steuerbord
//! vorn strömt mit negativem Winkel.
//!
//! Induktion innerhalb eines Segels nach Prandtl an der Viertellinie. Zwischen den
//! Segeln wirken ganze Hufeisenwirbel: den Anstellwinkel bestimmt die Störung bei
//! ¾ Sehne (Pistolesi), die Kraft greift mit der Strömung bei ¼ Sehne an. So heben
//! sich die Kräfte der Segel aufeinander reibungsfrei auf, wie es sein muss.
//!
//! Vereinfachungen: Nachlauf gerade in Richtung des mittleren scheinbaren Winds;
//! Traglinie je Segel gerade und senkrecht, auch beim geneigten Vorliek der Fock;
//! Wasserfläche als Spiegel senkrecht zum Mast (auch gekrängt); kein Mast, kein
//! Rigg, keine Abdeckung durch den abgelösten Nachlauf des anderen Segels.
use crate::boat::Boat;
use crate::control::wrap;
use crate::foil::polar::SailPolar;
use crate::foil::strips::horseshoe;
use crate::math::*;
use crate::units::{DEG, MU_AIR, RHO_AIR};
use core::f64::consts::PI;
use libm::{atan2, cos, sin};

pub const PER_SAIL: usize = 15;
/// Groß, dann Fock
pub const N_SAIL: usize = 2 * PER_SAIL;
pub type SailGamma = [f64; N_SAIL];

/// Stellzeit des Baums, s. Setzung, wirkt nur in Manövern.
const BOOM_LAG: f64 = 0.3;

/// Weite des Differenzenquotienten für den Auftriebsanstieg
const SLOPE_STEP: f64 = 0.5 * DEG;

/// Künstliche Viskosität hinter dem Abriss (Chattot 2004): dort kippen sonst
/// benachbarte Streifen abwechselnd ab. Bei fallendem Auftrieb mit Steigung −s
/// verstärkt die Traglinie ein Zickzack von Streifen zu Streifen um s·c/(2·dz);
/// der Ausgleich mit den Nachbarn hebt genau das auf. Bei anliegender Strömung null.
fn viscosity(slope: f64, s: &Strip) -> f64 {
    0.25 * (-slope).max(0.0) * s.chord / (2.0 * s.dz)
}

/// Unterschied zu den Nachbarstreifen desselben Segels
fn curvature(gamma: &SailGamma, i: usize) -> f64 {
    let k = i % PER_SAIL;
    let low = if k > 0 { gamma[i - 1] - gamma[i] } else { 0.0 };
    low + if k + 1 < PER_SAIL { gamma[i + 1] - gamma[i] } else { 0.0 }
}

/// Trimm je Segel: Groß, Fock
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SailTrim {
    /// größter Winkel am Unterliek, den die Schot zulässt, rad
    pub sheet: [f64; 2],
    /// Öffnung nach Lee vom Unterliek bis zum Kopf, rad
    pub twist: [f64; 2],
    /// Wölbung in Sehnenlängen
    pub camber: [f64; 2],
}

impl Default for SailTrim {
    fn default() -> Self {
        Self { sheet: [10.0 * DEG, 14.0 * DEG], twist: [10.0 * DEG; 2], camber: [0.10, 0.12] }
    }
}

#[derive(Clone, Copy, Debug)]
struct Strip {
    /// Vorliek vor O und Höhe über der Wasserlinie
    luff: f64,
    height: f64,
    chord: f64,
    dz: f64,
    /// Kanten für die Wirbel, Höhe unten und oben
    edges: [f64; 2],
    /// Anteil der Höhe im Segel, 0 = Unterliek
    s: f64,
}

/// Punkt auf der Sehne eines Streifens, `at` in Sehnenlängen hinter dem Vorliek
fn on_chord(s: &Strip, angle: f64, at: f64) -> Vec3 {
    let d = at * s.chord;
    Vec3::new(s.luff - d * cos(angle), d * sin(angle), -s.height)
}

#[derive(Clone, Debug)]
pub struct Sails {
    boat: Boat,
    /// Mast vor O
    pub mast_x: f64,
    /// Die Fock steht mit dem Unterliek auf dem Deck. Zwischen Deck und Wasser ist
    /// der Rumpf, keine Luft: die Zirkulation läuft wie bei Flügel und Rumpf bis
    /// zur Spiegelebene durch. `false` = freier Spalt bis zum Wasser.
    pub sealed: bool,
    polar: SailPolar,
}

/// Rigg und Wirbeleinfluss für einen Zeitschritt. Beide ändern sich langsam und
/// bleiben innerhalb eines Schritts stehen; das spart drei Viertel der Rechnung.
#[derive(Clone, Debug)]
pub struct Rig {
    strips: [Strip; N_SAIL],
    /// Auftriebsrichtung zur mittleren Anströmung (x, y)
    lift: [f64; 2],
    /// Abwind im selben Segel je Zirkulation, 1/m
    own: [[f64; PER_SAIL]; N_SAIL],
    /// Einfluss des anderen Segels bei ¼ und ¾ Sehne, (x, y) je Zirkulation
    other: [[[[f64; 2]; PER_SAIL]; N_SAIL]; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct SailLoads {
    pub load: [Vec6; 2],
    pub gamma_rate: SailGamma,
    pub boom_rate: [f64; 2],
}

impl Sails {
    /// `polar`: CSV aus `tools/make_polars.py`. Der Mast steht so, dass der
    /// geometrische Flächenschwerpunkt mittschiffs getrimmter Segel bei
    /// `dynamics.sail_x` liegt (übliche Definition der Vorlage).
    pub fn new(boat: &Boat, polar: &str) -> Result<Self, String> {
        let j = &boat.jib;
        // Seitenverhältnis mit Spiegelung: 2·I²/A, für beide Segel
        let aspect = 2.0 * j.i * j.i / (0.5 * j.i * j.lpg);
        Ok(Self::with_polar(boat, SailPolar::parse(polar, aspect)?))
    }

    pub fn with_polar(boat: &Boat, polar: SailPolar) -> Self {
        let mut s = Self { boat: boat.clone(), mast_x: 0.0, sealed: true, polar };
        let strips = s.strips(2.0);
        let area: f64 = strips.iter().map(|s| s.chord * s.dz).sum();
        let mx: f64 = strips.iter().map(|s| s.chord * s.dz * (s.luff - 0.5 * s.chord)).sum();
        s.mast_x = boat.dynamics.sail_x - mx / area;
        s
    }

    /// Segelschnitt wie die Flächenformeln der Referenz (`Aero::plan`): RED 2 -> 1
    /// verkleinert die Fock, darunter refft das Groß.
    fn strips(&self, red: f64) -> [Strip; N_SAIL] {
        let (m, j) = (&self.boat.main, &self.boat.jib);
        let (ftj, rfm) = ((red - 1.0).max(0.0), red.min(1.0));
        let lpg = j.lpg.min(j.j) + (j.lpg - j.j).max(0.0) * ftj;
        core::array::from_fn(|k| {
            let main = k < PER_SAIL;
            let (foot, span) = if main { (j.hbi + m.boom_above_deck, m.p * rfm) } else { (j.hbi, j.i) };
            // Kanten an Kopf und Unterliek um ein Viertel Streifen eingerückt, siehe foil/strips.rs
            let n = PER_SAIL as f64;
            let dz = span / (n + 0.5);
            let i = (k % PER_SAIL) as f64;
            let low = foot + dz * (i + 0.25);
            let s = (i + 0.75) / (n + 0.5);
            // Achterliek des Groß: Dreieck plus Parabel, Fläche ½PE(1 + roach)
            let chord =
                if main { m.e * rfm * ((1.0 - s) + 3.0 * m.roach * s * (1.0 - s)) } else { j.j.max(lpg) * (1.0 - s) };
            let luff = self.mast_x + if main { 0.0 } else { j.j * (1.0 - s) };
            let bottom = if self.sealed && k == PER_SAIL { 0.0 } else { low };
            Strip { luff, height: low + 0.5 * dz, chord, dz: span / n, edges: [bottom, low + dz], s }
        })
    }

    /// `flow`: Luftgeschwindigkeit gegenüber einem Körperpunkt, Körperachsen
    pub fn rig(&self, red: f64, boom: &[f64; 2], trim: &SailTrim, flow: impl Fn(Vec3) -> Vec3) -> Rig {
        let strips = self.strips(red);
        let mean = mean_flow(&strips, &flow);
        let v = (mean.x * mean.x + mean.y * mean.y).sqrt();
        let wake = if v > 1e-9 { Vec3::new(mean.x / v, mean.y / v, 0.0) } else { -Vec3::X };
        let angles = chord_angles(&strips, boom, trim, &flow);
        let own = core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                let e = strips[i - i % PER_SAIL + j].edges;
                let z = strips[i].height;
                horseshoe(0.0, z, e[0], e[1], 0.0) + horseshoe(0.0, z, -e[1], -e[0], 0.0)
            })
        });
        let other = [0.25, 0.75].map(|at| {
            core::array::from_fn(|i| {
                let p = on_chord(&strips[i], angles[i], at);
                core::array::from_fn(|j| {
                    let k = if i < PER_SAIL { PER_SAIL + j } else { j };
                    let s = &strips[k];
                    let q = on_chord(s, angles[k], 0.25);
                    let end = |h: f64| Vec3::new(q.x, q.y, -h);
                    let core = 0.5 * s.dz;
                    // von oben nach unten durchlaufen: positive Zirkulation dreht um +z
                    let a = induced(p, end(s.edges[1]), end(s.edges[0]), wake, core);
                    let b = induced(p, end(-s.edges[0]), end(-s.edges[1]), wake, core);
                    [a.x + b.x, a.y + b.y]
                })
            })
        });
        Rig { strips, lift: [wake.y, -wake.x], own, other }
    }

    /// Lasten um O, Änderung von Zirkulation und Baumwinkel
    pub fn evaluate(
        &self,
        rig: &Rig,
        gamma: &SailGamma,
        boom: &[f64; 2],
        trim: &SailTrim,
        flow: impl Fn(Vec3) -> Vec3,
        min_tau: f64,
    ) -> SailLoads {
        let mut out = SailLoads { load: [[0.0; 6]; 2], gamma_rate: [0.0; N_SAIL], boom_rate: [0.0; 2] };
        let angles = chord_angles(&rig.strips, boom, trim, &flow);
        for (i, s) in rig.strips.iter().enumerate() {
            let sail = i / PER_SAIL;
            let (mine, theirs) = if sail == 0 { gamma.split_at(PER_SAIL) } else { swap(gamma.split_at(PER_SAIL)) };
            let pos = on_chord(s, angles[i], 0.25);
            let w: f64 = rig.own[i].iter().zip(mine).map(|(a, g)| a * g).sum();
            let free = flow(pos);
            let at = |k: usize| {
                let mut v = [free.x - w * rig.lift[0], free.y - w * rig.lift[1]];
                for (a, g) in rig.other[k][i].iter().zip(theirs) {
                    v[0] += a[0] * g;
                    v[1] += a[1] * g;
                }
                v
            };
            let (q, c) = (at(0), at(1));
            let speed = (c[0] * c[0] + c[1] * c[1]).sqrt();
            let alpha = wrap(atan2(c[1], -c[0]) - angles[i]);
            let camber = trim.camber[sail];
            let re = speed * s.chord * RHO_AIR / MU_AIR;
            let [cl, cd, cm] = self.polar.eval(camber, re, alpha);
            let slope = (self.polar.eval(camber, re, alpha + SLOPE_STEP)[0]
                - self.polar.eval(camber, re, alpha - SLOPE_STEP)[0])
                / (2.0 * SLOPE_STEP);
            let target = 0.5 * speed * s.chord * cl + viscosity(slope, s) * curvature(gamma, i);
            out.gamma_rate[i] = (target - gamma[i]) * (speed / s.chord).min(1.0 / min_tau);

            let lift = RHO_AIR * gamma[i] * s.dz;
            let half = 0.5 * RHO_AIR * speed * s.chord * s.dz;
            let f = Vec3::new(lift * q[1] + half * cd * c[0], -lift * q[0] + half * cd * c[1], 0.0);
            let mut m = pos.cross(f);
            m.z += half * speed * s.chord * cm;
            out.load[sail] = add6(&out.load[sail], &join(f, m));
        }
        for k in 0..2 {
            // Wind drückt den Baum nach Lee, bis die Schot steht. Beim Wechsel der
            // Windseite schwenkt er stetig hinüber.
            let (dir, v) = sail_flow(&rig.strips, k, &flow);
            let push = sin(dir - boom[k]) * v.min(1.0);
            let sheet = trim.sheet[k];
            out.boom_rate[k] = ((boom[k] + push).clamp(-sheet, sheet) - boom[k]) / BOOM_LAG;
        }
        out
    }

    /// Stationäre Zirkulation bei festem Baum: impliziter Euler, dessen Schritt mit dem
    /// Fortschritt wächst und so in Newton übergeht. `None`, wenn keine gefunden wird.
    pub fn settle(
        &self,
        rig: &Rig,
        gamma: &mut SailGamma,
        boom: &[f64; 2],
        trim: &SailTrim,
        flow: impl Fn(Vec3) -> Vec3,
    ) -> Option<()> {
        let angles = chord_angles(&rig.strips, boom, trim, &flow);
        let free: [Vec3; N_SAIL] = core::array::from_fn(|i| flow(on_chord(&rig.strips[i], angles[i], 0.25)));
        // Störgeschwindigkeit bei ¾ Sehne je Zirkulation
        let effect = |i: usize, j: usize| {
            if i / PER_SAIL == j / PER_SAIL {
                rig.lift.map(|l| -l * rig.own[i][j % PER_SAIL])
            } else {
                rig.other[1][i][j % PER_SAIL]
            }
        };
        let (mut step, mut before) = (1.0, f64::MAX);
        // Bricht ab, wenn der Fehler sich 25 Schritte lang nicht halbiert
        let (mut goal, mut stuck) = (f64::MAX, 0);
        while stuck < 25 {
            let mut m = [[0.0; N_SAIL]; N_SAIL];
            let mut miss = [0.0; N_SAIL];
            for i in 0..N_SAIL {
                let s = &rig.strips[i];
                let (mut x, mut y) = (free[i].x, free[i].y);
                for (j, g) in gamma.iter().enumerate() {
                    let e = effect(i, j);
                    (x, y) = (x + e[0] * g, y + e[1] * g);
                }
                let v = (x * x + y * y).sqrt();
                let alpha = wrap(atan2(y, -x) - angles[i]);
                let camber = trim.camber[i / PER_SAIL];
                let cl = |a: f64| self.polar.eval(camber, v * s.chord * RHO_AIR / MU_AIR, a)[0];
                let slope = (cl(alpha + SLOPE_STEP) - cl(alpha - SLOPE_STEP)) / (2.0 * SLOPE_STEP);
                let mu = viscosity(slope, s);
                let c0 = cl(alpha);
                miss[i] = 0.5 * v * s.chord * c0 + mu * curvature(gamma, i) - gamma[i];
                for (j, m) in m[i].iter_mut().enumerate() {
                    let e = effect(i, j);
                    let (da, dv) = ((y * e[0] - x * e[1]) / (v * v), (x * e[0] + y * e[1]) / v);
                    *m = -0.5 * s.chord * (v * slope * da + c0 * dv);
                }
                m[i][i] += 1.0;
                for near in [i.wrapping_sub(1), i + 1] {
                    if near < N_SAIL && near / PER_SAIL == i / PER_SAIL {
                        m[i][i] += mu;
                        m[i][near] -= mu;
                    }
                }
            }
            let size = miss.iter().fold(0.0f64, |a, b| a.max(b.abs()));
            if size < 1e-6 {
                return Some(());
            }
            step = if size < before { (step * 2.0f64).min(1e6) } else { (step * 0.2).max(0.1) };
            before = size;
            (goal, stuck) = if size < goal { (0.5 * size, 0) } else { (goal, stuck + 1) };
            (0..N_SAIL).for_each(|i| m[i][i] += 1.0 / step);
            let d = solve(&m, &miss);
            (0..N_SAIL).for_each(|i| gamma[i] += d[i]);
        }
        None
    }

    /// Ruhelage der Bäume, wenn der Wind von vorn bis achterlich steht
    pub fn boom_rest(&self, red: f64, trim: &SailTrim, flow: impl Fn(Vec3) -> Vec3) -> [f64; 2] {
        let strips = self.strips(red);
        core::array::from_fn(|k| sail_flow(&strips, k, &flow).0.clamp(-trim.sheet[k], trim.sheet[k]))
    }

    /// Je Streifen Vorliek vor O, Höhe über der Wasserlinie, Sehne, Sehnenwinkel und
    /// Zirkulation
    pub fn shape(
        &self,
        red: f64,
        gamma: &SailGamma,
        boom: &[f64; 2],
        trim: &SailTrim,
        flow: impl Fn(Vec3) -> Vec3,
    ) -> Vec<[f64; 5]> {
        let strips = self.strips(red);
        let angles = chord_angles(&strips, boom, trim, &flow);
        (0..N_SAIL).map(|i| [strips[i].luff, strips[i].height, strips[i].chord, angles[i], gamma[i]]).collect()
    }

    /// Fläche Groß und Fock
    pub fn areas(&self, red: f64) -> [f64; 2] {
        let s = self.strips(red);
        [0, 1].map(|k| s[k * PER_SAIL..(k + 1) * PER_SAIL].iter().map(|s| s.chord * s.dz).sum())
    }
}

fn swap<T>((a, b): (T, T)) -> (T, T) {
    (b, a)
}

/// Flächengewichtetes Mittel der ungestörten Anströmung
fn mean_flow(strips: &[Strip], flow: &impl Fn(Vec3) -> Vec3) -> Vec3 {
    let (mut sum, mut area) = (Vec3::ZERO, 0.0);
    for s in strips {
        sum += flow(Vec3::new(s.luff, 0.0, -s.height)) * (s.chord * s.dz);
        area += s.chord * s.dz;
    }
    sum * (1.0 / area)
}

/// Richtung und Betrag der Anströmung eines Segels
fn sail_flow(strips: &[Strip; N_SAIL], sail: usize, flow: &impl Fn(Vec3) -> Vec3) -> (f64, f64) {
    let v = mean_flow(&strips[sail * PER_SAIL..(sail + 1) * PER_SAIL], flow);
    (atan2(v.y, -v.x), (v.x * v.x + v.y * v.y).sqrt())
}

/// Sehnenwinkel je Streifen: Baum plus Twist. Der Druck öffnet das Achterliek nach
/// Lee; ein killendes Segel (unter 5° Anstellung am Baum) hat keinen Twist.
fn chord_angles(
    strips: &[Strip; N_SAIL],
    boom: &[f64; 2],
    trim: &SailTrim,
    flow: &impl Fn(Vec3) -> Vec3,
) -> [f64; N_SAIL] {
    let open: [f64; 2] = core::array::from_fn(|k| {
        let load = sin(sail_flow(strips, k, flow).0 - boom[k]) / sin(5.0 * DEG);
        trim.twist[k] * load.clamp(-1.0, 1.0)
    });
    core::array::from_fn(|i| boom[i / PER_SAIL] + open[i / PER_SAIL] * strips[i].s)
}

/// Biot-Savart: Hufeisenwirbel der Stärke 1, gebunden von `a` nach `b`, freie
/// Schenkel in Richtung `d`.
fn induced(p: Vec3, a: Vec3, b: Vec3, d: Vec3, core: f64) -> Vec3 {
    let c2 = core * core;
    let leg = |from: Vec3| {
        let r = p - from;
        let (n, along) = (r.norm().max(1e-9), r.dot(d));
        let h2 = (n * n - along * along).max(0.0);
        d.cross(r) * ((1.0 + along / n) / (h2 + c2))
    };
    let e = b - a;
    let e = e * (1.0 / e.norm());
    let (ra, rb) = (p - a, p - b);
    let along = ra.dot(e);
    let h2 = (ra.dot(ra) - along * along).max(0.0);
    let bound = e.cross(ra) * ((along / ra.norm().max(1e-9) - rb.dot(e) / rb.norm().max(1e-9)) / (h2 + c2));
    (leg(b) - leg(a) + bound) * (1.0 / (4.0 * PI))
}

/// Induzierter Widerstand aus der Trefftz-Ebene weit hinter den Segeln, je
/// Luftgeschwindigkeit unabhängig: ½ρ Σ Γ w dz. Nur zur Prüfung.
pub fn trefftz_drag(rig: &Rig, gamma: &SailGamma, trim_boom: [f64; N_SAIL]) -> f64 {
    let wake = Vec3::new(-rig.lift[1], rig.lift[0], 0.0);
    let lift = Vec3::new(rig.lift[0], rig.lift[1], 0.0);
    let at = |i: usize| {
        let q = on_chord(&rig.strips[i], trim_boom[i], 0.25);
        // in der Ebene quer zum Nachlauf
        q - wake * q.dot(wake)
    };
    let mut drag = 0.0;
    for i in 0..N_SAIL {
        let p = at(i);
        for j in 0..N_SAIL {
            let e = rig.strips[j].edges;
            // Innerhalb eines Segels gerade Traglinie wie im Modell
            let q = if i / PER_SAIL == j / PER_SAIL { p } else { at(j) };
            for (top, low) in [(e[1], e[0]), (-e[0], -e[1])] {
                // zwei beidseitig unendliche Wirbel: doppelt so stark wie halbunendliche
                let line = |h: f64| {
                    let r = p - Vec3::new(q.x, q.y, -h);
                    wake.cross(r) * (1.0 / (2.0 * PI * r.dot(r)))
                };
                drag -= 0.5 * RHO_AIR * gamma[i] * gamma[j] * (line(low) - line(top)).dot(lift) * rig.strips[i].dz;
            }
        }
    }
    drag
}
