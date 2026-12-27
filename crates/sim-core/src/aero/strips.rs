//! Groß, Fock und Code 0 als gemeinsame Traglinie (Stufe B, Plan 5.4).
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
use crate::boat::{Boat, Code0Data};
use crate::control::wrap;
use crate::foil::polar::SailPolar;
use crate::foil::strips::horseshoe;
use crate::math::*;
use crate::units::{DEG, MU_AIR, RHO_AIR};
use core::f64::consts::{FRAC_1_SQRT_2, PI};
use libm::{atan2, cos, sin};

pub const PER_SAIL: usize = 15;
/// Groß, Fock, Code 0
pub const SAILS: usize = 3;
pub const N_SAIL: usize = SAILS * PER_SAIL;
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

/// Der Code 0 steht dicht vor der Fock: Abstand weit unter der Sehne. Ein einzelner
/// Wirbel je Sehne wirkt dort viel zu stark. Zwischen ihm und den anderen Segeln ist die
/// Zirkulation deshalb nach der dünnen Platte verteilt (Glauert): Stelle x = ½(1 − cos θ),
/// Gewicht der Belegung (1 + cos θ)/n, Gewicht für den Anstellwinkel (1 − cos θ)/n,
/// θ in der Mitte von n gleichen Teilen. Hier n = 2: cos 45° = 0,7071.
const CHORDWISE: [(f64, f64, f64); 2] = [
    (0.5 * (1.0 - FRAC_1_SQRT_2), 0.5 * (1.0 + FRAC_1_SQRT_2), 0.5 * (1.0 - FRAC_1_SQRT_2)),
    (0.5 * (1.0 + FRAC_1_SQRT_2), 0.5 * (1.0 - FRAC_1_SQRT_2), 0.5 * (1.0 + FRAC_1_SQRT_2)),
];

/// Kleiner eingerollt gilt ein Segel als weggenommen (1 % der Fläche). Setzung.
const FURLED: f64 = 0.1;

/// Was steht: jeder Anteil ist das Längenverhältnis zum vollen Segel, die Fläche
/// geht mit dem Quadrat. Rollen nimmt einen Streifen parallel zum Vorliek weg; vom
/// Dreieck bleibt ein ähnliches Dreieck mit dem Unterliek an der alten Stelle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SailSet {
    /// Groß gerefft: verbliebenes Vorliek, 0 = geborgen
    pub main: f64,
    /// Überlappung der Fock, nur für `RED` der Referenz
    pub overlap: f64,
    /// Fock und Code 0 ausgerollt, 0 = weg
    pub jib: f64,
    pub code0: f64,
}

impl Default for SailSet {
    fn default() -> Self {
        Self { main: 1.0, overlap: 1.0, jib: 1.0, code0: 0.0 }
    }
}

/// RED der Referenz: 2 -> 1 verkleinert die Fock, 1 -> 0,5 refft das Groß
impl From<f64> for SailSet {
    fn from(red: f64) -> Self {
        Self { main: red.min(1.0), overlap: (red - 1.0).max(0.0), ..Self::default() }
    }
}

/// Trimm je Segel: Groß, Fock, Code 0
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SailTrim {
    /// größter Winkel am Unterliek, den die Schot zulässt, rad
    pub sheet: [f64; SAILS],
    /// Öffnung nach Lee vom Unterliek bis zum Kopf, rad
    pub twist: [f64; SAILS],
    /// Wölbung in Sehnenlängen
    pub camber: [f64; SAILS],
}

impl Default for SailTrim {
    fn default() -> Self {
        Self { sheet: [10.0 * DEG, 14.0 * DEG, 14.0 * DEG], twist: [10.0 * DEG; SAILS], camber: [0.10, 0.12, 0.12] }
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
    /// steht das Segel?
    on: [bool; SAILS],
    /// Auftriebsrichtung zur mittleren Anströmung (x, y)
    lift: [f64; 2],
    /// Abwind im selben Segel je Zirkulation, 1/m
    own: [[f64; PER_SAIL]; N_SAIL],
    /// Einfluss der anderen Segel bei ¼ und ¾ Sehne, (x, y) je Zirkulation
    other: [[[[f64; 2]; N_SAIL]; N_SAIL]; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct SailLoads {
    pub load: [Vec6; SAILS],
    pub gamma_rate: SailGamma,
    pub boom_rate: [f64; SAILS],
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
        let strips = s.strips(&SailSet::default());
        let area: f64 = strips.iter().map(|s| s.chord * s.dz).sum();
        let mx: f64 = strips.iter().map(|s| s.chord * s.dz * (s.luff - 0.5 * s.chord)).sum();
        s.mast_x = boat.dynamics.sail_x - mx / area;
        s
    }

    fn standing(&self, set: &SailSet) -> [bool; SAILS] {
        [set.main > FURLED, set.jib > FURLED, set.code0 > FURLED && self.boat.code0.is_some()]
    }

    /// Segelschnitt, Groß und Fock wie die Flächenformeln der Referenz (`Aero::plan`).
    /// Weggenommene Segel haben die Sehne null.
    fn strips(&self, set: &SailSet) -> [Strip; N_SAIL] {
        let (m, j) = (&self.boat.main, &self.boat.jib);
        let rfm = set.main.max(FURLED);
        let lpg = j.lpg.min(j.j) + (j.lpg - j.j).max(0.0) * set.overlap;
        let on = self.standing(set);
        let zero = self.boat.code0.unwrap_or(Code0Data {
            area: 1.0,
            tack_x: self.mast_x + 1.0,
            tack: 0.0,
            head: 1.0,
            mid_girth: 0.5,
        });
        core::array::from_fn(|k| {
            let sail = k / PER_SAIL;
            // ausgerollter Anteil
            let out = [1.0, set.jib, set.code0][sail].max(FURLED);
            let (foot, span) = match sail {
                0 => (j.hbi + m.boom_above_deck, m.p * rfm),
                1 => (j.hbi, j.i * out),
                _ => (zero.tack, (zero.head - zero.tack) * out),
            };
            // Kanten an Kopf und Unterliek um ein Viertel Streifen eingerückt, siehe foil/strips.rs
            let n = PER_SAIL as f64;
            let dz = span / (n + 0.5);
            let i = (k % PER_SAIL) as f64;
            let low = foot + dz * (i + 0.25);
            let s = (i + 0.75) / (n + 0.5);
            // Achterliek des Groß: Dreieck plus Parabel, Fläche ½PE(1 + roach)
            let chord = match sail {
                0 => m.e * rfm * ((1.0 - s) + 3.0 * m.roach * s * (1.0 - s)),
                1 => j.j.max(lpg) * out * (1.0 - s),
                _ => zero.foot() * out * ((1.0 - s) + 3.0 * zero.roach() * s * (1.0 - s)),
            };
            let chord = if on[sail] { chord } else { 0.0 };
            let luff = match sail {
                0 => self.mast_x,
                1 => self.mast_x + j.j * (1.0 - s * out),
                _ => zero.tack_x + (self.mast_x - zero.tack_x) * s * out,
            };
            let bottom = if self.sealed && k == PER_SAIL { 0.0 } else { low };
            Strip { luff, height: low + 0.5 * dz, chord, dz: span / n, edges: [bottom, low + dz], s }
        })
    }

    /// `flow`: Luftgeschwindigkeit gegenüber einem Körperpunkt, Körperachsen
    pub fn rig(
        &self,
        set: impl Into<SailSet>,
        boom: &[f64; SAILS],
        trim: &SailTrim,
        flow: impl Fn(Vec3) -> Vec3,
    ) -> Rig {
        let set = set.into();
        let (strips, on) = (self.strips(&set), self.standing(&set));
        let mean = mean_flow(&strips, &flow);
        let v = (mean.x * mean.x + mean.y * mean.y).sqrt();
        let wake = if v > 1e-9 { Vec3::new(mean.x / v, mean.y / v, 0.0) } else { -Vec3::X };
        let angles = chord_angles(&strips, boom, trim, &flow);
        let own = core::array::from_fn(|i| {
            if !on[i / PER_SAIL] {
                return [0.0; PER_SAIL];
            }
            core::array::from_fn(|j| {
                let e = strips[i - i % PER_SAIL + j].edges;
                let z = strips[i].height;
                horseshoe(0.0, z, e[0], e[1], 0.0) + horseshoe(0.0, z, -e[1], -e[0], 0.0)
            })
        });
        // Wirbelstreifen j an einem Punkt, mit Spiegelbild
        let at_point = |p: Vec3, s: &Strip, q: Vec3| {
            let end = |h: f64| Vec3::new(q.x, q.y, -h);
            let core = 0.5 * s.dz;
            // von oben nach unten durchlaufen: positive Zirkulation dreht um +z
            let a = induced(p, end(s.edges[1]), end(s.edges[0]), wake, core);
            let b = induced(p, end(-s.edges[0]), end(-s.edges[1]), wake, core);
            [a.x + b.x, a.y + b.y]
        };
        let other = [0, 1].map(|kind| {
            core::array::from_fn(|i| {
                core::array::from_fn(|k| {
                    let pair = [i / PER_SAIL, k / PER_SAIL];
                    if pair[0] == pair[1] || !on[pair[0]] || !on[pair[1]] {
                        return [0.0; 2];
                    }
                    let source = |x: f64| on_chord(&strips[k], angles[k], x);
                    let target = |x: f64| on_chord(&strips[i], angles[i], x);
                    if !pair.contains(&2) {
                        return at_point(target([0.25, 0.75][kind]), &strips[k], source(0.25));
                    }
                    let mut v = [0.0; 2];
                    for (x, bound, control) in CHORDWISE {
                        for (y, w, _) in CHORDWISE {
                            let a = at_point(target(x), &strips[k], source(y));
                            let w = w * [bound, control][kind];
                            v = [v[0] + w * a[0], v[1] + w * a[1]];
                        }
                    }
                    v
                })
            })
        });
        Rig { strips, on, lift: [wake.y, -wake.x], own, other }
    }

    /// Lasten um O, Änderung von Zirkulation und Baumwinkel
    pub fn evaluate(
        &self,
        rig: &Rig,
        gamma: &SailGamma,
        boom: &[f64; SAILS],
        trim: &SailTrim,
        flow: impl Fn(Vec3) -> Vec3,
        min_tau: f64,
    ) -> SailLoads {
        let mut out = SailLoads { load: [[0.0; 6]; SAILS], gamma_rate: [0.0; N_SAIL], boom_rate: [0.0; SAILS] };
        let angles = chord_angles(&rig.strips, boom, trim, &flow);
        // Druck quer zur Sehne je Segel und Staudruck mal Fläche
        let mut press = [[0.0; 2]; SAILS];
        for (i, s) in rig.strips.iter().enumerate() {
            let sail = i / PER_SAIL;
            if !rig.on[sail] {
                out.gamma_rate[i] = -gamma[i] / min_tau;
                continue;
            }
            let mine = &gamma[sail * PER_SAIL..(sail + 1) * PER_SAIL];
            let pos = on_chord(s, angles[i], 0.25);
            let w: f64 = rig.own[i].iter().zip(mine).map(|(a, g)| a * g).sum();
            let free = flow(pos);
            let at = |k: usize| {
                let mut v = [free.x - w * rig.lift[0], free.y - w * rig.lift[1]];
                for other in (0..SAILS).filter(|o| *o != sail && rig.on[*o]) {
                    let range = other * PER_SAIL..(other + 1) * PER_SAIL;
                    for (a, g) in rig.other[k][i][range.clone()].iter().zip(&gamma[range]) {
                        v[0] += a[0] * g;
                        v[1] += a[1] * g;
                    }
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
            let (sa, ca) = (sin(angles[i]), cos(angles[i]));
            press[sail][0] += f.x * sa + f.y * ca;
            press[sail][1] += half * speed;
            let mut m = pos.cross(f);
            m.z += half * speed * s.chord * cm;
            out.load[sail] = add6(&out.load[sail], &join(f, m));
        }
        for k in 0..SAILS {
            // Wind drückt den Baum nach Lee, bis die Schot steht. Beim Wechsel der
            // Windseite schwenkt er stetig hinüber.
            let (dir, v) = sail_flow(&rig.strips, k, &flow);
            let mut push = sin(dir - boom[k]) * v.min(1.0);
            // Hängt die Schot durch, folgt er dem Druck im Segel, auch dem Abwind des anderen Segels: Es killt.
            // Ein Beiwert von 4 je rad liegt zwischen dem Profil (2π) und dem ganzen Segel
            let slack = ((trim.sheet[k] - boom[k].abs()) / (2.0 * DEG)).clamp(0.0, 1.0);
            if press[k][1] > 0.0 {
                push += slack * ((press[k][0] / press[k][1] / 4.0).clamp(-0.5, 0.5) * v.min(1.0) - push);
            }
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
        boom: &[f64; SAILS],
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
                rig.other[1][i][j]
            }
        };
        // ohne Code 0 bleibt dessen Block weg, das spart zwei Drittel der Rechnung
        let n = if rig.on[2] { N_SAIL } else { 2 * PER_SAIL };
        gamma[n..].fill(0.0);
        let (mut step, mut before) = (1.0, f64::MAX);
        // Bricht ab, wenn der Fehler sich 25 Schritte lang nicht halbiert
        let (mut goal, mut stuck) = (f64::MAX, 0);
        while stuck < 25 {
            let mut m = [[0.0; N_SAIL]; N_SAIL];
            let mut miss = [0.0; N_SAIL];
            for i in 0..n {
                let s = &rig.strips[i];
                let (mut x, mut y) = (free[i].x, free[i].y);
                for (j, g) in gamma.iter().enumerate().take(n) {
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
                for (j, m) in m[i].iter_mut().enumerate().take(n) {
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
            let d = solve_lead(&m, &miss, n);
            (0..n).for_each(|i| gamma[i] += d[i]);
        }
        None
    }

    /// Ruhelage der Bäume, wenn der Wind von vorn bis achterlich steht
    pub fn boom_rest(&self, set: impl Into<SailSet>, trim: &SailTrim, flow: impl Fn(Vec3) -> Vec3) -> [f64; SAILS] {
        let strips = self.strips(&set.into());
        core::array::from_fn(|k| sail_flow(&strips, k, &flow).0.clamp(-trim.sheet[k], trim.sheet[k]))
    }

    /// Je Streifen Vorliek vor O, Höhe über der Wasserlinie, Sehne, Sehnenwinkel und
    /// Zirkulation
    pub fn shape(
        &self,
        set: impl Into<SailSet>,
        gamma: &SailGamma,
        boom: &[f64; SAILS],
        trim: &SailTrim,
        flow: impl Fn(Vec3) -> Vec3,
    ) -> Vec<[f64; 5]> {
        let strips = self.strips(&set.into());
        let angles = chord_angles(&strips, boom, trim, &flow);
        (0..N_SAIL).map(|i| [strips[i].luff, strips[i].height, strips[i].chord, angles[i], gamma[i]]).collect()
    }

    /// Fläche je Segel
    pub fn areas(&self, set: impl Into<SailSet>) -> [f64; SAILS] {
        let s = self.strips(&set.into());
        [0, 1, 2].map(|k| s[k * PER_SAIL..(k + 1) * PER_SAIL].iter().map(|s| s.chord * s.dz).sum())
    }
}

/// Flächengewichtetes Mittel der ungestörten Anströmung, ohne Fläche die in halber Höhe
fn mean_flow(strips: &[Strip], flow: &impl Fn(Vec3) -> Vec3) -> Vec3 {
    let (mut sum, mut area) = (Vec3::ZERO, 0.0);
    for s in strips {
        sum += flow(Vec3::new(s.luff, 0.0, -s.height)) * (s.chord * s.dz);
        area += s.chord * s.dz;
    }
    if area > 0.0 {
        sum * (1.0 / area)
    } else {
        flow(on_chord(&strips[PER_SAIL / 2], 0.0, 0.0))
    }
}

/// Richtung und Betrag der Anströmung eines Segels
fn sail_flow(strips: &[Strip; N_SAIL], sail: usize, flow: &impl Fn(Vec3) -> Vec3) -> (f64, f64) {
    let own = &strips[sail * PER_SAIL..(sail + 1) * PER_SAIL];
    // ein weggenommenes Segel hat keine Fläche: Anströmung in halber Höhe
    let v = if own[0].chord > 0.0 { mean_flow(own, flow) } else { flow(on_chord(&own[PER_SAIL / 2], 0.0, 0.0)) };
    (atan2(v.y, -v.x), (v.x * v.x + v.y * v.y).sqrt())
}

/// Sehnenwinkel je Streifen: Baum plus Twist. Der Druck öffnet das Achterliek nach
/// Lee; ein killendes Segel (unter 5° Anstellung am Baum) hat keinen Twist.
fn chord_angles(
    strips: &[Strip; N_SAIL],
    boom: &[f64; SAILS],
    trim: &SailTrim,
    flow: &impl Fn(Vec3) -> Vec3,
) -> [f64; N_SAIL] {
    let open: [f64; SAILS] = core::array::from_fn(|k| {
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
    let at = |i: usize, x: f64| {
        let q = on_chord(&rig.strips[i], trim_boom[i], x);
        // in der Ebene quer zum Nachlauf
        q - wake * q.dot(wake)
    };
    let mut drag = 0.0;
    let standing = |i: &usize| rig.on[i / PER_SAIL];
    for i in (0..N_SAIL).filter(standing) {
        for j in (0..N_SAIL).filter(standing) {
            let e = rig.strips[j].edges;
            // Gleiche Verteilung über die Sehne wie im Modell; innerhalb eines Segels
            // eine gerade Traglinie
            let lump = [(0.25, 1.0, 1.0)];
            let (own, spread) = (i / PER_SAIL == j / PER_SAIL, i / PER_SAIL == 2 || j / PER_SAIL == 2);
            // gleicher Wirbelkern wie in `rig`
            let core = if own { 0.0 } else { 0.5 * rig.strips[j].dz };
            let stations: &[(f64, f64, f64)] = if spread && !own { &CHORDWISE } else { &lump };
            for (x, a, _) in stations {
                for (y, b, _) in stations {
                    let p = at(i, *x);
                    let q = if own { p } else { at(j, *y) };
                    for (top, low) in [(e[1], e[0]), (-e[0], -e[1])] {
                        // zwei beidseitig unendliche Wirbel: doppelt so stark wie halbunendliche
                        let line = |h: f64| {
                            let r = p - Vec3::new(q.x, q.y, -h);
                            wake.cross(r) * (1.0 / (2.0 * PI * (r.dot(r) + core * core)))
                        };
                        let w = (line(low) - line(top)).dot(lift);
                        drag -= 0.5 * RHO_AIR * gamma[i] * gamma[j] * a * b * w * rig.strips[i].dz;
                    }
                }
            }
        }
    }
    drag
}
