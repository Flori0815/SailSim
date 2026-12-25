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
    pub freeboard_fwd: f64,
    pub freeboard_aft: f64,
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
    pub cog: [f64; 3],
    pub kxx: f64,
    pub kyy: f64,
    pub kzz: f64,
    pub keel_x: f64,
    pub rudder_x: f64,
}

impl Boat {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }
}
