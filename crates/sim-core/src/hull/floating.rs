//! Schwimmlage, metazentrische Höhe und Hebelarm eines Netzes mit Gewicht.
use super::mesh::Mesh;
use crate::env::FlatWater;
use crate::math::*;
use crate::units::G;

#[derive(Clone, Debug)]
pub struct Floating {
    pub mesh: Mesh,
    pub mass: f64,
    pub cog: Vec3,
}

/// Gleichgewicht bei festgehaltener Krängung, Tauchung und Trimm frei.
#[derive(Clone, Copy, Debug)]
pub struct Float {
    /// Absenkung von O, m
    pub sinkage: f64,
    /// Trimm, positiv = Bug hoch, rad
    pub trim: f64,
    /// aufrichtender Hebelarm, m
    pub gz: f64,
    /// relativer Fehler Auftrieb gegen Gewicht
    pub weight_error: f64,
}

impl Floating {
    /// Auftrieb und Gewicht als Weltkraft und Moment um den Schwerpunkt, Weltachsen
    fn net(&self, sinkage: f64, heel: f64, trim: f64) -> (Vec3, Vec3) {
        let q = Quat::from_euler(heel, trim, 0.0);
        let (f, m) = split(&self.mesh.pressure(Vec3::Z * sinkage, q, &FlatWater, 0.0).load);
        let mg = m - self.cog.cross(f);
        (q.rotate(f) + Vec3::Z * (self.mass * G), q.rotate(mg))
    }

    /// Kraft nach unten (N) und Moment um den Schwerpunkt in Weltachsen (N·m)
    pub fn righting(&self, sinkage: f64, heel: f64, trim: f64) -> (f64, Vec3) {
        let (f, m) = self.net(sinkage, heel, trim);
        (f.z, m)
    }

    /// Schwerpunkt von O aus in Weltachsen
    pub fn arm(&self, heel: f64, trim: f64) -> Vec3 {
        Quat::from_euler(heel, trim, 0.0).rotate(self.cog)
    }

    /// Newton in Tauchung und Trimm. `None`, wenn nichts schwimmt.
    pub fn float_at(&self, heel: f64) -> Option<Float> {
        let weight = self.mass * G;
        let (mut z, mut th) = (0.0, 0.0);
        for _ in 0..60 {
            let (f, m) = self.net(z, heel, th);
            let fwd_level = Vec3::X; // Gieren null: Längsachse zeigt nach Nord
            if f.z.abs() < 1e-9 * weight && m.y.abs() < 1e-9 * weight {
                return Some(Float {
                    sinkage: z,
                    trim: th,
                    gz: -m.dot(fwd_level) / weight,
                    weight_error: f.z / weight,
                });
            }
            let h = 1e-6;
            let (fz, mz) = self.net(z + h, heel, th);
            let (ft, mt) = self.net(z, heel, th + h);
            let jac = [[(fz.z - f.z) / h, (ft.z - f.z) / h], [(mz.y - m.y) / h, (mt.y - m.y) / h]];
            if (jac[0][0] * jac[1][1] - jac[0][1] * jac[1][0]).abs() < 1e-6 * weight {
                return None;
            }
            let d = solve(&jac, &[-f.z, -m.y]);
            z += d[0].clamp(-0.2, 0.2);
            th += d[1].clamp(-0.1, 0.1);
        }
        None
    }

    /// Metazentrische Höhe in der Schwimmlage
    pub fn gm(&self) -> Option<f64> {
        let h = 1e-3;
        Some((self.float_at(h)?.gz - self.float_at(-h)?.gz) / (2.0 * h))
    }

    /// Setzt den Schwerpunkt so, dass das Boot ohne Trimm schwimmt und das
    /// Ziel-GM erreicht. z zeigt nach unten: tieferer Schwerpunkt, mehr GM.
    pub fn place_cog(&mut self, gm: f64) -> Result<(), String> {
        // Tauchung bei Trimm null: Auftrieb wächst monoton mit z
        let (mut lo, mut hi) = (-5.0, 5.0);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if self.net(mid, 0.0, 0.0).0.z > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let (f, m) = split(&self.mesh.pressure(Vec3::Z * lo, Quat::default(), &FlatWater, 0.0).load);
        // M_y = z F_x − x F_z mit F_x = 0
        self.cog = Vec3::new(-m.y / f.z, 0.0, 0.0);
        let gm0 = self.gm().ok_or("Boot schwimmt nicht")?;
        self.cog.z = gm - gm0;
        Ok(())
    }

    /// Hydrostatische Steifigkeiten in der Schwimmlage: Tauchen N/m, Stampfen N·m/rad
    pub fn stiffness(&self) -> Option<(f64, f64)> {
        let f = self.float_at(0.0)?;
        let h = 1e-4;
        let d = |a: (Vec3, Vec3), b: (Vec3, Vec3)| ((a.0.z - b.0.z) / (2.0 * h), (a.1.y - b.1.y) / (2.0 * h));
        let heave = d(self.net(f.sinkage - h, 0.0, f.trim), self.net(f.sinkage + h, 0.0, f.trim)).0;
        let pitch = d(self.net(f.sinkage, 0.0, f.trim - h), self.net(f.sinkage, 0.0, f.trim + h)).1;
        Some((heave, pitch))
    }
}
