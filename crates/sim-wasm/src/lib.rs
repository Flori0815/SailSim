//! wasm-bindgen-Schicht, sonst nichts. Dateien lädt die aufrufende Seite.
use sim_core::aero::strips::SailTrim;
use sim_core::boat::Boat;
use sim_core::current::Current;
use sim_core::env::{FlatWater, LogWind};
use sim_core::hull::form::{HullForm, Resolution};
use sim_core::hull::mesh::Mesh;
use sim_core::math::{Quat, Vec3};
use sim_core::sim::{Component, Controls, Helm, Sim, SimState, Yacht, DEFAULT_DT, SNAPSHOT_FIELDS};
use sim_core::tables::OrcTables;
use sim_core::waves::{Jonswap, Waves};
use wasm_bindgen::prelude::*;

/// Wellen je Seegang: Kompromiss zwischen Rechenzeit und Wiederholung
const N_WAVES: usize = 32;
const SPREAD: f64 = 2.0;
/// Änderungen blenden über: signifikante Höhe in m je Sekunde (Setzung)
const RAMP: f64 = 0.2;
/// Strom ändert sich um höchstens so viele m/s je Sekunde (Setzung)
const TIDE: f64 = 0.05;
/// Reffen und Rollen: Anteil je Sekunde. Schneller als an Bord, damit man nicht wartet (Setzung)
const REEFING: [f64; 3] = [0.04, 0.2, 0.2];
/// Gashebel: N je m/s fehlender Fahrt und N je m fehlendem Weg. Setzung, damit das Boot (rund 8 t)
/// die Fahrt in etwa einer halben Minute ohne Überschwingen erreicht
const THROTTLE: [f64; 2] = [1500.0, 150.0];
/// Größter Schub in N. Setzung, keine Angabe zur Maschine: 20 kW, 40 % Wirkungsgrad, bei 5,5 kn
const MAX_THRUST: f64 = 2800.0;

#[derive(Clone, Copy, PartialEq)]
struct SeaState {
    hs: f64,
    tp: f64,
    /// Laufrichtung, rad
    dir: f64,
    depth: f64,
}

impl SeaState {
    const CALM: Self = Self { hs: 0.0, tp: 4.0, dir: 0.0, depth: f64::INFINITY };
}

#[wasm_bindgen]
pub struct WasmSim {
    sim: Sim,
    /// übers Wasser, damit rechnet die Simulation
    wind: LogWind,
    /// 10 m Höhe, über Grund
    ground_wind: Vec3,
    /// jetzt und gewünscht
    current: [Current; 2],
    /// Weg des Wassers über Grund seit dem Start, m
    drift: Vec3,
    sea: Waves,
    /// jetzt und gewünscht
    sea_state: [SeaState; 2],
    /// gewünscht: Groß, Fock, Code 0
    set: [f64; 3],
    /// Fahrt durchs Wasser unter Maschine, m/s; 0 = aus
    motor: f64,
    /// Gas, das der Regler für die Fahrt schon gefunden hat, N
    throttle: f64,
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
        let mut sim = Sim::new(yacht, SimState::at_rest(), DEFAULT_DT);
        sim.controls.main_in_hand = true;
        Ok(Self {
            sim,
            wind: LogWind::from_twa(0.0, 0.0),
            ground_wind: Vec3::ZERO,
            current: [Current::default(); 2],
            drift: Vec3::ZERO,
            sea: Waves::new(f64::INFINITY),
            sea_state: [SeaState::CALM; 2],
            set: [1.0, 1.0, 0.0],
            motor: 0.0,
            throttle: 0.0,
        })
    }

    /// Strahlung und Beugung aus `boats/*_seakeeping.csv`, nötig für Seegang
    pub fn load_seakeeping(&mut self, text: &str) -> Result<(), String> {
        self.sim.yacht = self.sim.yacht.clone().with_seakeeping(text)?;
        Ok(())
    }

    /// Windsee: signifikante Höhe m, Periode s, Laufrichtung rad, Wassertiefe m
    /// (`Infinity` = tief). Wirkt nicht schlagartig, sondern blendet über. Die Periode gilt am
    /// festen Ort. `false`: Diese Wellen kommen gegen den Strom nicht an, das Wasser bleibt glatt.
    pub fn set_sea(&mut self, hs: f64, tp: f64, dir: f64, depth: f64) -> bool {
        let period = self.current[1].period_in_water(tp, dir, depth);
        let hs = if period.is_some() { hs } else { 0.0 };
        self.sea_state[1] = SeaState { hs, tp: period.unwrap_or(tp), dir, depth };
        period.is_some()
    }

    /// Strom in m/s, setzt in Richtung `set` (rad)
    pub fn set_current(&mut self, speed: f64, set: f64) {
        self.current[1] = Current::new(speed, set);
    }

    /// Strom nach Nord und Ost m/s; Weg des Wassers über Grund nach Nord und Ost m; Wind übers
    /// Wasser: Stärke m/s, woher rad
    pub fn flow(&self) -> Vec<f64> {
        let (c, d, w) = (self.current[0].velocity, self.drift, self.wind.at_ref);
        vec![c.x, c.y, d.x, d.y, w.norm(), (-w.y).atan2(-w.x)]
    }

    fn blend_current(&mut self, seconds: f64) {
        let [now, want] = &mut self.current;
        let gap = want.velocity - now.velocity;
        let step = gap.norm();
        now.velocity =
            if step <= TIDE * seconds { want.velocity } else { now.velocity + gap * (TIDE * seconds / step) };
        self.wind.at_ref = now.wind_over_water(self.ground_wind);
        if seconds.is_finite() {
            self.drift += now.velocity * seconds;
        }
    }

    /// Je Welle kx, ky, Amplitude, ω, Phase: η = Σ a cos(kx x + ky y - ω t + φ)
    pub fn waves(&self) -> Vec<f64> {
        self.sea.waves.iter().flat_map(|w| [w.kx, w.ky, w.amplitude, w.omega, w.phase]).collect()
    }

    /// Der gewünschte Seegang gilt sofort
    pub fn skip_blend(&mut self) {
        self.sea_state[0] = SeaState { hs: 0.0, ..self.sea_state[1] };
        self.sea = Waves::new(self.sea_state[1].depth);
        self.blend_sea(f64::INFINITY);
    }

    fn blend_sea(&mut self, seconds: f64) {
        let [now, want] = &mut self.sea_state;
        if now == want {
            return;
        }
        if now.hs == 0.0 {
            *now = SeaState { hs: 0.0, ..*want };
        }
        // Andere Periode oder Richtung heißt andere Wellen: erst abklingen lassen
        let same = SeaState { hs: want.hs, ..*now } == *want;
        let goal = if same { want.hs } else { 0.0 };
        now.hs += (goal - now.hs).clamp(-RAMP * seconds, RAMP * seconds);
        let spectrum = Jonswap { hs: now.hs, tp: now.tp, gamma: 3.3 };
        self.sea = Waves::sea(&spectrum, now.dir, SPREAD, now.depth, N_WAVES, 1);
    }

    /// Wind über Grund in m/s und rad, positiv = von Steuerbord bei Kurs Nord
    pub fn set_wind(&mut self, tws: f64, twa: f64) {
        self.ground_wind = LogWind::from_twa(tws, twa).at_ref;
        self.wind.at_ref = self.current[0].wind_over_water(self.ground_wind);
    }

    pub fn set_controls(&mut self, flat: f64, red: f64, course: f64) {
        self.sim.controls = Controls { flat, red, course, ..self.sim.controls };
    }

    /// Trimm der Segelstreifen, je Groß, Fock und Code 0: Schot und Twist in rad, Wölbung in
    /// Sehnenlängen
    pub fn set_trim(&mut self, sheet: &[f64], twist: &[f64], camber: &[f64]) -> Result<(), String> {
        let all = |v: &[f64]| <[f64; 3]>::try_from(v).map_err(|_| "je drei Werte: Groß, Fock, Code 0".to_string());
        self.sim.controls.trim = SailTrim { sheet: all(sheet)?, twist: all(twist)?, camber: all(camber)? };
        Ok(())
    }

    /// Segelgarderobe: Vorliek des Groß, Fock und Code 0 ausgerollt, je 0…1. Läuft stetig dorthin
    pub fn set_sails(&mut self, main: f64, jib: f64, code0: f64) {
        self.set = [main, jib, code0];
    }

    /// Wie viel gerade steht: Groß, Fock, Code 0
    pub fn sail_set(&self) -> Vec<f64> {
        let c = &self.sim.controls;
        vec![c.reef, c.furl, c.code0]
    }

    /// Maschine: hält diese Fahrt durchs Wasser in m/s, soweit der Schub reicht; 0 = aus
    pub fn set_motor(&mut self, speed: f64) {
        self.motor = speed.max(0.0);
    }

    fn run_motor(&mut self, seconds: f64) {
        let gap = self.motor - self.sim.state.nu[0];
        if self.motor > 0.0 {
            self.throttle = (self.throttle + THROTTLE[1] * gap * seconds).clamp(0.0, MAX_THRUST);
            self.sim.controls.thrust = (self.throttle + THROTTLE[0] * gap).clamp(0.0, MAX_THRUST);
        } else {
            (self.throttle, self.sim.controls.thrust) = (0.0, 0.0);
        }
    }

    /// Ohne Überblenden: das Ziel gilt sofort
    pub fn skip_reefing(&mut self) {
        self.blend_sails(f64::INFINITY);
    }

    fn blend_sails(&mut self, seconds: f64) {
        let c = &mut self.sim.controls;
        for (now, (want, rate)) in
            [&mut c.reef, &mut c.furl, &mut c.code0].into_iter().zip(self.set.iter().zip(REEFING))
        {
            *now += (want - *now).clamp(-rate * seconds, rate * seconds);
        }
    }

    /// Bindereffs: verbliebenes Vorliek, vom ersten Reff an
    pub fn reefs(&self) -> Vec<f64> {
        self.sim.yacht.boat.main.reefs.clone()
    }

    /// Code 0: Hals vor O, Höhe Hals und Kopf, Unterliek; leer ohne Code 0
    pub fn code0(&self) -> Vec<f64> {
        self.sim.yacht.boat.code0.map_or(vec![], |c| vec![c.tack_x, c.tack, c.head, c.foot()])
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
        s.slow[0] = speed;
        self.sim.state = s;
        self.sim.time = 0.0;
        self.throttle = 0.0;
        self.blend_current(f64::INFINITY);
        self.drift = Vec3::ZERO;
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

    /// Je Segelstreifen (je 15 Groß, Fock, Code 0) fünf Werte: Vorliek, Höhe, Sehne,
    /// Sehnenwinkel, Zirkulation
    pub fn sails(&self) -> Vec<f64> {
        self.sim.sail_shape(&self.wind).into_iter().flatten().collect()
    }

    /// So weit ist die Großschot gerade über den Trimm hinaus gefiert, rad: Sie fliegt, wenn das Ruder nicht mehr hält
    pub fn eased(&self) -> f64 {
        self.sim.state.slow[5]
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
        self.blend_current(n as f64 * self.sim.dt);
        self.blend_sea(n as f64 * self.sim.dt);
        self.blend_sails(n as f64 * self.sim.dt);
        self.run_motor(n as f64 * self.sim.dt);
        for _ in 0..n {
            if self.sea.waves.is_empty() {
                self.sim.step(&FlatWater, &self.wind);
            } else {
                self.sim.step(&self.sea, &self.wind);
            }
        }
    }

    /// Als `Float64Array`, Reihenfolge siehe `fields()`
    pub fn snapshot(&self) -> Vec<f64> {
        if self.sea.waves.is_empty() {
            self.sim.snapshot(&FlatWater, &self.wind)
        } else {
            self.sim.snapshot(&self.sea, &self.wind)
        }
    }

    fn mesh(&self) -> Option<&Mesh> {
        self.sim.yacht.floating.as_ref().map(|f| &f.mesh)
    }

    pub fn fields() -> Vec<String> {
        SNAPSHOT_FIELDS.iter().chain(&Component::ALL.map(Component::label)).map(|s| s.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sim() -> WasmSim {
        let read = |p: &str| {
            std::fs::read_to_string(format!("{}/../../{p}", env!("CARGO_MANIFEST_DIR")))
                .unwrap_or_else(|e| panic!("{p}: {e}"))
        };
        let orc = ["main.dat", "jib.dat", "fcdmult.dat", "kheff.dat", "rrk.dat", "ORCi_Drag_Surfaces.csv"]
            .map(|f| read(&format!("data/orc/{f}")));
        let [a, b, c, d, e, f] = &orc;
        let foils = ["naca0020", "naca0010", "sail"].map(|f| read(&format!("foils/{f}.csv")));
        let mut s =
            WasmSim::new(&read("boats/obrigado.toml"), a, b, c, d, e, f, &foils[0], &foils[1], &foils[2], 4).unwrap();
        s.load_seakeeping(&read("boats/obrigado_seakeeping.csv")).unwrap();
        s.set_dt(0.01);
        s.set_wind(7.0, -1.2);
        s
    }

    /// Von einem Abschnitt der Route zum nächsten: alles gilt sofort
    #[test]
    fn jump_to_other_conditions() {
        let mut s = sim();
        s.set_sea(0.6, 3.5, 1.0, f64::INFINITY);
        s.skip_blend();
        s.reset(0.0, 2.5);
        assert_eq!(s.waves().len(), 5 * N_WAVES);
        s.step(100);
        s.set_sea(0.0, 3.0, 1.0, f64::INFINITY);
        s.skip_blend();
        s.reset(0.0, 2.5);
        assert!(s.waves().is_empty(), "noch {} Wellen", s.waves().len() / 5);
        s.step(100);
    }

    /// Motorfahrt ohne Segel: hält Fahrt und Kurs auch genau gegenan und im Seegang
    #[test]
    fn under_engine() {
        let at = |f: &str| WasmSim::fields().iter().position(|g| g == f).unwrap();
        for (wind, hs) in [(0.0, 0.0), (0.17, 0.5), (1.57, 0.5), (3.0, 0.0)] {
            let mut s = sim();
            s.set_wind(5.0, wind);
            s.set_sea(hs, 3.5, wind + std::f64::consts::PI, f64::INFINITY);
            s.set_sails(0.0, 0.0, 0.0);
            s.set_motor(2.83);
            s.skip_blend();
            s.skip_reefing();
            s.reset(0.0, 2.5);
            s.set_controls(1.0, 2.0, 0.0);
            let (mut speed, mut heel) = (0.0, 0.0);
            for i in 0..1200 {
                s.step(5);
                if i >= 800 {
                    let v = s.snapshot();
                    speed += v[at("speed")] / 400.0;
                    heel += v[at("heel")] / 400.0;
                }
            }
            let v = s.snapshot();
            let yaw = 2.0 * (v[at("qw")] * v[at("qz")] + v[at("qx")] * v[at("qy")]);
            println!(
                "Wind {wind}, Welle {hs}: {speed:.2} m/s, Lage {heel:.3} rad, Gier {yaw:.3}, Schub {:.0} N",
                s.throttle
            );
            assert!((speed - 2.83).abs() < 0.05, "Wind {wind}: {speed} m/s");
            assert!(heel.abs() < 0.09 && yaw.abs() < 0.15, "Wind {wind}: Lage {heel}, Gier {yaw}");
            assert!(s.throttle < MAX_THRUST);
        }
    }

    /// Nur Fock, das Groß ist geborgen
    #[test]
    fn jib_alone() {
        let mut s = sim();
        s.set_sails(0.0, 1.0, 0.0);
        s.skip_reefing();
        s.reset(0.0, 2.5);
        s.step(3000);
        let v = s.snapshot();
        assert!(v.iter().all(|x| x.is_finite()));
        let speed = WasmSim::fields().iter().position(|f| f == "speed").unwrap();
        assert!((1.5..4.0).contains(&v[speed]), "{} m/s", v[speed]);
    }
}
