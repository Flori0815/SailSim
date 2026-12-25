//! Parametrischer Rumpf aus Hauptmaßen, dazu Kiel und Ruder als Volumenkörper.
//!
//! Annahmen, alle vor dem GZ-Vergleich festgelegt:
//! - Spant unter Wasser: Superellipse, Exponent aus der Hauptspantfläche
//! - Wasserlinie und Tiefgang über die Länge: 1−|u|^a und 1−|u|^c;
//!   a und c folgen aus Volumen und benetzter Fläche
//! - über Wasser: gerade (`topside_exp` = 1) vom Wasserlinien- zum Deckspunkt (BOA, LOA, Freibord),
//!   Deck mit demselben Umriss wie die Wasserlinie, achtern auf Spiegelbreite
//! - Lage des Hauptspants aus dem Verdrängungsschwerpunkt (LCB)
use super::mesh::Mesh;
use crate::boat::{Boat, FoilData, HullData};
use crate::math::Vec3;
use core::f64::consts::PI;
use libm::{cos, pow, sin};

/// Netzfeinheit: Abschnitte je Schiffshälfte in Längsrichtung, Segmente je
/// Spanthälfte unter und über Wasser
#[derive(Clone, Copy, Debug)]
pub struct Resolution {
    pub half_length: usize,
    pub below: usize,
    pub above: usize,
}

impl Default for Resolution {
    fn default() -> Self {
        Self { half_length: 14, below: 8, above: 4 }
    }
}

#[derive(Clone, Debug)]
pub struct HullForm {
    /// Exponent der Superellipse im Spant
    pub section_exp: f64,
    /// Exponent der Wasserlinie
    pub waterline_exp: f64,
    /// Exponent des Tiefgangsverlaufs
    pub draft_exp: f64,
    /// Längslage des Hauptspants, m vor O
    pub x_mid: f64,
    pub hull: Mesh,
}

impl HullForm {
    pub fn fit(d: &HullData, res: Resolution) -> Result<Self, String> {
        // Alle Zielgrößen werden am Netz selbst erfüllt, nicht an der glatten
        // Form: so verfälscht die Diskretisierung weder Volumen noch Fläche.
        let half_target = d.section_area_max / (d.bwl * d.tc);
        let section_exp = root(1.0, 20.0, |p| section_coefficient(p, res.below) - half_target)
            .ok_or_else(|| format!("Völligkeit des Hauptspants {half_target:.3} nicht darstellbar"))?;

        let mut f = Self { section_exp, waterline_exp: 2.0, draft_exp: 2.0, x_mid: 0.0, hull: Mesh::default() };
        // Volumen legt c bei gegebenem a fest, die benetzte Fläche dann a
        let draft_for = |f: &Self, a: f64| root(0.2, 40.0, |c| f.with(d, res, a, c, 0.0).below_water().0 - d.volume);
        let area_err = |a: f64| match draft_for(&f, a) {
            Some(c) => f.with(d, res, a, c, 0.0).below_water().1 - d.wetted_area,
            // zu schlanke Wasserlinie: Volumen unerreichbar, Fläche also zu klein
            None => -d.wetted_area,
        };
        let a = root(0.5, 20.0, area_err).ok_or("Volumen und benetzte Fläche passen zu keiner Form dieser Familie")?;
        let c = draft_for(&f, a).ok_or("Volumen nicht erreichbar")?;
        f = f.with(d, res, a, c, 0.0);
        // Beide Hälften werden linear gestreckt, der LCB hängt also fast linear vom
        // Hauptspant ab: Sekantenverfahren
        let lcb = |x: f64| f.with(d, res, a, c, x).below_water().2 - d.lcb;
        let (mut x0, mut x1) = (0.0, 0.01 * d.lwl);
        let (mut e0, mut e1) = (lcb(x0), lcb(x1));
        for _ in 0..20 {
            if e1.abs() < 1e-9 || e1 == e0 {
                break;
            }
            let x2 = x1 - e1 * (x1 - x0) / (e1 - e0);
            (x0, e0) = (x1, e1);
            (x1, e1) = (x2, lcb(x2));
        }
        f = f.with(d, res, a, c, x1);
        Ok(f)
    }

    fn with(&self, d: &HullData, res: Resolution, a: f64, c: f64, x_mid: f64) -> Self {
        let mut m = Mesh::default();
        let n = 2 * res.half_length;
        let rows = res.below + res.above + 1;
        for i in 0..=n {
            // Kosinusteilung in jeder Hälfte: dicht an Bug und Heck
            let k = i as f64 / res.half_length as f64 - 1.0;
            let u = sin(0.5 * PI * k);
            let stretch = |len: f64| x_mid + u * (0.5 * len - if u > 0.0 { x_mid } else { -x_mid });
            let (xw, xd) = (stretch(d.lwl), stretch(d.loa));
            let taper = if i == 0 || i == n { 0.0 } else { 1.0 - pow(u.abs(), a) };
            let depth = if i == 0 || i == n { 0.0 } else { d.tc * (1.0 - pow(u.abs(), c)) };
            // Deck achtern: Umriss läuft auf die Spiegelbreite statt auf null zu
            let tb = if u < 0.0 { d.transom_beam } else { 0.0 };
            let deck = tb + (d.boa - tb) * taper;
            for j in 0..=res.below {
                let (y, z) = section_point(self.section_exp, j, res.below);
                m.vertex(Vec3::new(xw, 0.5 * d.bwl * taper * y, depth * z));
            }
            let fb = d.freeboard_aft + (d.freeboard_fwd - d.freeboard_aft) * 0.5 * (1.0 + u);
            for j in 1..=res.above {
                let s = j as f64 / res.above as f64;
                let e = 1.0 - pow(1.0 - s, d.topside_exp);
                let y = 0.5 * (taper * d.bwl * (1.0 - e) + deck * e);
                m.vertex(Vec3::new(xw + (xd - xw) * s, y, -fb * s));
            }
            // Mitte Deck, schließt das Netz
            m.vertex(Vec3::new(xd, 0.0, -fb));
        }
        let stride = rows + 1;
        for i in 0..n {
            for j in 0..rows {
                let at = |i: usize, j: usize| i * stride + j;
                m.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            }
        }
        // Spiegel, falls das Heck nicht spitz ist
        for j in res.below..rows - 1 {
            m.tri(rows, j, j + 1);
        }
        m.mirror();
        Self { section_exp: self.section_exp, waterline_exp: a, draft_exp: c, x_mid, hull: m }
    }

    /// (Volumen, benetzte Fläche, LCB) bis zur Konstruktionswasserlinie
    pub fn below_water(&self) -> (f64, f64, f64) {
        use crate::{env::FlatWater, math::Quat, units::*};
        let p = self.hull.pressure(Vec3::ZERO, Quat::default(), &FlatWater, 0.0);
        let f = -p.load[2];
        (f / (RHO_WATER * G), p.wetted_area, p.load[4] / f)
    }

    /// Tiefgang des Rumpfs an der Längsposition x
    pub fn draft_at(&self, d: &HullData, x: f64) -> f64 {
        let r = x - self.x_mid;
        let half = 0.5 * d.lwl - if r > 0.0 { self.x_mid } else { -self.x_mid };
        d.tc * (1.0 - pow((r.abs() / half).min(1.0), self.draft_exp))
    }

    /// Rumpf mit Kiel und Ruder
    pub fn with_appendages(&self, b: &Boat) -> Mesh {
        let mut m = self.hull.clone();
        for (foil, x) in [(&b.keel, b.dynamics.keel_x), (&b.rudder, b.dynamics.rudder_x)] {
            m.append(&foil_mesh(foil, x, self.draft_at(&b.hull, x)));
        }
        m
    }
}

/// Punkt j von n auf der Einheits-Superellipse, j = 0 am Kiel, j = n in der Wasserlinie
fn section_point(p: f64, j: usize, n: usize) -> (f64, f64) {
    if j == 0 {
        return (0.0, 1.0);
    }
    if j == n {
        return (1.0, 0.0);
    }
    let t = 0.5 * PI * j as f64 / n as f64;
    (pow(sin(t), 2.0 / p), pow(cos(t), 2.0 / p))
}

/// Völligkeit des Spantpolygons
fn section_coefficient(p: f64, n: usize) -> f64 {
    (0..n)
        .map(|j| {
            let ((y0, z0), (y1, z1)) = (section_point(p, j, n), section_point(p, j + 1, n));
            0.5 * (y0 + y1) * (z0 - z1)
        })
        .sum()
}

/// Trapezflügel mit Parabelprofil. Dessen Fläche ist 2/3·Dicke·Sehne, das
/// entspricht dem Faktor 0,666 in YachtMod.Keel.
fn foil_mesh(f: &FoilData, x: f64, root_z: f64) -> Mesh {
    const NC: usize = 6;
    const NS: usize = 4;
    // Polygon statt Parabel: Fläche um 1−1/n² kleiner, über die Dicke ausgeglichen
    let fix = 1.0 / (1.0 - 1.0 / (NC * NC) as f64);
    let mut m = Mesh::default();
    for i in 0..=NS {
        let s = i as f64 / NS as f64;
        let chord = f.chord_root + (f.chord_tip - f.chord_root) * s;
        for j in 0..=NC {
            let c = j as f64 / NC as f64;
            let y = 2.0 * f.thickness_ratio * chord * c * (1.0 - c) * fix;
            m.vertex(Vec3::new(x + chord * (0.5 - c) - f.sweep * (s - 0.5), y, root_z + f.span * s));
        }
    }
    let at = |i: usize, j: usize| i * (NC + 1) + j;
    for i in 0..NS {
        for j in 0..NC {
            m.quad(at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j));
        }
    }
    // Deckel an Wurzel und Spitze bis zur Mittschiffsebene
    for j in 1..NC {
        m.tri(at(0, 0), at(0, j + 1), at(0, j));
        m.tri(at(NS, 0), at(NS, j), at(NS, j + 1));
    }
    m.mirror();
    m
}

/// Nullstelle einer monotonen Funktion durch Halbierung
fn root(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> Option<f64> {
    let (flo, fhi) = (f(lo), f(hi));
    if flo * fhi > 0.0 {
        return None;
    }
    for _ in 0..45 {
        let mid = 0.5 * (lo + hi);
        if f(mid) * flo > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}
