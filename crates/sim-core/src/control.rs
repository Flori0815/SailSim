//! Steuerung. In M1 nur der ideale Rudergänger, das Gieren ist gesperrt.

/// Der ideale Rudergänger hält den Kurs durchs Wasser: er dreht das Boot so, dass
/// Kielrichtung plus Abdrift dem Sollkurs entspricht. Die Referenz misst TWA
/// gegen die Bahn, deshalb muss die Bahn (nicht der Kiel) den Sollkurs halten.
/// Reglerzeitkonstante 5 s, frei gewählt; im Gleichgewicht ist die Gierrate null.
pub fn ideal_helm_yaw_rate(track: f64, course: f64) -> f64 {
    0.2 * wrap(course - track)
}

/// Ruderanlage. Setzungen, für die YD-41 ist nichts bekannt.
pub const MAX_RUDDER: f64 = 35.0 * crate::units::DEG;
pub const MAX_RUDDER_RATE: f64 = 15.0 * crate::units::DEG;
pub const RUDDER_LAG: f64 = 0.2;

/// Großschot in der Hand: Hilft das Ruder nicht mehr und luvt das Boot an, fliegt sie auf, danach holt die Crew sie
/// langsam wieder dicht. Ruderwinkel, ab dem mehr Ruder kaum noch hilft: Setzung nahe am Abriss des Profils
/// (größter Auftrieb bei 17° bis 20°, `foils/naca0020.csv`).
pub const RUDDER_LOST: f64 = 20.0 * crate::units::DEG;
/// Der Baum schwingt in gut einer Sekunde aus, dichtgeholt wird mit der Winsch. Setzungen.
const LET_FLY: f64 = 60.0 * crate::units::DEG;
const HAUL_IN: f64 = 5.0 * crate::units::DEG;
/// Weiter als bis an die Wanten geht der Baum nicht
const MOST_EASED: f64 = 60.0 * crate::units::DEG;

/// Änderung des gefierten Winkels, rad/s. `bearing_away`: Ruderwinkel, mit dem das Boot abfallen soll
/// (positiv nach Lee); `luffed`: So weit steht es zu hoch am Wind
pub fn mainsheet(eased: f64, bearing_away: f64, luffed: f64) -> f64 {
    if bearing_away > RUDDER_LOST && luffed > 0.0 {
        // sanft an der Grenze, sonst springt die Rate im Zeitschritt
        LET_FLY * ((MOST_EASED - eased) / (5.0 * crate::units::DEG)).clamp(0.0, 1.0)
    } else {
        // Solange das Ruder noch halb belastet ist, bleibt sie, wo sie ist
        let calm = ((0.5 * RUDDER_LOST - bearing_away) / (2.0 * crate::units::DEG)).clamp(0.0, 1.0);
        -HAUL_IN * calm * (eased / crate::units::DEG).clamp(0.0, 1.0)
    }
}

/// Autopilot auf Kurs durchs Wasser (Bahn). Verstärkungen sind Setzungen; im
/// Gleichgewicht bestimmt allein das Integral den Ruderwinkel.
const KP: f64 = 1.0;
const KD: f64 = 1.5;
const KI: f64 = 0.1;

/// Kürzeste Winkeldifferenz nach (−π, π]
pub fn wrap(mut e: f64) -> f64 {
    let tau = 2.0 * core::f64::consts::PI;
    e = libm::fmod(e, tau);
    if e > 0.5 * tau {
        e -= tau;
    } else if e <= -0.5 * tau {
        e += tau;
    }
    e
}

/// (Ruderbefehl, Ableitung des Integrals)
pub fn autopilot(track: f64, course: f64, yaw_rate: f64, integral: f64) -> (f64, f64) {
    let e = wrap(course - track);
    let raw = KP * e - KD * yaw_rate + integral;
    // Integral nur nahe am Sollkurs und nicht am Anschlag (Anti-Windup)
    let near = e.abs() < 15.0 * crate::units::DEG && raw.abs() < MAX_RUDDER;
    (raw, if near { KI * e } else { 0.0 })
}
