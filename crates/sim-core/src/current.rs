//! Strömung, gleichmäßig und stationär.
//!
//! Die Simulation rechnet im mitbewegten Wasser. Das ist keine Näherung, sondern ein Wechsel
//! des Bezugssystems (Galilei): Boot und Wellen sehen nur das Wasser, der Wind wird
//! relativ dazu genommen, die Versetzung kommt am Ende dazu. Ändert sich der Strom langsam,
//! beschleunigt das Druckgefälle, das das Wasser treibt, das verdrängende Boot ebenso; auch
//! dann fehlt keine Kraft. Scherung über die Tiefe kommt nicht vor.
use crate::math::Vec3;
use crate::waves::wave_number;
use core::f64::consts::PI;
use libm::{atan2, cos, sin};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Current {
    /// Geschwindigkeit des Wassers über Grund, m/s
    pub velocity: Vec3,
}

impl Current {
    /// `set`: Richtung, in die der Strom setzt, rad
    pub fn new(speed: f64, set: f64) -> Self {
        Self { velocity: Vec3::new(speed * cos(set), speed * sin(set), 0.0) }
    }

    /// Wind in 10 m Höhe, wohin er weht: über Grund → übers Wasser
    pub fn wind_over_water(&self, ground: Vec3) -> Vec3 {
        ground - self.velocity
    }

    /// Fahrt und Bahn durchs Wasser → Fahrt und Kurs über Grund
    pub fn over_ground(&self, speed: f64, track: f64) -> (f64, f64) {
        let v = Vec3::new(speed * cos(track), speed * sin(track), 0.0) + self.velocity;
        (v.norm(), atan2(v.y, v.x))
    }

    /// Wellenperiode im bewegten Wasser zu einer am festen Ort beobachteten (Boje,
    /// Vorhersage): ω = σ + k U. `dir`: Laufrichtung. `None`: gegen diesen Strom kommt die
    /// Welle nicht an, sie bricht. Die Höhe bleibt die örtliche.
    pub fn period_in_water(&self, period: f64, dir: f64, depth: f64) -> Option<f64> {
        let along = self.velocity.x * cos(dir) + self.velocity.y * sin(dir);
        let omega = 2.0 * PI / period;
        let f = |sigma: f64| sigma + wave_number(sigma, depth) * along - omega;
        // f(0) < 0. Mitlaufend liegt σ unter ω, gegenan darüber, höchstens bei 2ω (Tiefwasser)
        let (mut lo, mut hi) = (1e-6 * omega, omega);
        if along < 0.0 {
            hi = (0..=400).map(|i| omega * (1.0 + i as f64 / 400.0)).find(|s| f(*s) >= 0.0)?;
        }
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if f(mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(4.0 * PI / (lo + hi))
    }
}
