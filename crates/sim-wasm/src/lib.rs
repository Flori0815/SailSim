//! wasm-bindgen-Schicht, sonst nichts. Dateien lädt die aufrufende Seite.
use sim_core::aero::strips::SailTrim;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::hull::form::{HullForm, Resolution};
use sim_core::hull::mesh::Mesh;
use sim_core::math::Quat;
use sim_core::sim::{Component, Controls, Helm, Sim, SimState, Yacht, DEFAULT_DT, SNAPSHOT_FIELDS};
use sim_core::tables::OrcTables;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WasmSim {
    sim: Sim,
    wind: LogWind,
}

#[wasm_bindgen]
impl WasmSim {
    /// `stage`: 1 = GZ-Kurve, 2 = Rumpfnetz, 3 = dazu Kiel- und Ruderstreifen, 6 DOF,
    /// 4 = dazu Segelstreifen
    #[allow(clippy::too_many_arguments)]
    #[wasm_bindgen(constructor)]
    pub fn new(
        boat: &str,
        main: &str,
        jib: &str,
        fcdmult: &str,
        kheff: &str,
        rrk: &str,
        residuary: &str,
        keel_polar: &str,
        rudder_polar: &str,
        sail_polar: &str,
        stage: u8,
    ) -> Result<WasmSim, String> {
        let tables = OrcTables::parse(main, jib, fcdmult, kheff, rrk, residuary)?;
        let boat = Boat::from_toml(boat)?;
        let yacht = match stage {
            1 => Yacht::new(boat, tables),
            2 => Yacht::with_mesh(boat, tables)?,
            3 => Yacht::with_strips(boat, tables, [keel_polar, rudder_polar], false)?,
            4 => Yacht::with_strips(boat, tables, [keel_polar, rudder_polar], false)?.with_sails(sail_polar)?,
            _ => return Err(format!("Stufe {stage} gibt es nicht")),
        };
        Ok(Self { sim: Sim::new(yacht, SimState::at_rest(), DEFAULT_DT), wind: LogWind::from_twa(0.0, 0.0) })
    }

    /// Wind in m/s und rad, positiv = von Steuerbord bei Kurs Nord
    pub fn set_wind(&mut self, tws: f64, twa: f64) {
        self.wind = LogWind::from_twa(tws, twa);
    }

    pub fn set_controls(&mut self, flat: f64, red: f64, course: f64) {
        self.sim.controls = Controls { flat, red, course, ..self.sim.controls };
    }

    /// Trimm der Segelstreifen, je Groß und Fock: Schot und Twist in rad, Wölbung in
    /// Sehnenlängen
    pub fn set_trim(&mut self, sheet: &[f64], twist: &[f64], camber: &[f64]) -> Result<(), String> {
        let two = |v: &[f64]| <[f64; 2]>::try_from(v).map_err(|_| "je zwei Werte: Groß, Fock".to_string());
        self.sim.controls.trim = SailTrim { sheet: two(sheet)?, twist: two(twist)?, camber: two(camber)? };
        Ok(())
    }

    /// Zeitschritt in s; Voreinstellung 5 ms
    pub fn set_dt(&mut self, dt: f64) {
        self.sim.dt = dt;
    }

    /// Neustart auf ebenem Kiel mit Kurs (rad) und Fahrt (m/s)
    pub fn reset(&mut self, course: f64, speed: f64) {
        let mut s = SimState::at_rest();
        s.q = Quat::from_euler(0.0, 0.0, course);
        s.nu[0] = speed;
        self.sim.state = s;
        self.sim.time = 0.0;
        self.sim.controls.course = course;
        self.sim.rest_booms(&self.wind);
    }

    /// Komponente `i` (Reihenfolge wie in `fields()`) mitrechnen oder nur anzeigen
    pub fn enable(&mut self, i: usize, on: bool) {
        if let Some(c) = Component::ALL.get(i) {
            self.sim.enabled.set(*c, on);
        }
    }

    /// Ecken des Rechennetzes mit Kiel und Ruder, x y z im Körpersystem
    pub fn hull_vertices(&self) -> Vec<f64> {
        self.mesh().map_or(vec![], |m| m.verts.iter().flat_map(|v| [v.x, v.y, v.z]).collect())
    }

    pub fn hull_triangles(&self) -> Vec<u32> {
        self.mesh().map_or(vec![], |m| m.tris.iter().flatten().map(|i| *i as u32).collect())
    }

    /// Erste Ecke des Kiels und des Ruders in `hull_vertices`
    pub fn hull_parts(&self) -> Vec<u32> {
        let hull = HullForm::fit(&self.sim.yacht.boat.hull, Resolution::default());
        let (Ok(hull), Some(all)) = (hull, self.mesh()) else { return vec![] };
        let n = hull.hull.verts.len();
        vec![n as u32, ((n + all.verts.len()) / 2) as u32]
    }

    /// Mast vor O, Baumhöhe, Masttopp, Baumlänge, Vorstag vor dem Mast, Höhe der
    /// Fock unten und oben, Ruder vor O; Höhen über der Wasserlinie
    pub fn rig(&self) -> Vec<f64> {
        let (b, y) = (&self.sim.yacht.boat, &self.sim.yacht);
        let low = b.jib.hbi + b.main.boom_above_deck;
        let mast = y.sails.as_ref().map_or(0.0, |s| s.mast_x);
        vec![mast, low, low + b.main.p, b.main.e, b.jib.j, b.jib.hbi, b.jib.hbi + b.jib.i, b.dynamics.rudder_x]
    }

    /// Je Segelstreifen (15 Groß, 15 Fock) fünf Werte: Vorliek, Höhe, Sehne,
    /// Sehnenwinkel, Zirkulation
    pub fn sails(&self) -> Vec<f64> {
        self.sim.sail_shape(&self.wind).into_iter().flatten().collect()
    }

    /// Autopilot auf den Kurs aus `set_controls`
    pub fn helm_course(&mut self) {
        self.sim.controls.helm = Helm::Course;
    }

    /// Fester Ruderbefehl in rad, positiv = dreht nach Steuerbord
    pub fn helm_rudder(&mut self, angle: f64) {
        self.sim.controls.helm = Helm::Rudder(angle);
    }

    pub fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.sim.step(&FlatWater, &self.wind);
        }
    }

    /// Als `Float64Array`, Reihenfolge siehe `fields()`
    pub fn snapshot(&self) -> Vec<f64> {
        self.sim.snapshot(&FlatWater, &self.wind)
    }

    fn mesh(&self) -> Option<&Mesh> {
        self.sim.yacht.floating.as_ref().map(|f| &f.mesh)
    }

    pub fn fields() -> Vec<String> {
        SNAPSHOT_FIELDS.iter().chain(&Component::ALL.map(Component::label)).map(|s| s.to_string()).collect()
    }
}
