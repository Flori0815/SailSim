//! Bootsdaten, wie sie in `boats/*.toml` stehen. Einheiten: SI, GZ in Grad/m.
use crate::units::DEG;
use libm::sin;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boat {
    pub name: String,
    pub hull: HullData,
    pub keel: FoilData,
    pub rudder: FoilData,
    pub main: MainData,
    pub jib: JibData,
    pub code0: Option<Code0Data>,
    pub dynamics: DynamicsData,
    /// Crew auf der hohen Seite; ohne Angabe die Formel der Referenz
    pub crew: Option<CrewData>,
    /// Ohne Angabe kein Widerstand, wie in der Referenz
    pub propeller: Option<PropellerData>,
    pub bow_thruster: Option<ThrusterData>,
}

/// Propeller auf freiliegender Welle, Maße nach ORC VPP Documentation 2025, Bild 6.3
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropellerData {
    pub kind: PropellerKind,
    pub blades: u8,
    /// PRD
    pub diameter: f64,
    /// PHD, PHL
    pub hub_diameter: f64,
    pub hub_length: f64,
    /// PSD, ESL; PSA in Grad gegen den Rumpf
    pub shaft_diameter: f64,
    pub shaft_length: f64,
    pub shaft_angle_deg: f64,
    /// Wellenbock: Dicke ST1, Nabenlänge ST2, Nabendurchmesser ST4, Höhe ST5
    pub strut_thickness: f64,
    pub strut_hub_length: f64,
    pub strut_hub_diameter: f64,
    pub strut_height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PropellerKind {
    /// Faltpropeller
    Folding,
    /// Drehflügelpropeller, Blätter in Segelstellung
    Feathering,
    /// Festpropeller, blockiert
    Solid,
}

impl PropellerData {
    /// PIPA in m², ORC VPP Documentation 2025, Gl. 6.17 bis 6.23
    pub fn pipa(&self) -> f64 {
        let s = sin(self.shaft_angle_deg * DEG);
        let bare = self.shaft_length - self.strut_hub_length - self.hub_length;
        let shaft = self.shaft_diameter * bare + self.strut_hub_diameter * (self.strut_hub_length + self.hub_length);
        let strut = 0.03 * self.strut_thickness * (self.strut_height - 0.5 * self.strut_hub_diameter);
        let hub = |limit: f64| {
            let d = 0.9 * self.hub_diameter.min(limit * self.shaft_diameter);
            d * d * [0.65, 0.70, 0.754][(self.blades.clamp(2, 4) - 2) as usize]
        };
        let propeller = match self.kind {
            PropellerKind::Folding => hub(3.5),
            PropellerKind::Feathering => hub(4.0),
            PropellerKind::Solid => {
                self.diameter * self.diameter * [0.10, 0.12, 0.144][(self.blades.clamp(2, 4) - 2) as usize]
            }
        };
        let near = if self.shaft_length < self.diameter { 0.5 } else { 1.0 };
        ((0.04 + s * s * s) * shaft + strut + propeller) * near
    }
}

/// Querstrahlanlage im Bug, offener Tunnel
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThrusterData {
    pub diameter: f64,
    /// Widerstand beider Öffnungen, bezogen auf den Tunnelquerschnitt
    pub drag: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewData {
    pub mass: f64,
    /// Hebel nach Luv, m
    pub arm: f64,
    /// Lage längs, m vor O. Ohne Crew an Deck schwimmt das Boot trimmfrei
    #[serde(default)]
    pub x: f64,
}

/// Waagerechte Flügel an der Kielspitze
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WingData {
    /// Spannweite beider Flügel zusammen, m
    pub span: f64,
    pub chord: f64,
    /// effektive durch geometrische Kielspannweite, siehe tools/wing_keel.py
    pub span_factor: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullData {
    pub lwl: f64,
    /// Rumpf ohne Anhänge
    pub volume: f64,
    pub bwl: f64,
    pub tc: f64,
    pub wetted_area: f64,
    pub draft_max: f64,
    pub section_area_max: f64,
    pub mass: f64,
    pub loa: f64,
    pub boa: f64,
    /// Spant über Wasser: 1 = gerade, größer = bauchiger direkt über der Wasserlinie
    pub topside_exp: f64,
    /// Decksbreite am Spiegel, m; 0 = spitzes Heck
    pub transom_beam: f64,
    pub freeboard_fwd: f64,
    pub freeboard_aft: f64,
    /// Längslage des Verdrängungsschwerpunkts, m vor O
    pub lcb: f64,
    /// metazentrische Höhe, bestimmt den Schwerpunkt über das Rumpfnetz
    pub gm: f64,
    /// GZ-Kurve, nur Stufe A (M1) und Vergleich
    pub gz_heel_deg: Vec<f64>,
    pub gz_m: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoilData {
    pub chord_root: f64,
    pub chord_tip: f64,
    pub span: f64,
    pub thickness_ratio: f64,
    /// Mitte der Spitze hinter der Mitte der Wurzel, m
    #[serde(default)]
    pub sweep: f64,
    /// Verdrängung, m³; ohne Angabe die Formel der Referenz
    pub volume: Option<f64>,
    pub wings: Option<WingData>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MainData {
    pub p: f64,
    pub e: f64,
    pub roach: f64,
    pub boom_above_deck: f64,
    /// Bindereffs: verbliebenes Vorliek als Anteil von P
    #[serde(default)]
    pub reefs: Vec<f64>,
}

/// Fliegend gesetzter Code 0 am Bugspriet
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Code0Data {
    pub area: f64,
    /// Hals vor O, Hals und Kopf über der Wasserlinie, m
    pub tack_x: f64,
    pub tack: f64,
    pub head: f64,
    /// Breite auf halber Höhe zu Unterliek
    pub mid_girth: f64,
}

impl Code0Data {
    /// Parabel auf dem Dreieck wie beim Groß: Breite auf halber Höhe ½ + ¾·roach
    pub fn roach(&self) -> f64 {
        (self.mid_girth - 0.5) / 0.75
    }
    pub fn foot(&self) -> f64 {
        self.area / (0.5 * (self.head - self.tack) * (1.0 + self.roach()))
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JibData {
    pub i: f64,
    pub j: f64,
    pub lpg: f64,
    /// Höhe der I-Basis über der Wasserlinie
    pub hbi: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DynamicsData {
    /// nur Stufe A; mit Rumpfnetz folgt der Schwerpunkt aus GM und Trimm null
    pub cog: [f64; 3],
    pub kxx: f64,
    pub kyy: f64,
    pub kzz: f64,
    /// Dämpfungsgrad Tauchen und Stampfen (Wellenabstrahlung, konstant linear)
    pub heave_damping: f64,
    pub pitch_damping: f64,
    pub keel_x: f64,
    pub rudder_x: f64,
    /// Angriffspunkt der Segelkräfte vor O, m; ab M3 wirksam
    pub sail_x: f64,
    /// Froude-Zahl, dann Höhe der eigenen Heckwelle am Ruder über Ruhewasser in m bei 0°, 15°, 30° und 45°
    /// Krängung (`tools/own_wave.py`)
    #[serde(default)]
    pub stern_wave: Vec<[f64; 5]>,
}

impl DynamicsData {
    /// Höhe der Heckwelle am Ruder, Krängung in rad. Dazwischen linear, unter der ersten Fahrt gegen null, über den
    /// letzten Werten konstant
    pub fn stern_wave(&self, froude: f64, heel: f64) -> f64 {
        let h = (heel.abs() / (15.0 * DEG)).min(3.0);
        let i = (h as usize).min(2);
        let mut low = [0.0; 2];
        for row in &self.stern_wave {
            let high = [row[0], row[1 + i] + (h - i as f64) * (row[2 + i] - row[1 + i])];
            if froude < high[0] {
                return low[1] + (high[1] - low[1]) * (froude - low[0]).max(0.0) / (high[0] - low[0]);
            }
            low = high;
        }
        low[1]
    }
}

impl Boat {
    /// Widerstandsfläche (Beiwert mal Fläche) von Welle mit Propeller und von Bugstrahltunnel, m²
    pub fn propulsion_area(&self) -> [f64; 2] {
        [
            // ORC Gl. 6.16
            self.propeller.map_or(0.0, |p| 0.81 * p.pipa()),
            self.bow_thruster.map_or(0.0, |t| t.drag * 0.25 * core::f64::consts::PI * t.diameter * t.diameter),
        ]
    }

    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }
}
