//! Tiefes Eintauchen: Impuls des mitgerissenen Wassers je Rumpfabschnitt.
//!
//! Strahlung und Beugung (`seakeeping.rs`) gelten für kleine Bewegungen um die
//! Konstruktionswasserlinie. Taucht ein Abschnitt tiefer ein, wird er breiter und reißt mehr
//! Wasser mit; taucht er aus, weniger. Impulsmethode nach von Kármán in der Form von Kapsenberg,
//! "On the slamming of ships", Diss. TU Delft 2018, Gl. 5.6 und 5.9
//! (doi 10.4233/uuid:14eac2bb-63ee-47e4-8218-1ba3830a97b4): f = -D/Dt (a w), a = ½ρπ b² mit der
//! halben Breite b an der wirklichen Wasserlinie. Beim Austauchen entfällt der Impulsterm, dort
//! bleibt nach Messungen nur der Auftrieb (ebenda, 5.10). Hier steht nur der Unterschied zur
//! Konstruktionswasserlinie, deren Zusatzmasse schon im linearen Teil steckt.
//!
//! Beim Einsetzen steigt das Wasser am Rumpf hoch (Wagner), der Impulsterm wächst mit (1+ψ)²; ψ nach
//! Kapsenberg Gl. 5.11, 6.9 bis 6.11, ohne die stehende Bugwelle.
use super::mesh::Mesh;
use crate::math::*;
use crate::units::RHO_WATER;
use core::f64::consts::PI;

const SECTIONS: usize = 24;
/// Höhenstufe der Breitentabelle, m
const STEP: f64 = 0.04;

#[derive(Clone, Debug)]
struct Section {
    x: f64,
    /// Halbe Breite von `low` an in Stufen von `STEP`
    half: Vec<f64>,
    low: f64,
    /// Zusatzmasse je Meter an der Konstruktionswasserlinie, kg/m
    rest: f64,
}

impl Section {
    /// Halbe Breite in der Höhe `h` über der Konstruktionswasserlinie und ihre Steigung
    fn beam(&self, h: f64) -> (f64, f64) {
        let s = (h - self.low) / STEP;
        let n = self.half.len();
        if s <= 0.0 {
            (0.0, 0.0)
        } else if s >= (n - 1) as f64 {
            (self.half[n - 1], 0.0)
        } else {
            let i = s as usize;
            let d = self.half[i + 1] - self.half[i];
            (self.half[i] + (s - i as f64) * d, d / STEP)
        }
    }
}

/// Wasser an einem Abschnitt: Höhe über der Konstruktionswasserlinie an Steuerbord und
/// Backbord, m; Eintauchgeschwindigkeit gegen das Wasser und senkrechte Beschleunigung des
/// Wassers, beide längs der Hochachse des Boots; `gradient`: Zunahme der senkrechten
/// Wassergeschwindigkeit (nach unten positiv) je Meter nach vorn
#[derive(Clone, Copy, Debug, Default)]
pub struct Wet {
    pub height: [f64; 2],
    pub speed: f64,
    pub water_accel: f64,
    pub gradient: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Plunge {
    /// Zusätzliche Zusatzmasse
    pub mass: Mat6,
    /// Kraft ohne den Anteil der eigenen Beschleunigung
    pub load: Vec6,
}

#[derive(Clone, Debug)]
pub struct Sections {
    list: Vec<Section>,
    dx: f64,
    /// ½ρπ mal Minderung durch die endliche Länge
    factor: f64,
}

impl Sections {
    /// Breiten aus dem Rumpfnetz ohne Anhänge. `heave_mass`: Zusatzmasse des Rumpfs beim Tauchen
    /// aus Capytaine; ihr Verhältnis zur Summe der Abschnitte gilt auch für andere Tiefen
    pub fn new(hull: &Mesh, heave_mass: f64) -> Self {
        let range =
            |f: fn(&Vec3) -> f64| hull.verts.iter().map(f).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
        let ((aft, fwd), (top, keel)) = (range(|v| v.x), range(|v| v.z));
        let dx = (fwd - aft) / SECTIONS as f64;
        let list = (0..SECTIONS)
            .map(|i| {
                let x = aft + (i as f64 + 0.5) * dx;
                Self::cut(hull, x, -keel, -top)
            })
            .collect();
        let mut s = Self { list, dx, factor: 0.5 * PI * RHO_WATER };
        let sum: f64 = s.list.iter().map(|c| c.beam(0.0).0.powi(2) * s.factor * dx).sum();
        s.factor *= heave_mass / sum;
        for c in &mut s.list {
            c.rest = s.factor * c.beam(0.0).0.powi(2);
        }
        s
    }

    /// Größte Breite je Höhe im Schnitt bei `x`
    fn cut(hull: &Mesh, x: f64, low: f64, high: f64) -> Section {
        let mut edges = vec![];
        for t in &hull.tris {
            let v = t.map(|i| hull.verts[i]);
            let mut hit = vec![];
            for (a, b) in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] {
                if (a.x - x) * (b.x - x) < 0.0 {
                    let p = a + (b - a) * ((x - a.x) / (b.x - a.x));
                    hit.push((-p.z, p.y.abs()));
                }
            }
            if let [a, b] = hit[..] {
                edges.push((a, b));
            }
        }
        // Über dem Deck bleibt die Breite: Wasser an Deck zählt nicht
        let n = ((high - low) / STEP).ceil() as usize + 1;
        let mut half: Vec<f64> = (0..n)
            .map(|k| {
                let h = low + k as f64 * STEP;
                edges
                    .iter()
                    .filter(|(a, b)| (a.0 - h) * (b.0 - h) <= 0.0 && a.0 != b.0)
                    .map(|(a, b)| a.1 + (b.1 - a.1) * (h - a.0) / (b.0 - a.0))
                    .fold(0.0, f64::max)
            })
            .collect();
        for k in 1..n {
            half[k] = half[k].max(half[k - 1]);
        }
        Section { x, half, low, rest: 0.0 }
    }

    /// Längslage je Abschnitt
    pub fn stations(&self) -> impl Iterator<Item = f64> + '_ {
        self.list.iter().map(|s| s.x)
    }

    /// Halbe Breite des Abschnitts `i` in der Höhe `h`
    pub fn half_beam(&self, i: usize, h: f64) -> f64 {
        self.list[i].beam(h).0
    }

    /// Querabstand, an dem die Wasserhöhe gilt: die Wasserlinie, vor und hinter ihr das Deck
    pub fn reach(&self, i: usize) -> f64 {
        let c = &self.list[i];
        let b = c.beam(0.0).0;
        if b > 0.0 {
            b
        } else {
            0.5 * c.half[c.half.len() - 1]
        }
    }

    /// Verhältnis der räumlichen Zusatzmasse zur Summe der ebenen Abschnitte
    pub fn reduction(&self) -> f64 {
        self.factor / (0.5 * PI * RHO_WATER)
    }

    /// Wasserhöhe am Rumpf beim Einsetzen zur Eintauchung ohne Aufwurf, 1+ψ. `slope`, `ahead`: Zuwachs der
    /// Zusatzmasse je Meter Höhe und je Meter nach hinten
    fn pile_up(&self, slope: f64, ahead: f64, c: &Section, h: [f64; 2]) -> f64 {
        // Die Formel gilt für ebene Schnitte ohne die räumliche Minderung
        let y = RHO_WATER * 0.5 * (c.beam(h[0]).0 + c.beam(h[1]).0) * self.reduction();
        let cube = |x: f64| x * x * x;
        let one = |d: f64| if d > 0.0 { 3.0 / cube(1.75 + y / d) } else { 0.0 };
        1.0 + libm::hypot(one(slope), one(ahead))
    }

    /// `u`: Fahrt längs, `q`: Stampfgeschwindigkeit, Bug hoch positiv
    pub fn plunge(&self, u: f64, q: f64, wet: &[Wet]) -> Plunge {
        let mut out = Plunge::default();
        let (mut force, mut moment, mut along) = (0.0, 0.0, 0.0);
        let extra = |c: &Section, h: [f64; 2]| {
            let (s, p) = (c.beam(h[0]), c.beam(h[1]));
            let b = 0.5 * (s.0 + p.0);
            (self.factor * b * b - c.rest, self.factor * b * (s.1 + p.1))
        };
        let n = self.list.len();
        for (i, (c, w)) in self.list.iter().zip(wet).enumerate() {
            let (a, slope) = extra(c, w.height);
            // Wie sich der Rumpf bei gleicher Wasserhöhe nach vorn ändert
            let (lo, hi) = (i.saturating_sub(1), (i + 1).min(n - 1));
            let ahead = extra(&self.list[hi], w.height).0 - extra(&self.list[lo], w.height).0;
            let ahead = ahead / ((hi - lo) as f64 * self.dx);
            // Zuwachs der Zusatzmasse an der Wasserscheibe, die am Rumpf entlangläuft. Schrumpft
            // sie (Austauchen, Heck), löst sich das Wasser und nimmt den Impuls mit
            let rise = self.pile_up(slope, -ahead, c, w.height);
            let growth = (slope * w.speed - u * ahead).max(0.0) * rise * rise;
            // D/Dt der Geschwindigkeit: Scheibe wandert mit u nach hinten, der Hebel wächst
            let f = (-growth * w.speed - a * (q * u - w.water_accel)) * self.dx;
            force += f;
            // Impuls a w in ungleichförmiger Strömung längs: Kraft -a w ∂V/∂x. Leistet die
            // Welle die Arbeit, ergibt das im Mittel k/ω_e mal die Verlustleistung, wie bei Gerritsma und
            // Beukelman
            along -= a * w.speed * w.gradient * self.dx;
            moment -= f * c.x;
            let m = a * self.dx;
            out.mass[2][2] += m;
            out.mass[2][4] -= m * c.x;
            out.mass[4][2] -= m * c.x;
            out.mass[4][4] += m * c.x * c.x;
        }
        (out.load[0], out.load[2], out.load[4]) = (along, force, moment);
        out
    }
}
