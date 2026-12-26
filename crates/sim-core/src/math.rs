//! Vektoren, Quaternion, kleine dichte Gleichungssysteme.
use core::ops::{Add, AddAssign, Mul, Neg, Sub};
use libm::{asin, atan2, cos, sin};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}
impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }
}

/// Drehung Körper -> Welt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub w: f64,
    pub v: Vec3,
}

impl Default for Quat {
    fn default() -> Self {
        Self { w: 1.0, v: Vec3::ZERO }
    }
}

impl Quat {
    /// Rollen, Stampfen, Gieren in der Reihenfolge z-y-x.
    pub fn from_euler(roll: f64, pitch: f64, yaw: f64) -> Self {
        let (sr, cr) = (sin(0.5 * roll), cos(0.5 * roll));
        let (sp, cp) = (sin(0.5 * pitch), cos(0.5 * pitch));
        let (sy, cy) = (sin(0.5 * yaw), cos(0.5 * yaw));
        Self {
            w: cr * cp * cy + sr * sp * sy,
            v: Vec3::new(sr * cp * cy - cr * sp * sy, cr * sp * cy + sr * cp * sy, cr * cp * sy - sr * sp * cy),
        }
    }

    /// (Rollen, Stampfen, Gieren)
    pub fn to_euler(self) -> (f64, f64, f64) {
        let (w, x, y, z) = (self.w, self.v.x, self.v.y, self.v.z);
        (
            atan2(2.0 * (w * x + y * z), 1.0 - 2.0 * (x * x + y * y)),
            asin((2.0 * (w * y - z * x)).clamp(-1.0, 1.0)),
            atan2(2.0 * (w * z + x * y), 1.0 - 2.0 * (y * y + z * z)),
        )
    }

    /// Körper -> Welt
    pub fn rotate(self, a: Vec3) -> Vec3 {
        let t = self.v.cross(a) * 2.0;
        a + t * self.w + self.v.cross(t)
    }
    /// Welt -> Körper
    pub fn unrotate(self, a: Vec3) -> Vec3 {
        Self { w: self.w, v: -self.v }.rotate(a)
    }
    /// q̇ = ½ q ⊗ (0, ω), ω im Körpersystem
    pub fn rate(self, omega: Vec3) -> Self {
        Self { w: -0.5 * self.v.dot(omega), v: (omega * self.w + self.v.cross(omega)) * 0.5 }
    }
    pub fn axpy(self, k: f64, d: Self) -> Self {
        Self { w: self.w + k * d.w, v: self.v + d.v * k }
    }
    pub fn normalized(self) -> Self {
        let n = 1.0 / (self.w * self.w + self.v.dot(self.v)).sqrt();
        Self { w: self.w * n, v: self.v * n }
    }
}

pub type Vec6 = [f64; 6];
pub type Mat6 = [[f64; 6]; 6];

pub fn join(a: Vec3, b: Vec3) -> Vec6 {
    [a.x, a.y, a.z, b.x, b.y, b.z]
}
pub fn split(a: &Vec6) -> (Vec3, Vec3) {
    (Vec3::new(a[0], a[1], a[2]), Vec3::new(a[3], a[4], a[5]))
}
pub fn add6(a: &Vec6, b: &Vec6) -> Vec6 {
    core::array::from_fn(|i| a[i] + b[i])
}
pub fn scale6(a: &Vec6, k: f64) -> Vec6 {
    a.map(|x| x * k)
}
pub fn dot6(a: &Vec6, b: &Vec6) -> f64 {
    (0..6).map(|i| a[i] * b[i]).sum()
}
pub fn mul6(m: &Mat6, v: &Vec6) -> Vec6 {
    core::array::from_fn(|i| dot6(&m[i], v))
}

/// Gauß-Elimination mit Spaltenpivot. `a` muss regulär sein.
pub fn solve<const N: usize>(a: &[[f64; N]; N], b: &[f64; N]) -> [f64; N] {
    solve_lead(a, b, N)
}

/// Wie `solve`, nur für die ersten `n` Unbekannten
pub fn solve_lead<const N: usize>(a: &[[f64; N]; N], b: &[f64; N], n: usize) -> [f64; N] {
    let (mut a, mut b) = (*a, *b);
    for c in 0..n {
        let mut p = c;
        for r in c + 1..n {
            if a[r][c].abs() > a[p][c].abs() {
                p = r;
            }
        }
        a.swap(c, p);
        b.swap(c, p);
        debug_assert!(a[c][c] != 0.0, "singuläre Matrix");
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            if f != 0.0 {
                let pivot = a[c];
                for (x, y) in a[r].iter_mut().zip(&pivot).take(n).skip(c) {
                    *x -= f * y;
                }
                b[r] -= f * b[c];
            }
        }
    }
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|k| a[r][k] * b[k]).sum();
        b[r] = (b[r] - s) / a[r][r];
    }
    b
}
