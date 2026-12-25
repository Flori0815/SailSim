//! wasm-bindgen-Schicht, sonst nichts. Dateien lädt die aufrufende Seite.
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind};
use sim_core::sim::{Component, Controls, Sim, SimState, Yacht, DEFAULT_DT, SNAPSHOT_FIELDS};
use sim_core::tables::OrcTables;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WasmSim {
    sim: Sim,
    wind: LogWind,
}

#[wasm_bindgen]
impl WasmSim {
    /// `hull_mesh`: Druckintegration über das Rumpfnetz (M2), sonst GZ-Kurve (M1)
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
        hull_mesh: bool,
    ) -> Result<WasmSim, String> {
        let tables = OrcTables::parse(main, jib, fcdmult, kheff, rrk, residuary)?;
        let boat = Boat::from_toml(boat)?;
        let yacht = if hull_mesh { Yacht::with_mesh(boat, tables)? } else { Yacht::new(boat, tables) };
        Ok(Self { sim: Sim::new(yacht, SimState::at_rest(), DEFAULT_DT), wind: LogWind::from_twa(0.0, 0.0) })
    }

    /// Wind in m/s und rad, positiv = von Steuerbord bei Kurs Nord
    pub fn set_wind(&mut self, tws: f64, twa: f64) {
        self.wind = LogWind::from_twa(tws, twa);
    }

    pub fn set_controls(&mut self, flat: f64, red: f64, course: f64) {
        self.sim.controls = Controls { flat, red, course };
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

    pub fn fields() -> Vec<String> {
        SNAPSHOT_FIELDS.iter().chain(&Component::ALL.map(Component::label)).map(|s| s.to_string()).collect()
    }
}
