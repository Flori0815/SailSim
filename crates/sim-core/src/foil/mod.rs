//! Kiel und Ruder als Ganzes, wie in der Referenz (YachtMod.py, `Appendage`).
//! Traglinie mit Streifen folgt in M3.
pub mod polar;
pub mod strips;

use crate::boat::{FoilData, WingData};
use crate::units::DEG;
use core::f64::consts::PI;
use libm::cos;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoilKind {
    Keel,
    Rudder,
}

#[derive(Clone, Debug)]
pub struct Foil {
    pub kind: FoilKind,
    /// Sehnen in der Mitte der fünf Reibungsstreifen (HydroMod._app_cd_area)
    pub chords: [f64; 5],
    pub area: f64,
    pub volume: f64,
    /// Auftriebsanstieg mal Fläche, 1/rad · m²
    pub cl_alpha_area: f64,
    /// effektive Spannweite
    pub span_eff: f64,
    /// Formfaktor der Reibung
    pub form: f64,
    pub wings: Option<WingData>,
}

impl Foil {
    pub fn new(kind: FoilKind, d: &FoilData) -> Self {
        let chord = 0.5 * (d.chord_root + d.chord_tip);
        let area = chord * d.span;
        // Seitenverhältnis verdoppelt durch Spiegelung am Rumpf; Traglinie
        // Flügel verlängern die wirksame Spannweite
        let span = d.span * d.wings.map_or(1.0, |w| w.span_factor);
        let ar = 2.0 * span * span / area;
        // Volumen, falls nicht angegeben: YachtMod.Keel / Rudder. Der Ausdruck ist dimensionsmäßig nicht
        // stimmig (Dicke fehlt), wird aber für den Vergleich so übernommen.
        let formula = 0.666
            * chord
            * d.span
            * match kind {
                FoilKind::Keel => 1.2,
                FoilKind::Rudder => 1.1,
            };
        // HydroMod._app_cd_area, ORC 6.4: Dickenverhältnis auf 0,18 begrenzt
        let tc = d.thickness_ratio.min(0.18);
        Self {
            kind,
            chords: core::array::from_fn(|i| d.chord_root + (d.chord_tip - d.chord_root) * (i as f64 + 0.5) / 5.0),
            area,
            volume: d.volume.unwrap_or(formula),
            cl_alpha_area: 2.0 * PI * ar / (ar + 2.0) * area,
            span_eff: 1.8 * span, // Appendage.teff
            form: 1.0 + 1.75 * tc + 30.0 * tc * tc * tc * tc,
            wings: d.wings,
        }
    }

    /// Anteil der Auftriebsfläche bei Krängung: das Ruder trägt aufrecht nichts
    /// und ab 30° doppelt (YachtMod.Rudder._Ksff, dort: ORC seit 2018).
    pub fn heel_factor(&self, heel: f64) -> f64 {
        match self.kind {
            FoilKind::Keel => 1.0,
            FoilKind::Rudder if heel <= 30.0 * DEG => 1.0 - cos(heel / (30.0 * DEG) * PI),
            FoilKind::Rudder => 2.0,
        }
    }
}
