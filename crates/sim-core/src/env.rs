//! Umgebung: Wasseroberfläche und Wind. Seegang (M7) kommt nur hier dazu.
use crate::math::Vec3;
use libm::{cos, log, sin};

pub trait WaterSurface {
    /// Höhe der Oberfläche über Ruhewasser, m (positiv nach oben)
    fn elevation(&self, x: f64, y: f64, t: f64) -> f64;
    /// Dynamischer Druckanteil inklusive Wheeler-Streckung, Pa
    fn dynamic_pressure(&self, p: Vec3, t: f64) -> f64;
    /// Orbitalgeschwindigkeit, m/s
    fn velocity(&self, p: Vec3, t: f64) -> Vec3;
}

pub trait WindField {
    /// Wahrer Wind am Ort `p` als Geschwindigkeitsvektor (wohin er weht), m/s
    fn velocity(&self, p: Vec3, t: f64) -> Vec3;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlatWater;

impl WaterSurface for FlatWater {
    fn elevation(&self, _x: f64, _y: f64, _t: f64) -> f64 {
        0.0
    }
    fn dynamic_pressure(&self, _p: Vec3, _t: f64) -> f64 {
        0.0
    }
    fn velocity(&self, _p: Vec3, _t: f64) -> Vec3 {
        Vec3::ZERO
    }
}

/// Bezugshöhe und Rauigkeitslänge: Python-VPP AeroMod.py `Z_REF`, `Z_0`
/// (dort: ORC 7.1, Werte seit 2022).
pub const Z_REF: f64 = 10.0;
pub const Z_0: f64 = 0.005;

/// Verhältnis u(z)/u(10 m). Unter 10·z0 konstant, AeroMod.py `wind_gradient`.
pub fn wind_gradient(z: f64) -> f64 {
    log(z.max(10.0 * Z_0) / Z_0) / log(Z_REF / Z_0)
}

/// Stationärer Wind mit logarithmischem Höhenprofil.
#[derive(Clone, Copy, Debug)]
pub struct LogWind {
    /// Vektor in 10 m Höhe, wohin der Wind weht
    pub at_ref: Vec3,
}

impl LogWind {
    /// Wind für ein Boot auf Kurs Nord: TWA positiv = Wind von Steuerbord.
    pub fn from_twa(tws: f64, twa: f64) -> Self {
        Self { at_ref: Vec3::new(-tws * cos(twa), -tws * sin(twa), 0.0) }
    }
}

impl WindField for LogWind {
    fn velocity(&self, p: Vec3, _t: f64) -> Vec3 {
        self.at_ref * wind_gradient(-p.z)
    }
}
