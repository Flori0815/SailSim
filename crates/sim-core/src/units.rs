//! Umrechnung an der Ein-/Ausgabe und physikalische Konstanten.
pub const DEG: f64 = core::f64::consts::PI / 180.0;
/// Internationaler Knoten: 1852 m/h.
pub const KNOT: f64 = 1852.0 / 3600.0;
/// Knoten der Referenz (Python-VPP, `UtilsMod.KNOTS_TO_MPS`), 0,009 % kleiner.
/// Nur für den Vergleich und in den Regressionen, die damit programmiert sind.
pub const REF_KNOT: f64 = 0.5144;
/// Fuß in Meter (Definition).
pub const FOOT: f64 = 0.3048;

// Stoffwerte wie in der Referenz: HydroMod.__init__, AeroMod.__init__
pub const G: f64 = 9.81;
pub const RHO_WATER: f64 = 1025.0;
pub const MU_WATER: f64 = 0.00119;
pub const RHO_AIR: f64 = 1.225;
pub const MU_AIR: f64 = 1.81e-5;
