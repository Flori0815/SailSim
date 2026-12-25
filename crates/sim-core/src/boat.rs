//! Bootsdaten, wie sie in `boats/*.toml` stehen. Einheiten: SI, GZ in Grad/m.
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
    pub dynamics: DynamicsData,
    /// Crew auf der hohen Seite; ohne Angabe die Formel der Referenz
    pub crew: Option<CrewData>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewData {
    pub mass: f64,
    /// Hebel nach Luv, m
    pub arm: f64,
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
}

impl Boat {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }
}
