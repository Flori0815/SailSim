//! Stufe A: ORC-Segelbeiwerte mit `flat` und `RED`, Formeln wie Python-VPP
//! AeroMod.py / SailMod.py (Groß + Vorsegel, `up = True`). Alle Zahlen und
//! ORC-Abschnitte stammen von dort. Gilt für optimal getrimmte Segel.
use super::strips::SailSet;
use crate::boat::{Boat, Code0Data};
use crate::env::wind_gradient;
use crate::interp::{Cubic, Linear};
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
    flying: Option<Flying>,
}

/// Fliegend gesetztes Vorsegel, ORC VPP Documentation 2025, Abschnitt 5.2.5
#[derive(Clone, Debug)]
struct Flying {
    area: f64,
    /// Schwerpunkt des Umrisses und Kopf über `hbi`, m
    vce: f64,
    head: f64,
    /// Anteil des Spinnakermodells an der effektiven Höhe, S. 55: 0 bei HHW/HLP 0,5, 1 bei 0,75
    spin: f64,
    cl: Cubic,
    cd: Cubic,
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
    /// Fliegendes Vorsegel statt der Fock: effektive Höhe nach dem Spinnakermodell
    flying: Option<f64>,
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
            flying: None,
        }
    }

    /// Code 0 mit ORC-Beiwerten; `table` aus `scripts/fetch_orc_flying.sh`. Er steht dann
    /// statt der Fock, wenn die eingerollt ist.
    ///
    /// Annahmen, wo ORC nichts vorgibt: quadratischer Widerstand wie bei der Fock, Druckpunkt
    /// im Flächenschwerpunkt, keine Überlappung.
    pub fn with_flying(mut self, c: &Code0Data, table: &str) -> Result<Self, String> {
        const RATIO: [f64; 6] = [0.5, 0.523, 0.572, 0.675, 0.8, 0.85];
        let i = RATIO.partition_point(|r| *r <= c.mid_girth).clamp(1, 5);
        let f = ((c.mid_girth - RATIO[i - 1]) / (RATIO[i] - RATIO[i - 1])).clamp(0.0, 1.0);
        let (mut awa, mut cl, mut cd) = (vec![], vec![], vec![]);
        for l in table.lines().filter(|l| !l.starts_with('#')) {
            let v = l.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<Vec<_>, _>>();
            let v = v.map_err(|e| format!("Code-0-Tabelle: {e}"))?;
            if v.len() != 15 {
                return Err("Code-0-Tabelle: 15 Spalten erwartet".into());
            }
            let at = |k: usize| v[2 * i - 1 + k] + f * (v[2 * i + 1 + k] - v[2 * i - 1 + k]);
            awa.push(v[0]);
            cl.push(at(0));
            cd.push(at(1));
        }
        let (r, luff) = (c.roach(), c.head - c.tack);
        self.flying = Some(Flying {
            area: c.area,
            vce: c.tack - self.boat.jib.hbi + luff * (1.0 / 3.0 + 0.5 * r) / (1.0 + r),
            head: c.head - self.boat.jib.hbi,
            spin: ((c.mid_girth - 0.5) / 0.25).clamp(0.0, 1.0),
            cl: Cubic::new(&awa, &cl)?,
            cd: Cubic::new(&awa, &cd)?,
        });
        Ok(self)
    }

    /// Kennt den Code 0 nur nach `with_flying` und nur ohne Fock
    pub fn plan(&self, set: impl Into<SailSet>) -> SailPlan {
        let set = set.into();
        let (m, j, h) = (&self.boat.main, &self.boat.jib, &self.boat.hull);
        let (ftj, rfm) = (set.overlap, set.main);
        // Main.measure, Jib.measure
        let p = m.p * rfm;
        let main_area = 0.5 * m.p * m.e * (1.0 + m.roach) * rfm * rfm;
        let main_vce = p / 3.0 * (1.0 + m.roach) + m.boom_above_deck;
        let lpg = j.lpg.min(j.j) + (j.lpg - j.j).max(0.0) * ftj;
        let mut jib_area = 0.5 * j.i * j.j.max(lpg) * set.jib * set.jib;
        let mut jib_vce = j.i / 3.0 * set.jib;
        let (mut head, mut overlap, mut flying) = (j.i, lpg / j.j, None);
        if let (Some(f), true) = (&self.flying, set.code0 > 0.0 && set.jib == 0.0) {
            (jib_area, jib_vce) = (f.area * set.code0 * set.code0, f.vce);
            (head, overlap) = (f.head, 1.0);
            // Gl. 5.44
            let tip = 0.16 * (main_vce - m.boom_above_deck - 0.024) / m.p + 0.94;
            flying = Some(p * tip + m.boom_above_deck + j.hbi);
        }

        let fractionality = (head / (p + m.boom_above_deck)).min(1.0);
        let freeboard = 0.625 * h.freeboard_fwd + 0.375 * h.freeboard_aft;
        SailPlan {
            main_area,
            main_vce,
            jib_area,
            jib_vce,
            fractionality,
            overlap,
            span_corr: 1.1 + 0.08 * (m.roach - 0.2) + 0.5 * (0.68 + 0.31 * fractionality + 0.075 * overlap - 1.1),
            height: (p + m.boom_above_deck).max(head),
            flying,
            hbi: j.hbi,
            z_sails: if main_area + jib_area > 0.0 {
                j.hbi + (main_area * main_vce + jib_area * jib_vce) / (main_area + jib_area)
            } else {
                j.hbi + main_vce
            },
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

        // Windwiderstand des Rumpfs, _get_Rw / _get_Aref
        let h = &self.boat.hull;
        let d = 0.5 * (1.0 - cos(2.0 * awa));
        let a_ref = 2.0 * plan.z_hull * ((1.0 - d) * h.boa + d * h.loa);
        let windage = 0.5 * RHO_AIR * aws_hull * aws_hull * a_ref * 0.816;

        let area = plan.main_area + plan.jib_area;
        if area <= 0.0 {
            // ohne Segel bleibt der Rumpf; Mast und Rigg zählt die Referenz nicht einzeln
            let (windage_drive, windage_heel) = (-windage * ca, windage * sa);
            return AeroForces { awa, aws, windage_drive, windage_heel, z_ce: plan.z_sails, ..Default::default() };
        }

        // _get_coeffs; der Blanketing-Faktor bk ist für Groß und Fock 1
        let (cl_m, cd_m) = self.main.eval(awa_deg);
        let flying = self.flying.as_ref().filter(|_| plan.flying.is_some());
        let (cl_j, cd_j) = match flying {
            Some(f) => {
                // Tabelle ab 7°, darunter zieht nichts
                let a = awa_deg.clamp(7.0, 180.0);
                (f.cl.eval(a), f.cd.eval(a))
            }
            None => self.jib.eval(awa_deg),
        };
        let cl = (cl_m * plan.main_area + cl_j * plan.jib_area) / area;
        let cd0 = (cd_m * plan.main_area + cd_j * plan.jib_area) / area;
        let kpp = cl_m * cl_m * plan.main_area * self.main.kp + cl_j * cl_j * plan.jib_area * self.jib.kp;
        let mut heff = (plan.height + plan.hbi) * plan.span_corr * self.kheff.eval(awa_deg.clamp(0.0, 90.0));
        if let (Some(f), Some(spinnaker)) = (flying, plan.flying) {
            heff += f.spin * (spinnaker - heff);
        }
        // (kpp/(A cl²) + A/(π h²))·cl², ausmultipliziert: keine Division durch cl = 0
        let quad = kpp / area + area / (PI * heff * heff) * cl * cl;
        let fcd = self.fcdmult.eval(flat);
        let fcdj = cd_j * plan.jib_area / (cd0 * area);
        let cd = cd0 * (flat * fcd * fcdj + (1.0 - fcdj)) + quad * flat * flat * fcd;

        let q = 0.5 * RHO_AIR * aws * aws * area;
        let (lift, drag) = (q * flat * cl, q * cd);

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
