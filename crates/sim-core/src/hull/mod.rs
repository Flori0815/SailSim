//! Rumpf und Anhänge der Stufe A: dieselben Formeln wie Python-VPP
//! (HydroMod.py, YachtMod.py, Commit siehe validation/reference). Alle Zahlen
//! stammen von dort; die ORC-Abschnitte sind die dort genannten.
pub mod floating;
pub mod form;
pub mod immersion;
pub mod mesh;
pub mod running;

use crate::boat::Boat;
use crate::foil::{Foil, FoilKind};
use crate::interp::Linear;
use crate::tables::OrcTables;
use crate::units::*;
use core::f64::consts::PI;
use libm::{cos, exp, log10, pow, sin};

#[derive(Clone, Debug)]
pub struct Hydro {
    lwl: f64,
    bwl: f64,
    tc: f64,
    volume: f64,
    wetted_area: f64,
    section_area_max: f64,
    mass: f64,
    lvr: f64,
    btr: f64,
    hull_cl_alpha_area: f64,
    hull_span_eff: f64,
    /// Kiel und Ruder rechnen als Streifen (M3): hier dann nur der Rumpf
    pub hull_only: bool,
    /// Hebel der Seitenkraft unter der Wasserlinie (ORC RM4)
    pub side_depth: f64,
    crew_moment: f64,
    pub keel: Foil,
    pub rudder: Foil,
    gz: Linear,
    residuary: crate::tables::ResiduarySurface,
    keel_residuary: Linear,
    /// Welle mit Propeller und Bugstrahltunnel, Widerstandsfläche m²
    propulsion_area: f64,
}

/// Beträge in Luv/Lee-Darstellung: Widerstand > 0 bremst, `side` > 0 zeigt nach
/// Luv, aufrichtende Momente > 0.
#[derive(Clone, Copy, Debug, Default)]
pub struct HydroForces {
    pub froude: f64,
    pub residuary: f64,
    pub hull_friction: f64,
    pub appendage_friction: f64,
    /// Welle, Propeller, Bugstrahltunnel
    pub propulsion: f64,
    /// inklusive Krängungsfaktor
    pub induced: f64,
    /// senkrecht zur gekrängten Mittschiffsebene
    pub side: f64,
    pub rm_gz: f64,
    pub rm_speed: f64,
    pub rm_crew: f64,
    /// Moment der Seitenkraft, krängend (negativ)
    pub rm_side: f64,
}

impl HydroForces {
    pub fn drag(&self) -> f64 {
        self.residuary + self.hull_friction + self.appendage_friction + self.propulsion + self.induced
    }
    pub fn righting(&self) -> f64 {
        self.rm_gz + self.rm_speed + self.rm_crew + self.rm_side
    }
}

impl Hydro {
    pub fn new(b: &Boat, t: &OrcTables) -> Self {
        let h = &b.hull;
        let bmax = 1.4 * h.bwl; // Yacht.bmax
        let area_proj = h.lwl * h.tc * 0.666; // Yacht.area_proj
        Self {
            lwl: h.lwl,
            bwl: h.bwl,
            tc: h.tc,
            volume: h.volume,
            wetted_area: h.wetted_area,
            section_area_max: h.section_area_max,
            mass: h.mass,
            lvr: h.lwl / pow(h.volume, 1.0 / 3.0),
            btr: h.bwl / h.tc,
            hull_cl_alpha_area: area_proj * 2.0 * PI / (1.0 + 0.5 * area_proj / h.tc),
            hull_span_eff: 2.07 * h.tc,
            hull_only: false,
            side_depth: 0.43 * h.draft_max,
            // Yacht._get_RmC: Hebel 0,8·Bmax, Masse 25,8·LWL^1,4262 + 0,7·Bmax·89 kg.
            // ACHTUNG: die Referenz addiert kg·m zu N·m, der Faktor g fehlt dort.
            // Für den Vergleich so übernommen, siehe docs/validierung.md.
            crew_moment: b
                .crew
                .as_ref()
                .map_or(0.8 * bmax * (25.8 * pow(h.lwl, 1.4262) + 0.7 * bmax * 89.0), |c| c.mass * G * c.arm),
            keel: Foil::new(FoilKind::Keel, &b.keel),
            rudder: Foil::new(FoilKind::Rudder, &b.rudder),
            gz: Linear::new(&h.gz_heel_deg, &h.gz_m).expect("GZ-Kurve"),
            residuary: t.residuary.clone(),
            keel_residuary: t.rrk.clone(),
            propulsion_area: b.propulsion_area().iter().sum(),
        }
    }

    /// M3: Kiel und Ruder kommen aus Streifen. Die Seitenkraft des Rumpfs greift
    /// dann in halbem Rumpftiefgang an (Setzung) statt im gemeinsamen Hebel.
    /// Der Restwiderstand des Kiels bleibt hier (Plan 5.5).
    pub fn without_foils(mut self) -> Self {
        self.hull_only = true;
        self.side_depth = 0.5 * self.tc;
        self
    }

    /// Lateralfläche: Rumpf (Projektion der Referenz, 0,666·LWL·Tc) und Anhänge
    pub fn lateral_area(&self) -> f64 {
        self.lwl * self.tc * 0.666 + if self.hull_only { 0.0 } else { self.keel.area + self.rudder.area }
    }

    /// Kräfte bei Fahrt `v` durchs Wasser. `heel` positiv nach Lee, `leeway`
    /// positiv = Drift nach Lee. `leeway_foil` ist der Anströmwinkel in der Tiefe
    /// der Seitenkraft; stationär gleich `leeway`, beim Rollen verschieden.
    /// `tws` in m/s für die Oberflächenkorrektur der Spannweite, `None` ohne.
    pub fn forces(&self, v: f64, heel: f64, leeway: f64, leeway_foil: f64, tws: Option<f64>) -> HydroForces {
        let v = v.max(0.0);
        let phi = heel.abs();
        let phi_deg = phi / DEG;
        let q = 0.5 * RHO_WATER * v * v;
        let froude = v / (G * self.lwl).sqrt();

        // Seitenkraft je Träger, HydroMod._get_Ri
        let hull_side = q * self.hull_cl_alpha_area * leeway;
        let share = if self.hull_only { 0.0 } else { 1.0 };
        let foils = [&self.keel, &self.rudder];
        let foil_side = foils.map(|f| q * f.cl_alpha_area * f.heel_factor(phi) * leeway_foil * share);
        let side = hull_side + foil_side[0] + foil_side[1];

        // Restwiderstand, _get_Rr
        let mut residuary = self.residuary.eval(froude, self.lvr, self.btr) * self.mass * G * 1e-3;
        let cr_keel = self.keel_residuary.eval(froude.min(0.6));
        residuary += cr_keel * self.keel.volume * RHO_WATER * G * 1e-3;
        if phi_deg >= 30.0 {
            // eingetauchte Seite
            residuary *= 1.0 + 0.0004 * (phi_deg - 30.0) * (phi_deg - 30.0);
        }

        // Reibung: Rumpf ORC 6.1.1, Formfaktor 1,05; Anhänge ORC 6.1.2
        let hull_friction = q * self.wetted_area * cf_hughes(v, 0.85 * self.lwl) * 1.05;
        // Kielflügel haben keine eigenen Streifen, ihre Reibung bleibt immer hier
        let wing_friction: f64 = foils
            .iter()
            .filter_map(|f| f.wings.map(|w| 2.0 * w.span * w.chord * cf_foil(v, w.chord) * f.form))
            .sum::<f64>()
            * q;
        let appendage_friction =
            (0..2).map(|i| share * q * foil_drag_area(foils[i], v, q, foil_side[i])).sum::<f64>() + wing_friction;

        // induzierter Widerstand, ORC 6.5
        let mut induced = 0.0;
        if q > 0.0 {
            let mult = self.span_multiplier(froude, tws);
            let spans = [self.hull_span_eff, self.keel.span_eff * mult, self.rudder.span_eff * mult];
            for (s, t) in [hull_side, foil_side[0], foil_side[1]].iter().zip(spans) {
                induced += s * s / (q * PI * t * t);
            }
        }
        // Krängungsfaktor, _di_factor (ORC Bild 6.10)
        let ratio = (residuary + hull_friction + appendage_friction) / side.abs().max(1e-6);
        let k = (1.0 - phi_deg / 16.0).max(0.0);
        let fade = 0.5 * (1.0 + cos(PI * ((ratio - 0.2) / 0.2).clamp(0.0, 1.0)));
        induced *= 1.0 + 0.56 * k * k * fade;

        // Momente; GZ und Fahrtanteil sind ungerade Funktionen der Krängung
        let sgn = if heel < 0.0 { -1.0 } else { 1.0 };
        let slr = (v / REF_KNOT) / (self.lwl / FOOT).sqrt();
        // ORC 2026 Gl. 4.32
        let rm_speed = 5.955e-5 / 3.0
            * self.mass
            * G
            * self.lwl
            * (1.0 - 6.25 * self.bwl / self.section_area_max.sqrt() - 2.1)
            * slr
            * heel
            / DEG;
        // Crew geht erst zwischen 2,5° und 7,5° Krängung nach Luv
        let heel_deg = heel / DEG;
        let ramp = if heel_deg <= 7.5 { 0.5 * (1.0 - cos((heel_deg - 2.5).max(0.0) / 5.0 * PI)) } else { 1.0 };

        HydroForces {
            froude,
            residuary,
            hull_friction,
            appendage_friction,
            propulsion: q * self.propulsion_area,
            induced,
            side,
            rm_gz: sgn * self.gz.eval(phi_deg) * self.mass * G,
            rm_speed,
            rm_crew: self.crew_moment * cos(phi) * ramp,
            rm_side: -side * self.side_depth,
        }
    }

    /// Freie Oberfläche an der Kielwurzel mal `funsteady`, _span_multiplier
    /// (ORC 6.5.1, Gl. 6.39–6.48). Die Regression rechnet in Knoten.
    fn span_multiplier(&self, froude: f64, tws: Option<f64>) -> f64 {
        let Some(tws) = tws else { return 1.0 };
        let kn = tws / REF_KNOT;
        let hdyn = -0.087641 * self.lwl * froude * exp(-0.417 * self.lvr);
        let ew = kn * (1.0 - 0.8375 * pow(1.174, -0.00248 * pow(kn, 3.5)));
        let hw = 0.25 * kn * (2.0 * ew / (RHO_WATER * G)).sqrt();
        let mut beff = 0.0;
        for dist in [self.tc + hdyn + 0.5 * hw, self.tc + hdyn - 0.5 * hw] {
            let r = (2.0 * dist / (0.15 * self.lwl)).clamp(0.0, 0.5);
            beff += 0.5 * (0.5 + 0.5 * sin(PI * r));
        }
        let d = (kn - 10.0) / (self.volume + 3.0);
        beff * (1.0 - d * d / 200.0).max(0.9)
    }
}

fn reynolds(v: f64, l: f64) -> f64 {
    v * l / (MU_WATER / RHO_WATER)
}

/// Hughes-Linie, HydroMod._cf
fn cf_hughes(v: f64, l: f64) -> f64 {
    let d = log10(reynolds(v, l).max(1e4)) - 2.03;
    0.066 / (d * d)
}

/// Reibungslinie der Anhänge, HydroMod._cf_app (ORC 6.3)
fn cf_foil(v: f64, l: f64) -> f64 {
    let r = log10(reynolds(v, l).max(1e5));
    0.0000853 * r * r * r * r - 0.0025252 * r * r * r + 0.0278513 * r * r - 0.1363492 * r + 0.2539752
}

/// Widerstandsfläche eines Anhangs, HydroMod._app_cd_area (ORC 6.1.2, 6.7)
fn foil_drag_area(f: &Foil, v: f64, q: f64, side: f64) -> f64 {
    let cl = if q > 0.0 { (side.abs() / (q * f.area)).min(0.5) } else { 0.0 };
    let dcd = 0.0016 * cl + 0.0032 * cl * cl;
    let strip = 2.0 * f.area / 5.0;
    f.chords.iter().map(|&c| strip * (cf_foil(v, c) * f.form + dcd)).sum()
}
