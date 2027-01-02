//! Lage in Fahrt: Das Wellensystem am Rumpf lässt ihn absacken, ab Fn 0,35 vor allem am Heck.
//!
//! Gemessen ohne Segelmoment, Krängung und Abdrift an Sysser 85 (LWL 2,000 m, frei in Tauchen und Nicken):
//! Kleijweg, wiedergegeben in "A Bare Hull Upright Trimmed Resistance Prediction for High Performance Sailing
//! Yachts", MSc TU Delft, Tabelle 8.3 (uuid:b89cddac-c130-429c-9b24-b71e453a1061).
//! Sysser 85 ist breit und leicht (∇^⅓/LWL 0,13, Obrigado 0,20). Ein schwererer Rumpf macht höhere Wellen und
//! sackt eher mehr ab: Die Werte sind für die Obrigado eine vorsichtige Annahme, keine Messung.
use super::floating::Floating;
use crate::math::Vec3;
use crate::units::DEG;

/// Froude-Zahl, Nicken in Grad (positiv = Bug hoch), Absenkung des Schwerpunkts / LWL (positiv = tiefer)
pub const SYSSER_85: [(f64, f64, f64); 6] = [
    (0.25, -0.08, 0.0010),
    (0.35, -0.02, 0.00255),
    (0.45, 0.85, 0.00445),
    (0.55, 1.73, 0.0040),
    (0.65, 2.31, 0.0019),
    (0.75, 2.38, -0.000375),
];

/// Krängungen der Tabelle: 0° bis 60° in Schritten von 10°
const HEELS: usize = 7;
const STEP: f64 = 10.0 * DEG;

/// Kraft nach unten (N) und Momente um O: krängend (gegen den aufrichtenden Hebel) und um die waagerechte
/// Querachse (positiv = Bug hoch), in N·m
pub type Load = [f64; 3];

/// Last, die das Boot aus der Ruhelage in die gemessene Lage bringt, je Froude-Zahl und Krängung.
/// Gekrängt gilt dieselbe Lage wie aufrecht (Annahme, gemessen ist nur aufrecht). Der aufrichtende Hebel bleibt
/// der in Ruhe: Mit dem Rumpf sinkt auch das Wasser an ihm, das Boot wird vom Absacken nicht steifer.
#[derive(Clone, Copy, Debug)]
pub struct Running([(f64, [Load; HEELS]); 6]);

impl Running {
    pub fn new(f: &Floating, lwl: f64) -> Option<Self> {
        let mut table = SYSSER_85.map(|(fr, ..)| (fr, [[0.0; 3]; HEELS]));
        for h in 0..HEELS {
            let heel = h as f64 * STEP;
            let rest = f.float_at(heel)?;
            let (_, held) = f.righting(rest.sinkage, heel, rest.trim);
            for (row, (_, pitch, sink)) in table.iter_mut().zip(SYSSER_85) {
                let pitch = pitch * DEG;
                let z = rest.sinkage + sink * lwl + f.cog.x * pitch;
                let (force, m) = f.righting(z, heel, rest.trim + pitch);
                let cog = f.arm(heel, rest.trim + pitch);
                // um den Schwerpunkt bleibt genau das Moment der Ruhelage, umgerechnet auf O
                let about_o = held - m - cog.cross(Vec3::Z * force);
                row.1[h] = [-force, about_o.x, about_o.y];
            }
        }
        Some(Self(table))
    }

    /// Dazwischen linear, unter der ersten Messung gegen null, über der letzten konstant
    pub fn load(&self, froude: f64, heel: f64) -> Load {
        let h = (heel.abs() / STEP).min((HEELS - 1) as f64);
        let i = (h as usize).min(HEELS - 2);
        let mix = |a: Load, b: Load, t: f64| [0, 1, 2].map(|k| a[k] + t * (b[k] - a[k]));
        let at = |row: &[Load; HEELS]| mix(row[i], row[i + 1], h - i as f64);
        let mut low = (0.0, [0.0; 3]);
        for (fr, row) in &self.0 {
            let high = (*fr, at(row));
            if froude < high.0 {
                return mix(low.1, high.1, (froude - low.0).max(0.0) / (high.0 - low.0));
            }
            low = high;
        }
        low.1
    }
}
