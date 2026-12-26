//! Stufe A: ORC-Segelbeiwerte mit `flat` und `RED`, Formeln wie Python-VPP
//! AeroMod.py / SailMod.py (Groß + Vorsegel, `up = True`). Alle Zahlen und
//! ORC-Abschnitte stammen von dort. Gilt für optimal getrimmte Segel.
use super::strips::SailSet;
use crate::boat::Boat;
use crate::env::wind_gradient;
use crate::interp::Linear;
use crate::tables::{OrcTables, SailCoeffs};
use crate::units::{DEG, RHO_AIR};
use core::f64::consts::PI;
use libm::{atan2, cos, sin};

#[derive(Clone, Debug)]
pub struct Aero {
    boat: Boat,
    main: SailCoeffs,
    jib: SailCoeffs,
    fcdmult: Linear,
    kheff: Linear,
}

/// Segelgeometrie bei gegebenem RED, AeroMod._measure_sails
#[derive(Clone, Copy, Debug)]
pub struct SailPlan {
    pub main_area: f64,
    main_vce: f64,
    pub jib_area: f64,
    jib_vce: f64,
    fractionality: f64,
    overlap: f64,
    span_corr: f64,
    height: f64,
    hbi: f64,
    /// Höhe des geometrischen Flächenschwerpunkts über Wasser
    pub z_sails: f64,
    /// Bezugshöhe des Rumpf-Windwiderstands
    pub z_hull: f64,
}

/// Kräfte in der gekrängten Ebene: Vortrieb längs der Bahn, Krängungskraft
/// senkrecht zum Mast, positiv nach Lee.
#[derive(Clone, Copy, Debug, Default)]
pub struct AeroForces {
    pub awa: f64,
    pub aws: f64,
    pub sail_drive: f64,
    pub sail_heel: f64,
    pub windage_drive: f64,
    pub windage_heel: f64,
    /// Höhe des Druckpunkts über der Wasserlinie
    pub z_ce: f64,
}

impl AeroForces {
    /// waagerechter Anteil der Krängungskraft
    pub fn side(&self, heel: f64) -> f64 {
        (self.sail_heel + self.windage_heel) * cos(heel)
    }
    pub fn moment(&self) -> f64 {
        (self.sail_heel + self.windage_heel) * self.z_ce
    }
}

impl Aero {
    pub fn new(b: &Boat, t: &OrcTables) -> Self {
        Self {
            boat: b.clone(),
            main: t.main.clone(),
            jib: t.jib.clone(),
            fcdmult: t.fcdmult.clone(),
            kheff: t.kheff.clone(),
        }
    }

    /// Kennt keinen Code 0
    pub fn plan(&self, set: impl Into<SailSet>) -> SailPlan {
        let set = set.into();
        let (m, j, h) = (&self.boat.main, &self.boat.jib, &self.boat.hull);
        let (ftj, rfm) = (set.overlap, set.main);
        // Main.measure, Jib.measure
        let p = m.p * rfm;
        let main_area = 0.5 * m.p * m.e * (1.0 + m.roach) * rfm * rfm;
        let main_vce = p / 3.0 * (1.0 + m.roach) + m.boom_above_deck;
        let lpg = j.lpg.min(j.j) + (j.lpg - j.j).max(0.0) * ftj;
        let jib_area = 0.5 * j.i * j.j.max(lpg) * set.jib * set.jib;
        let jib_vce = j.i / 3.0 * set.jib;

        let fractionality = (j.i / (p + m.boom_above_deck)).min(1.0);
        let overlap = lpg / j.j;
        let freeboard = 0.625 * h.freeboard_fwd + 0.375 * h.freeboard_aft;
        SailPlan {
            main_area,
            main_vce,
            jib_area,
            jib_vce,
            fractionality,
            overlap,
            span_corr: 1.1 + 0.08 * (m.roach - 0.2) + 0.5 * (0.68 + 0.31 * fractionality + 0.075 * overlap - 1.1),
            height: (p + m.boom_above_deck).max(j.i),
            hbi: j.hbi,
            z_sails: j.hbi + (main_area * main_vce + jib_area * jib_vce) / (main_area + jib_area),
            z_hull: 0.5 * freeboard,
        }
    }

    /// `wind_sails`, `wind_hull`: scheinbarer Wind als Vektor "woher" in
    /// Bahnkoordinaten (längs, quer in der gekrängten Ebene), quer ≥ 0 aus Luv.
    pub fn forces(&self, plan: &SailPlan, wind_sails: (f64, f64), wind_hull: (f64, f64), flat: f64) -> AeroForces {
        let speed = |w: (f64, f64)| (w.0 * w.0 + w.1 * w.1).sqrt();
        let (aws, aws_hull) = (speed(wind_sails), speed(wind_hull));
        if aws < 1e-12 {
            return AeroForces { z_ce: plan.z_sails, ..Default::default() };
        }
        // Kommt der scheinbare Wind von der anderen Seite (Wende, Rollen), stehen auch
        // die Segel dort: spiegeln statt die Tabelle mit negativem Winkel zu lesen
        if wind_sails.1 < 0.0 {
            let m = self.forces(plan, (wind_sails.0, -wind_sails.1), (wind_hull.0, -wind_hull.1), flat);
            return AeroForces { awa: -m.awa, sail_heel: -m.sail_heel, windage_heel: -m.windage_heel, ..m };
        }
        let awa = atan2(wind_sails.1, wind_sails.0);
        let (sa, ca) = (sin(awa), cos(awa));
        let awa_deg = awa / DEG;

        // _get_coeffs; der Blanketing-Faktor bk ist für Groß und Fock 1
        let (cl_m, cd_m) = self.main.eval(awa_deg);
        let (cl_j, cd_j) = self.jib.eval(awa_deg);
        let area = plan.main_area + plan.jib_area;
        let cl = (cl_m * plan.main_area + cl_j * plan.jib_area) / area;
        let cd0 = (cd_m * plan.main_area + cd_j * plan.jib_area) / area;
        let kpp = cl_m * cl_m * plan.main_area * self.main.kp + cl_j * cl_j * plan.jib_area * self.jib.kp;
        let heff = (plan.height + plan.hbi) * plan.span_corr * self.kheff.eval(awa_deg.clamp(0.0, 90.0));
        // (kpp/(A cl²) + A/(π h²))·cl², ausmultipliziert: keine Division durch cl = 0
        let quad = kpp / area + area / (PI * heff * heff) * cl * cl;
        let fcd = self.fcdmult.eval(flat);
        let fcdj = cd_j * plan.jib_area / (cd0 * area);
        let cd = cd0 * (flat * fcd * fcdj + (1.0 - fcdj)) + quad * flat * flat * fcd;

        let q = 0.5 * RHO_AIR * aws * aws * area;
        let (lift, drag) = (q * flat * cl, q * cd);

        // Windwiderstand des Rumpfs, _get_Rw / _get_Aref
        let h = &self.boat.hull;
        let d = 0.5 * (1.0 - cos(2.0 * awa));
        let a_ref = 2.0 * plan.z_hull * ((1.0 - d) * h.boa + d * h.loa);
        let windage = 0.5 * RHO_AIR * aws_hull * aws_hull * a_ref * 0.816;

        // Druckpunkt mit Twist, _vce (ORC 2026, Gl. 5.39 und 5.40)
        let r = |a: f64, b: f64| (a * a + b * b).sqrt();
        let z = (plan.main_area * plan.main_vce * r(cl_m, cd_m) + plan.jib_area * plan.jib_vce * r(cl_j, cd_j))
            / r(cl * area, cd0 * area);
        let olap = 1.0 - ((plan.overlap - 0.9) / 0.6).clamp(0.0, 1.0) / 3.0;
        let twist = 1.0 - (0.5 * (1.0 - flat) + 0.902 * (1.0 - flat) * (1.0 - plan.fractionality)) * olap;

        AeroForces {
            awa,
            aws,
            sail_drive: lift * sa - drag * ca,
            sail_heel: lift * ca + drag * sa,
            windage_drive: -windage * ca,
            windage_heel: windage * sa,
            z_ce: plan.hbi + z * twist,
        }
    }

    /// Stationärer Fall mit skalaren Größen, AeroMod.wind_triangle (ORC 7.2, 7.3)
    pub fn forces_steady(&self, v: f64, heel: f64, tws: f64, twa: f64, flat: f64, red: f64) -> AeroForces {
        let plan = self.plan(red);
        let wind = |z: f64| {
            let vt = tws * wind_gradient(z);
            (vt * cos(twa) + v, vt * sin(twa) * cos(heel))
        };
        self.forces(&plan, wind(plan.z_sails), wind(plan.z_hull), flat)
    }
}
