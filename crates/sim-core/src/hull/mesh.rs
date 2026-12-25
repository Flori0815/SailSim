//! Geschlossenes Dreiecksnetz und Druckintegration bis zur Wasseroberfläche.
use crate::env::WaterSurface;
use crate::math::*;
use crate::units::{G, RHO_WATER};

/// Normalen zeigen nach außen (Umlaufsinn a→b→c gegen den Uhrzeiger von außen).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub tris: Vec<[usize; 3]>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PressureLoad {
    /// Kraft und Moment um O im Körpersystem
    pub load: Vec6,
    pub wetted_area: f64,
}

impl Mesh {
    pub fn vertex(&mut self, v: Vec3) -> usize {
        self.verts.push(v);
        self.verts.len() - 1
    }

    /// Dreieck; entartete werden ausgelassen.
    pub fn tri(&mut self, a: usize, b: usize, c: usize) {
        let [p, q, r] = [a, b, c].map(|i| self.verts[i]);
        if (q - p).cross(r - p).norm() > 1e-12 {
            self.tris.push([a, b, c]);
        }
    }

    pub fn quad(&mut self, a: usize, b: usize, c: usize, d: usize) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    pub fn append(&mut self, o: &Mesh) {
        let n = self.verts.len();
        self.verts.extend_from_slice(&o.verts);
        self.tris.extend(o.tris.iter().map(|t| t.map(|i| i + n)));
    }

    /// Spiegelbild an der Mittschiffsebene anhängen (Umlaufsinn gedreht).
    pub fn mirror(&mut self) {
        let m = Mesh {
            verts: self.verts.iter().map(|v| Vec3::new(v.x, -v.y, v.z)).collect(),
            tris: self.tris.iter().map(|t| [t[0], t[2], t[1]]).collect(),
        };
        self.append(&m);
    }

    /// Summe der Flächenvektoren (null bei geschlossenem Netz) und Volumen
    pub fn closure_and_volume(&self) -> (Vec3, f64) {
        let mut s = Vec3::ZERO;
        let mut v = 0.0;
        for t in &self.tris {
            let [a, b, c] = t.map(|i| self.verts[i]);
            s += (b - a).cross(c - a) * 0.5;
            v += a.dot(b.cross(c)) / 6.0;
        }
        (s, v)
    }

    /// Integriert den Wasserdruck: hydrostatisch plus dynamischer Anteil der
    /// Wellen, also Froude-Krylov inbegriffen. Je Teildreieck wird der Druck
    /// linear angesetzt; in ruhigem Wasser ist das exakt.
    pub fn pressure(&self, pos: Vec3, q: Quat, water: &impl WaterSurface, t: f64) -> PressureLoad {
        self.integrate(pos, q, |_, w| {
            let (depth, dynamic) = water.depth_and_pressure(w, t);
            (depth - w.z, dynamic)
        })
    }

    /// Wellenhöhe und dynamischer Druck je Ecke, um sie über einen Zeitschritt zu halten
    pub fn wave_field(&self, pos: Vec3, q: Quat, water: &impl WaterSurface, t: f64) -> Vec<(f64, f64)> {
        let at = |r: &Vec3| {
            let w = pos + q.rotate(*r);
            let (depth, dynamic) = water.depth_and_pressure(w, t);
            // Knapp über Wasser: Druck der Oberfläche, falls die Ecke gleich eintaucht
            let eta = depth - w.z;
            (eta, if depth > 0.0 { dynamic } else { RHO_WATER * G * eta })
        };
        self.verts.iter().map(at).collect()
    }

    /// Wie `pressure` mit gehaltenem Wellenfeld; die Hydrostatik folgt der Lage
    pub fn pressure_in(&self, pos: Vec3, q: Quat, field: &[(f64, f64)]) -> PressureLoad {
        self.integrate(pos, q, |i, _| field[i])
    }

    fn integrate(&self, pos: Vec3, q: Quat, wave: impl Fn(usize, Vec3) -> (f64, f64)) -> PressureLoad {
        // (Ort im Körper, Tiefe unter der Oberfläche, Druck)
        let nodes: Vec<(Vec3, f64, f64)> = self
            .verts
            .iter()
            .enumerate()
            .map(|(i, &r)| {
                let w = pos + q.rotate(r);
                let (eta, dynamic) = wave(i, w);
                let depth = w.z + eta;
                let p = if depth > 0.0 { RHO_WATER * G * w.z + dynamic } else { 0.0 };
                (r, depth, p)
            })
            .collect();

        let (mut force, mut moment, mut area) = (Vec3::ZERO, Vec3::ZERO, 0.0);
        let mut add = |a: (Vec3, f64), b: (Vec3, f64), c: (Vec3, f64)| {
            let n = (b.0 - a.0).cross(c.0 - a.0) * 0.5;
            let sum = a.1 + b.1 + c.1;
            force += n * (-sum / 3.0);
            // ∫ p r dA = A/12 (Σp Σr + Σ p_i r_i) für lineares p
            let pr = ((a.0 + b.0 + c.0) * sum + a.0 * a.1 + b.0 * b.1 + c.0 * c.1) * (1.0 / 12.0);
            moment += -pr.cross(n);
            area += n.norm();
        };
        for tri in &self.tris {
            let v = tri.map(|i| nodes[i]);
            let wet = v.map(|n| n.1 > 0.0);
            let full = |n: (Vec3, f64, f64)| (n.0, n.2);
            // Schnittpunkt mit der Oberfläche, dort ist der Überdruck null
            let cut = |a: (Vec3, f64, f64), b: (Vec3, f64, f64)| (a.0 + (b.0 - a.0) * (a.1 / (a.1 - b.1)), 0.0);
            match wet.iter().filter(|w| **w).count() {
                0 => {}
                3 => add(full(v[0]), full(v[1]), full(v[2])),
                1 => {
                    let i = wet.iter().position(|w| *w).unwrap();
                    let (a, b, c) = (v[i], v[(i + 1) % 3], v[(i + 2) % 3]);
                    add(full(a), cut(a, b), cut(a, c));
                }
                _ => {
                    let i = wet.iter().position(|w| !*w).unwrap();
                    let (d, a, b) = (v[i], v[(i + 1) % 3], v[(i + 2) % 3]);
                    let (da, db) = (cut(a, d), cut(b, d));
                    add(full(a), full(b), db);
                    add(full(a), db, da);
                }
            }
        }
        PressureLoad { load: join(force, moment), wetted_area: area }
    }
}
