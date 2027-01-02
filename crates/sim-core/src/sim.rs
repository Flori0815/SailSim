//! Zeitschritt und Kraftbilanz je Komponente.
use crate::aero::orc::{Aero, AeroForces};
use crate::aero::strips::{Rig, SailGamma, SailSet, SailTrim, Sails, N_SAIL, SAILS};
use crate::boat::Boat;
use crate::body::*;
use crate::breaking::{roller, Roller};
use crate::control::{autopilot, ideal_helm_yaw_rate, mainsheet, wrap};
use crate::env::{WaterSurface, WindField, Z_REF};
use crate::foil::polar::Polar;
use crate::foil::strips::{rudder_rate, Gamma, Planform, Strips, N_STRIPS};
use crate::foil::Foil;
use crate::hull::floating::Floating;
use crate::hull::form::{HullForm, Resolution};
use crate::hull::immersion::{Plunge, Sections, Wet};
use crate::hull::running::Running;
use crate::hull::{Hydro, HydroForces};
use crate::interp::Linear;
use crate::math::*;
use crate::seakeeping::{Level, Memory, Seakeeping, N_MEMORY};
use crate::tables::OrcTables;
use crate::units::*;
use core::f64::consts::PI;
use libm::{atan2, cos, sin};

/// Plan Abschnitt 2: RK4, 5 ms.
pub const DEFAULT_DT: f64 = 0.005;

/// Gültigkeitsgrenze der linearen Seitenkraft. Die Referenz kennt keine Ablösung
/// und lässt höchstens 6° Abdrift zu (VPPMod._solve_point). Unterhalb von
/// `STALL_START` rechnet die Simulation exakt wie sie; bis `STALL_END` wird auf
/// reinen Querwiderstand überblendet, damit das Anfahren aus dem Stand sinnvoll
/// bleibt. Beide Winkel sind Setzungen und wirken nur transient; M3 ersetzt das
/// durch Streifen mit echter Ablösung.
const STALL_START: f64 = 15.0 * DEG;
const STALL_END: f64 = 30.0 * DEG;
/// Querwiderstand: voller Staudruck auf Lateralfläche, also Beiwert 1. Setzung,
/// kein Messwert, wirkt nur jenseits von `STALL_START`.
const CROSSFLOW_CD: f64 = 1.0;
/// Ab dieser Fahrt gilt die Bahnrichtung voll als Bezug, darunter zunehmend der
/// Kiel (im Stand ist die Bahn unbestimmt). Setzung, unter allen Polarpunkten.
const TRACK_SPEED: f64 = 1.0;
/// Glättung für Seegang, s. Restwiderstand folgt dem eigenen Wellensystem, nicht jeder
/// Orbitalbewegung (Plan 5.2). Setzung: etwa eine lange Begegnungsperiode; ohne Wirkung in
/// ruhigem Wasser im Gleichgewicht.
const SLOW: f64 = 5.0;
/// Die Momente aus Fahrt mal Impuls stammen aus der Streifentheorie. Sie gilt für Schwingungen, die schnell sind
/// gegen Fahrt durch Länge; gleichförmig gibt es diese Momente nicht. Grenze zwischen beidem: das Wasser strömt an
/// diesem Teil der Wasserlinie vorbei. Setzung, siehe docs/validierung.md.
const PASSING: f64 = 0.5;

fn smoothstep(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Component {
    Sails,
    Windage,
    HullFriction,
    AppendageFriction,
    Residuary,
    Induced,
    SideForce,
    CrossFlow,
    Hydrostatics,
    Weight,
    Radiation,
    SpeedStability,
    Crew,
    Munk,
    Keel,
    Rudder,
    StabilityFit,
    Main,
    Jib,
    Diffraction,
    Propulsion,
    Code0,
    WaveDrag,
    OwnWaves,
    Immersion,
    Breaking,
}

pub const N_COMP: usize = 26;

/// Wellen über einen Zeitschritt gehalten: an den Ecken des Netzes und an der Wasserlinie
struct Field {
    mesh: Vec<(f64, f64)>,
    levels: Vec<Level>,
    sections: Vec<SectionWave>,
    rollers: Vec<Roller>,
}

/// Ankommende Welle an einem Rumpfabschnitt
struct SectionWave {
    /// Wasser über der Konstruktionswasserlinie an Steuerbord und Backbord, ohne die Lage des Boots
    elevation: [f64; 2],
    /// Wasser auf der Mittellinie im Erdsystem
    velocity: Vec3,
    acceleration: Vec3,
}

/// Feste Felder von `Sim::snapshot`; danach je Komponente (längs N, nach Lee N,
/// krängendes Moment N·m) in der Reihenfolge von `Component::ALL`.
pub const SNAPSHOT_FIELDS: [&str; 23] = [
    "t", "x", "y", "z", "qw", "qx", "qy", "qz", "u", "v", "w", "p", "q", "r", "speed", "heel", "leeway", "awa", "aws",
    "rudder", "boom", "jib", "lee",
];

impl Component {
    pub const ALL: [Self; N_COMP] = [
        Self::Sails,
        Self::Windage,
        Self::HullFriction,
        Self::AppendageFriction,
        Self::Residuary,
        Self::Induced,
        Self::SideForce,
        Self::CrossFlow,
        Self::Hydrostatics,
        Self::Weight,
        Self::Radiation,
        Self::SpeedStability,
        Self::Crew,
        Self::Munk,
        Self::Keel,
        Self::Rudder,
        Self::StabilityFit,
        Self::Main,
        Self::Jib,
        Self::Diffraction,
        Self::Propulsion,
        Self::Code0,
        Self::WaveDrag,
        Self::OwnWaves,
        Self::Immersion,
        Self::Breaking,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Sails => "Segel",
            Self::Windage => "Windwiderstand Rumpf",
            Self::HullFriction => "Reibung Rumpf",
            Self::AppendageFriction => "Reibung Anhänge",
            Self::Residuary => "Restwiderstand",
            Self::Induced => "Induzierter Widerstand",
            Self::SideForce => "Seitenkraft",
            Self::CrossFlow => "Querwiderstand (nur >15° Abdrift)",
            Self::Hydrostatics => "Hydrostatik",
            Self::Weight => "Gewicht",
            Self::Radiation => "Wellendämpfung",
            Self::SpeedStability => "Lage und Stabilität in Fahrt",
            Self::Crew => "Crew",
            Self::Munk => "Munk-Moment Rumpf",
            Self::Keel => "Kiel (Streifen)",
            Self::Rudder => "Ruder (Streifen)",
            Self::StabilityFit => "GZ-Korrektur auf Vorgabe",
            Self::Main => "Groß (Streifen)",
            Self::Jib => "Fock (Streifen)",
            Self::Diffraction => "Beugung der Wellen",
            Self::Propulsion => "Propeller, Welle, Bugstrahltunnel",
            Self::Code0 => "Code 0 (Streifen)",
            Self::WaveDrag => "Zusatzwiderstand Seegang (nur Polaren)",
            Self::OwnWaves => "Eigene Wellen an der Wasserlinie",
            Self::Immersion => "Tiefes Eintauchen",
            Self::Breaking => "Brechende Wellen",
        }
    }
}

/// Schalter je Komponente. Abgeschaltete werden weiter berechnet und geloggt,
/// aber nicht summiert.
#[derive(Clone, Copy, Debug)]
pub struct Enabled([bool; N_COMP]);

impl Default for Enabled {
    /// Alles außer dem Munk-Moment. Die Referenz kennt es nicht; `Sim::new`
    /// schaltet es ab M3 ein.
    fn default() -> Self {
        let mut e = Self([true; N_COMP]);
        e.set(Component::Munk, false);
        e
    }
}

impl Enabled {
    pub fn get(&self, c: Component) -> bool {
        self.0[c as usize]
    }
    pub fn set(&mut self, c: Component, on: bool) {
        self.0[c as usize] = on;
    }
}

/// Boot mit allem, was sich während der Simulation nicht ändert.
#[derive(Clone, Debug)]
pub struct Yacht {
    pub boat: Boat,
    pub hydro: Hydro,
    pub aero: Aero,
    /// Rumpfnetz mit Gewicht; `None` = GZ-Kurve (Stufe A, M1)
    pub floating: Option<Floating>,
    /// Lage in Fahrt
    pub running: Option<Running>,
    /// Dämpfung Tauchen N·s/m und Stampfen N·m·s
    pub damping: [f64; 2],
    pub added_mass: Mat6,
    /// Anteil des Rumpfs daran. Nur er liefert ein Munk-Moment: bei Kiel und Ruder
    /// steckt es schon im Auftrieb am Viertelpunkt.
    pub hull_added_mass: Mat6,
    /// Kiel und Ruder als Traglinie (M3)
    pub strips: Option<Strips>,
    /// Segel als Traglinie (M4); `None` = ORC-Beiwerte
    pub sails: Option<Sails>,
    /// GZ-Vorgabe minus GZ des Netzes über der Krängung, m. Nur zum Vergleich mit
    /// der Referenz, deren Rumpfform unbekannt ist.
    pub gz_fit: Option<Linear>,
    /// Kiel und Ruder: Angriffspunkt und Zusatzmasse quer
    pub foil_mass: [(Vec3, f64); 2],
    /// M + A
    pub total_mass: Mat6,
    /// Strahlung und Beugung (M7); `None` = Dämpfung aus Lehr-Maßen
    pub sea: Option<Seakeeping>,
    /// Zusatzmasse der Rumpfabschnitte über der Eintauchung, zusammen mit `sea`
    pub sections: Option<Sections>,
}

impl Yacht {
    pub fn new(boat: Boat, tables: OrcTables) -> Self {
        let hydro = Hydro::new(&boat, &tables);
        let aero = Aero::new(&boat, &tables);
        let d = &boat.dynamics;
        let m = boat.hull.mass;
        let cog = Vec3::new(d.cog[0], d.cog[1], d.cog[2]);
        let rigid = rigid_mass(m, cog, [m * d.kxx * d.kxx, m * d.kyy * d.kyy, m * d.kzz * d.kzz]);
        let (hull_added_mass, added_mass) = added_mass(&boat, &hydro);
        let foil_mass =
            [(&boat.keel, d.keel_x, &hydro.keel), (&boat.rudder, d.rudder_x, &hydro.rudder)].map(|(f, x, h)| {
                let m = h.chords.iter().map(|c| RHO_WATER * PI * 0.25 * c * c * f.span / h.chords.len() as f64).sum();
                (Vec3::new(x, 0.0, boat.hull.tc + 0.5 * f.span), m)
            });
        let total_mass = core::array::from_fn(|i| add6(&rigid[i], &added_mass[i]));
        Self {
            boat,
            hydro,
            aero,
            floating: None,
            damping: [0.0; 2],
            running: None,
            added_mass,
            hull_added_mass,
            strips: None,
            sails: None,
            gz_fit: None,
            foil_mass,
            total_mass,
            sea: None,
            sections: None,
        }
    }

    /// Stufe M7: Strahlung mit Gedächtnis und Beugung statt fester Dämpfung. Die
    /// Zusatzmasse des Rumpfs gilt dann mit freier Oberfläche; das stationäre Munk-Moment
    /// bleibt beim Doppelkörper. Das Gleichgewicht in ruhigem Wasser ändert sich nicht.
    pub fn with_seakeeping(mut self, text: &str) -> Result<Self, String> {
        if self.floating.is_none() {
            return Err("Seegang braucht das Rumpfnetz".into());
        }
        let sea = Seakeeping::parse(text)?;
        let hull = HullForm::fit(&self.boat.hull, Resolution::default())?.hull;
        self.sections = Some(Sections::new(&hull, sea.added_mass[2][2]));
        for i in 0..6 {
            for j in 0..6 {
                let d = sea.added_mass[i][j] - self.hull_added_mass[i][j];
                self.added_mass[i][j] += d;
                self.total_mass[i][j] += d;
            }
        }
        self.damping = [0.0; 2];
        self.sea = Some(sea);
        Ok(self)
    }

    fn rollers(&self, water: &impl WaterSurface, pos: Vec3, q: Quat, t: f64) -> Vec<Roller> {
        let Some(sea) = &self.sea else { return vec![] };
        let at = |r: Vec3| {
            let p = pos + q.rotate(r);
            roller(water.components(), p.x, p.y, t)
        };
        sea.waterline_points().map(at).collect()
    }

    fn section_waves(&self, water: &impl WaterSurface, pos: Vec3, q: Quat, t: f64) -> Vec<SectionWave> {
        let Some(s) = &self.sections else { return vec![] };
        let at = |(i, x): (usize, f64)| {
            let elevation = [1.0, -1.0].map(|side| {
                let p = pos + q.rotate(Vec3::new(x, side * s.reach(i), 0.0));
                water.elevation(p.x, p.y, t)
            });
            let mut p = pos + q.rotate(Vec3::new(x, 0.0, 0.0));
            // An der Oberfläche: Der Abschnitt trifft dort auf das Wasser
            p.z = -0.5 * (elevation[0] + elevation[1]);
            SectionWave { elevation, velocity: water.velocity(p, t), acceleration: water.acceleration(p, t) }
        };
        s.stations().enumerate().map(at).collect()
    }

    /// Stufe M4: Segelstreifen statt ORC-Beiwerten, auf jeder Stufe des Rumpfs
    pub fn with_sails(mut self, polar: &str) -> Result<Self, String> {
        self.sails = Some(Sails::new(&self.boat, polar)?);
        Ok(self)
    }

    /// Stufe M2: Druckintegration über das Rumpfnetz statt GZ-Kurve. Der
    /// Schwerpunkt folgt aus GM und trimmfreier Schwimmlage.
    pub fn with_mesh(mut boat: Boat, tables: OrcTables) -> Result<Self, String> {
        let mesh = HullForm::fit(&boat.hull, Resolution::default())?.with_appendages(&boat);
        let mut f = Floating { mesh, mass: boat.hull.mass, cog: Vec3::ZERO };
        f.place_cog(boat.hull.gm)?;
        boat.dynamics.cog = [f.cog.x, f.cog.y, f.cog.z];
        let mut y = Self::new(boat, tables);
        // Dämpfungsgrad auf Steifigkeit und Masse inklusive Zusatzmasse bezogen
        let (kh, kp) = f.stiffness().ok_or("Boot schwimmt nicht")?;
        let d = &y.boat.dynamics;
        y.damping = [
            2.0 * d.heave_damping * (kh * y.total_mass[2][2]).sqrt(),
            2.0 * d.pitch_damping * (kp * y.total_mass[4][4]).sqrt(),
        ];
        y.running = Running::new(&f, y.boat.hull.lwl);
        y.floating = Some(f);
        Ok(y)
    }

    /// Stufe M3: Rumpfnetz, dazu Kiel und Ruder als Streifen, alle sechs
    /// Freiheitsgrade frei. `fit_gz` hebt die Stabilität auf die GZ-Vorgabe.
    pub fn with_strips(boat: Boat, tables: OrcTables, foils: [&str; 2], fit_gz: bool) -> Result<Self, String> {
        let mut y = Self::with_mesh(boat, tables)?;
        let b = &y.boat;
        let form = HullForm::fit(&b.hull, Resolution::default())?;
        let chord = |f: &crate::boat::FoilData, s: f64| f.chord_root + (f.chord_tip - f.chord_root) * s;
        let polar = |f: &crate::boat::FoilData, text| {
            // Seitenverhältnis mit Spiegelung wie `Foil::new`
            Polar::parse(text, 4.0 * f.span / (f.chord_root + f.chord_tip))
        };
        let (k, r, d) = (&b.keel, &b.rudder, &b.dynamics);
        y.strips = Some(Strips::new(
            &Planform {
                root: form.draft_at(&b.hull, d.keel_x),
                span: k.span,
                chord: &|s| chord(k, s),
                quarter_x: &|s| d.keel_x + 0.25 * chord(k, s) - k.sweep * (s - 0.5),
            },
            &Planform {
                root: form.draft_at(&b.hull, d.rudder_x),
                span: r.span,
                chord: &|s| chord(r, s),
                quarter_x: &|s| d.rudder_x + 0.25 * chord(r, s) - r.sweep * (s - 0.5),
            },
            [polar(k, foils[0])?, polar(r, foils[1])?],
        ));
        if let (Some(w), Some(s)) = (k.wings, &mut y.strips) {
            s.extend_keel(w.span_factor);
        }
        if fit_gz {
            let f = y.floating.as_ref().ok_or("kein Netz")?;
            let target = Linear::new(&b.hull.gz_heel_deg, &b.hull.gz_m)?;
            let deg: Vec<f64> = (0..=30).map(|i| 2.0 * i as f64).collect();
            let diff: Option<Vec<f64>> = deg.iter().map(|&a| Some(target.eval(a) - f.float_at(a * DEG)?.gz)).collect();
            y.gz_fit = Some(Linear::new(&deg, &diff.ok_or("Boot schwimmt gekrängt nicht")?)?);
        }
        y.hydro = y.hydro.without_foils();
        Ok(y)
    }
}

/// Zusatzmassen aus Potentialströmung, ohne freie Oberfläche (Doppelkörper).
/// Wirken nur auf das Einschwingen, nicht auf das Gleichgewicht.
///
/// Rumpf: halbe Ellipsen, je Länge ½ρπT² quer und ½ρπ(B/2)² senkrecht; Kiel und
/// Ruder: ebene Platte ρπ(c/2)² je Spannweite; längs: Rotationsellipsoid.
/// Newman, Marine Hydrodynamics (1977), Tab. 4.3; Lamb §114.
/// Annahme: Breite und Tiefgang parabolisch über die Länge.
fn added_mass(b: &Boat, hydro: &Hydro) -> (Mat6, Mat6) {
    let h = &b.hull;
    let mut a = [[0.0; 6]; 6];
    let r = (0.5 * h.bwl * h.tc).sqrt();
    add_mass_element(&mut a, spheroid_k1(0.5 * h.lwl, r) * RHO_WATER * h.volume, Vec3::ZERO, Vec3::X);
    const N: usize = 20;
    let dx = h.lwl / N as f64;
    for i in 0..N {
        let xi = (2 * i + 1) as f64 / N as f64 - 1.0;
        let (shape, x) = (1.0 - xi * xi, 0.5 * h.lwl * xi);
        let (t, hb) = (h.tc * shape, 0.5 * h.bwl * shape);
        add_mass_element(&mut a, 0.5 * RHO_WATER * PI * t * t * dx, Vec3::new(x, 0.0, 0.5 * t), Vec3::Y);
        add_mass_element(&mut a, 0.5 * RHO_WATER * PI * hb * hb * dx, Vec3::new(x, 0.0, 0.0), Vec3::Z);
    }
    let hull = a;
    for (foil, span, x) in
        [(&hydro.keel, b.keel.span, b.dynamics.keel_x), (&hydro.rudder, b.rudder.span, b.dynamics.rudder_x)]
    {
        add_foil_mass(&mut a, foil, span, x, h.tc);
    }
    (hull, a)
}

fn add_foil_mass(a: &mut Mat6, foil: &Foil, span: f64, x: f64, root: f64) {
    let n = foil.chords.len() as f64;
    for (i, c) in foil.chords.iter().enumerate() {
        let z = root + span * (i as f64 + 0.5) / n;
        add_mass_element(a, RHO_WATER * PI * 0.25 * c * c * span / n, Vec3::new(x, 0.0, z), Vec3::Y);
    }
}

/// Luft gegenüber einem Körperpunkt, in Körperachsen
fn air_flow<'a>(s: &'a State, t: f64, wind: &'a impl WindField) -> impl Fn(Vec3) -> Vec3 + 'a {
    let (v, w) = split(&s.nu);
    move |r| s.q.unrotate(wind.velocity(s.pos + s.q.rotate(r), t)) - v - w.cross(r)
}

pub type SimState = State;

impl State {
    pub fn at_rest() -> Self {
        Self::default()
    }
}

/// Wer steuert, sobald das Gieren frei ist
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Helm {
    /// Autopilot hält `course`
    Course,
    /// fester Ruderbefehl, rad
    Rudder(f64),
}

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub helm: Helm,
    /// Abflachung der Segel, 0,53…1
    pub flat: f64,
    /// Reffgrad: 2 = voll, 1 = kleinste Fock, darunter gerefftes Groß
    pub red: f64,
    /// Bindereff im Groß: verbliebenes Vorliek, wirkt zusätzlich zu `red`
    pub reef: f64,
    /// Fock und Code 0 ausgerollt, 1 = ganz, 0 = weg
    pub furl: f64,
    pub code0: f64,
    /// Wie schnell die Schoten dem scheinbaren Wind folgen, s: Zeitkonstante des Mittels, nach dem getrimmt wird
    /// (`State::slow[4]`). 0 = in jedem Augenblick bester Trimm, wie im VPP. Nur für ORC-Beiwerte
    pub trim_time: f64,
    /// Großschot in der Hand: Sie fliegt auf, wenn das Ruder das Anluven nicht mehr hält (`control::mainsheet`).
    /// Die Ausnahme vom langsamen Trimm. So weit ist sie gerade gefiert: `State::slow[5]`
    pub main_in_hand: bool,
    /// Schwankung des Winds am Segel längs und quer, m/s (Standardabweichung), die niemand austrimmt. Nur für
    /// stationäre Rechnungen: Die Segelkraft ist das Mittel darüber bei fester Schot
    pub flutter: [f64; 2],
    /// Trimm der Segelstreifen; `flat` wirkt dort nicht
    pub trim: SailTrim,
    /// Sollkurs der Bahn durchs Wasser, rad
    pub course: f64,
    /// Schub der Maschine nach vorn, N; greift wie die Widerstände vereinfacht in O an
    pub thrust: f64,
}

impl Controls {
    /// Trimm der Segelstreifen mit der gerade gefierten Großschot
    fn sheeted(&self, s: &State) -> SailTrim {
        let mut t = self.trim;
        t.sheet[0] = (t.sheet[0] + s.slow[5]).min(85.0 * DEG).max(self.trim.sheet[0]);
        t
    }
    pub fn sail_set(&self) -> SailSet {
        let r = SailSet::from(self.red);
        SailSet { main: r.main * self.reef, jib: self.furl, code0: self.code0, ..r }
    }
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            helm: Helm::Course,
            flat: 1.0,
            red: 2.0,
            reef: 1.0,
            furl: 1.0,
            code0: 0.0,
            trim_time: 0.0,
            main_in_hand: false,
            flutter: [0.0; 2],
            trim: SailTrim::default(),
            course: 0.0,
            thrust: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Output {
    /// Fahrt durchs Wasser, m/s
    pub speed: f64,
    /// Leeseite: +1 = Steuerbord, −1 = Backbord
    pub lee: f64,
    /// Krängung, positiv nach Lee
    pub heel: f64,
    /// Abdrift, positiv nach Lee
    pub leeway: f64,
    pub aero: AeroForces,
    pub hydro: HydroForces,
    /// Lasten je Komponente im Körpersystem um O
    pub loads: [Vec6; N_COMP],
    /// Dieselben in Bahnkoordinaten: längs, nach Lee, unten; dann Rollmoment
    /// (positiv krängend) Stampfmoment (positiv Bug hoch)
    /// und Giermoment (positiv nach Lee, also abfallend) im Körpersystem
    pub track_loads: [Vec6; N_COMP],
    /// Zwangsreaktionen: Vertikalkraft, Stampf- und Giermoment
    pub reactions: [f64; 3],
    pub accel: Vec6,
    /// Ableitungen der übrigen Zustände
    pub gamma_rate: Gamma,
    pub rudder_rate: f64,
    pub pilot_rate: f64,
    pub sail_rate: SailGamma,
    pub boom_rate: [f64; SAILS],
    pub memory_rate: Memory,
    pub slow_rate: [f64; 6],
}

#[derive(Clone, Copy, Debug)]
pub struct Settled {
    pub speed: f64,
    pub heel: f64,
    pub leeway: f64,
    /// Simulationszeit bis zum Gleichgewicht, s
    pub time: f64,
}

#[derive(Clone, Debug)]
pub struct Sim {
    pub yacht: Yacht,
    pub state: State,
    pub time: f64,
    pub dt: f64,
    pub controls: Controls,
    pub enabled: Enabled,
    pub locks: Locks,
    /// Mittlerer Zusatzwiderstand im Seegang, N. Nur für stationäre Rechnungen in glattem
    /// Wasser: im Zeitbereich steckt ein Teil davon schon in Druck und Beugung.
    pub wave_drag: f64,
}

impl Sim {
    /// Mit GZ-Kurve (M1) sind Tauchen, Stampfen und Gieren gesperrt, mit
    /// Rumpfnetz (M2) nur noch das Gieren, mit Streifen (M3) nichts.
    pub fn new(yacht: Yacht, state: State, dt: f64) -> Self {
        let curve = yacht.floating.is_none();
        let free = yacht.strips.is_some();
        let mut enabled = Enabled::default();
        enabled.set(Component::Munk, free);
        Self {
            yacht,
            state,
            time: 0.0,
            dt,
            controls: Controls::default(),
            enabled,
            locks: Locks { heave: curve, pitch: curve, yaw: !free },
            wave_drag: 0.0,
        }
    }

    pub fn step(&mut self, water: &impl WaterSurface, wind: &impl WindField) {
        let rig = self.rig(wind);
        // Der Wellendruck kostet am meisten und ändert sich langsam: einmal je Schritt, in
        // Zeitmitte an der vorausgerechneten Lage (Fehler zweiter Ordnung im Zeitschritt)
        let field = match &self.yacht.floating {
            Some(f) if !water.components().is_empty() => {
                let (h, (v, w)) = (0.5 * self.dt, split(&self.state.nu));
                let q = self.state.q;
                let mid = self.state.pos + q.rotate(v) * h;
                let (q, t) = (q.axpy(h, q.rate(w)).normalized(), self.time + h);
                let levels = self.yacht.sea.as_ref().map(|s| s.levels(water, mid, q, self.state.slow[0], t));
                Some(Field {
                    mesh: f.mesh.wave_field(mid, q, water, t),
                    levels: levels.unwrap_or_default(),
                    sections: self.yacht.section_waves(water, mid, q, t),
                    rollers: self.yacht.rollers(water, mid, q, t),
                })
            }
            _ => None,
        };
        let mut stage = 0;
        let next = rk4(&self.state, self.dt, |s| {
            let t = self.time + [0.0, 0.5, 0.5, 1.0][stage] * self.dt;
            stage += 1;
            let o = self.evaluate(s, t, water, wind, rig.as_ref(), field.as_ref());
            let mut d = s.derivative(o.accel);
            d.gamma = o.gamma_rate;
            d.rudder = o.rudder_rate;
            d.pilot = o.pilot_rate;
            d.sails = o.sail_rate;
            d.boom = o.boom_rate;
            d.memory = o.memory_rate;
            d.slow = o.slow_rate;
            d
        });
        self.state = next;
        self.time += self.dt;
    }

    pub fn output(&self, water: &impl WaterSurface, wind: &impl WindField) -> Output {
        self.output_with(water, wind, self.rig(wind).as_ref())
    }

    /// Wie `output` mit schon berechnetem Rigg
    pub fn output_with(&self, water: &impl WaterSurface, wind: &impl WindField, rig: Option<&Rig>) -> Output {
        self.evaluate(&self.state, self.time, water, wind, rig, None)
    }

    /// Rigg und Wirbeleinfluss zum jetzigen Zustand
    pub fn rig(&self, wind: &impl WindField) -> Option<Rig> {
        let (s, c) = (&self.state, &self.controls);
        Some(self.yacht.sails.as_ref()?.rig(c.sail_set(), &s.boom, &c.sheeted(s), air_flow(s, self.time, wind)))
    }

    /// Stationäre Zirkulation der Segel zum jetzigen Zustand
    pub fn settle_sails(&mut self, rig: &Rig, wind: &impl WindField) -> Option<()> {
        let (t, c) = (self.time, &self.controls);
        let mut gamma = self.state.sails;
        let s = &self.state;
        self.yacht.sails.as_ref()?.settle(rig, &mut gamma, &s.boom, &c.sheeted(s), air_flow(s, t, wind))?;
        self.state.sails = gamma;
        Some(())
    }

    /// Lage der Segelstreifen für die Anzeige, siehe `Sails::shape`
    pub fn sail_shape(&self, wind: &impl WindField) -> Vec<[f64; 5]> {
        let (s, c) = (&self.state, &self.controls);
        let Some(sails) = &self.yacht.sails else { return vec![] };
        sails.shape(c.sail_set(), &s.sails, &s.boom, &c.sheeted(s), air_flow(s, self.time, wind))
    }

    /// Setzt die Bäume in die Lage, die Wind und Schot vorgeben
    pub fn rest_booms(&mut self, wind: &impl WindField) {
        if let Some(sails) = &self.yacht.sails {
            let c = &self.controls;
            self.state.boom =
                sails.boom_rest(c.sail_set(), &c.sheeted(&self.state), air_flow(&self.state, self.time, wind));
        }
    }

    /// Schoten für den jetzigen scheinbaren Wind stellen, wirkt mit `trim_time`
    pub fn trim_now(&mut self, wind: &impl WindField) {
        self.state.slow[4] = self.output(&crate::env::FlatWater, wind).aero.awa.abs();
    }

    /// Rechnet, bis alle Beschleunigungen und Rollgeschwindigkeit verschwinden.
    pub fn settle(&mut self, water: &impl WaterSurface, wind: &impl WindField, max_time: f64) -> Option<Settled> {
        let start = self.time;
        let mut quiet = 0;
        while self.time - start < max_time {
            for _ in 0..(1.0 / self.dt).round() as usize {
                self.step(water, wind);
            }
            let o = self.output(water, wind);
            let moving = o.accel.iter().chain(&self.state.nu[3..]).any(|a| a.abs() > 1e-6);
            // Eine Rollumkehr allein reicht nicht: 5 s Ruhe verlangen
            quiet = if moving { 0 } else { quiet + 1 };
            if quiet >= 5 {
                return Some(Settled { speed: o.speed, heel: o.heel, leeway: o.leeway, time: self.time - start });
            }
        }
        None
    }

    /// Momentaufnahme als flache Zahlenreihe, siehe `SNAPSHOT_FIELDS`. Dient der
    /// Oberfläche und dem Vergleich nativ gegen WASM.
    pub fn snapshot(&self, water: &impl WaterSurface, wind: &impl WindField) -> Vec<f64> {
        let (s, o) = (&self.state, self.output(water, wind));
        let mut v = vec![self.time, s.pos.x, s.pos.y, s.pos.z, s.q.w, s.q.v.x, s.q.v.y, s.q.v.z];
        v.extend(s.nu);
        v.extend([o.speed, o.heel, o.leeway, o.aero.awa, o.aero.aws, s.rudder, s.boom[0], s.boom[1], o.lee]);
        for l in &o.track_loads {
            v.extend([l[0], l[1], l[3]]);
        }
        v
    }

    fn evaluate(
        &self,
        s: &State,
        t: f64,
        water: &impl WaterSurface,
        wind: &impl WindField,
        rig: Option<&Rig>,
        field: Option<&Field>,
    ) -> Output {
        let y = &self.yacht;
        let (v_body, w_body) = split(&s.nu);
        let (roll, _, yaw) = s.q.to_euler();
        let v_world = s.q.rotate(v_body);
        let level = |a: Vec3| Vec3::new(a.x, a.y, 0.0);

        // Horizontale Achsen: längs und quer zum Boot
        let fwd = Vec3::new(cos(yaw), sin(yaw), 0.0);
        let stb = Vec3::new(-sin(yaw), cos(yaw), 0.0);

        // Fahrt durchs Wasser an O
        let v_rel = level(v_world - water.velocity(s.pos, t));
        let speed = v_rel.norm();
        // Im Stand ist die Bahnrichtung unbestimmt: dann zählt der Kiel
        let along = if speed > 1e-9 { v_rel * (1.0 / speed) } else { fwd };
        let across = Vec3::new(-along.y, along.x, 0.0);
        let drift = atan2(along.dot(stb), along.dot(fwd));

        // Lee: Bootsseite, auf die der wahre Wind weht. +1 = Steuerbord
        let wind_ref = wind.velocity(s.pos + Vec3::new(0.0, 0.0, -Z_REF), t);
        let lee = if wind_ref.dot(stb) >= 0.0 { 1.0 } else { -1.0 };
        let heel = lee * roll;
        let leeway = lee * drift;
        let roll_rate = lee * w_body.x;

        // --- Luft. Die Referenz rechnet Windwinkel und Segelkräfte gegen die Bahn,
        // nicht gegen den Kiel. Außerhalb ihres Bereichs zählt der Kiel.
        let attached = |angle: f64| 1.0 - smoothstep((angle.abs() - STALL_START) / (STALL_END - STALL_START));
        let ref_drift = drift * attached(drift) * smoothstep(speed / TRACK_SPEED);
        let sail_fwd = fwd * cos(ref_drift) + stb * sin(ref_drift);
        let sail_lee = (stb * cos(ref_drift) - fwd * sin(ref_drift)) * lee;
        // Wind relativ zum Boot, quer in der Mastebene. Rollen bewegt das Segel
        // nach Lee und nimmt Wind weg (Rolldämpfung), Stampfen bewegt es vor und zurück.
        let mast_swing = s.q.rotate(w_body).dot(stb);
        let plan = y.aero.plan(self.controls.sail_set());
        let apparent = |z: f64| {
            let vt = wind.velocity(s.pos + Vec3::new(0.0, 0.0, -z), t);
            let rel = level(v_world - vt); // "woher"; über Grund, nicht durchs Wasser
            (rel.dot(sail_fwd) - mast_swing * z, -rel.dot(sail_lee) * cos(roll) - roll_rate * z)
        };
        let (at_sails, at_hull) = (apparent(plan.z_sails), apparent(plan.z_hull));
        let slow_trim = self.controls.trim_time > 0.0;
        let trimmed = slow_trim.then_some(s.slow[4]);
        let aero = if self.controls.flutter == [0.0; 2] {
            y.aero.forces_trimmed(&plan, at_sails, at_hull, self.controls.flat, trimmed, s.slow[5])
        } else {
            y.aero.mean_forces(&plan, at_sails, at_hull, self.controls.flat, self.controls.flutter)
        };

        // --- Wasser: Anströmung in Tiefe der Seitenkraft mit lokaler
        // Orbitalgeschwindigkeit; beim Krängen nach Lee schwingt der Kiel nach Luv.
        let depth = y.hydro.side_depth;
        let deep = s.pos + s.q.rotate(Vec3::Z * depth);
        let v_deep = v_world - water.velocity(deep, t);
        let v_lee = lee * v_deep.dot(stb) - roll_rate * depth;
        let foil_angle = atan2(v_lee, v_deep.dot(fwd));
        let hold = attached(foil_angle);
        let limit = |a: f64| a.clamp(-STALL_END, STALL_END) * hold;
        let tws = level(wind_ref).norm();
        let hydro = y.hydro.forces(speed, heel, limit(leeway), limit(foil_angle), Some(tws));
        let residuary = match y.sea {
            // aufrecht gerechnet ist der Restwiderstand außer über die Fahrt unabhängig vom Rest
            Some(_) => y.hydro.forces(s.slow[0], heel, 0.0, 0.0, None).residuary,
            None => hydro.residuary,
        };
        let crossflow = (1.0 - hold) * 0.5 * RHO_WATER * CROSSFLOW_CD * y.hydro.lateral_area() * v_lee * v_lee.abs();

        // --- Lasten: (längs, nach Lee, krängendes Moment)
        let ch = cos(heel);
        let munk = |a: &Mat6| {
            let (p, _) = split(&mul6(a, &join(v_body, Vec3::ZERO)));
            -v_body.cross(p)
        };
        // Stationär wirkt nur der waagerechte Anteil, und nur am Rumpf: bei Kiel und
        // Ruder steckt er im Auftrieb am Viertelpunkt. Den senkrechten (über die
        // Zusatzmasse beim Tauchen) gibt es bei waagerechter Fahrt nicht: gespiegelt
        // an der Wasseroberfläche heben sich Rumpf und Spiegelbild auf.
        let hull_munk = {
            let a = &y.hull_added_mass;
            // Mit Seegangsdaten enthält die Beugung schon den Anteil der Welle
            let v = if y.sea.is_some() { level(v_world) } else { v_rel };
            let n = -(a[1][1] - a[0][0]) * v.dot(fwd) * v.dot(stb);
            s.q.unrotate(Vec3::Z * n)
        };
        // Crew wechselt die Seite, während der Bug durch den Wind geht: unter 20°
        // Windwinkel ausgeblendet (Setzung), sonst spränge ihr Moment in der Wende
        let abeam = wind_ref.dot(stb).abs() / tws.max(1e-9);
        let crew = hydro.rm_crew * smoothstep(abeam / sin(20.0 * DEG));
        let sail_x = if y.strips.is_some() { y.boat.dynamics.sail_x } else { 0.0 };
        let across_lee = across * lee;
        let (sail, track, hull) = ((sail_fwd, sail_lee), (along, across_lee), (fwd, stb * lee));
        // Krängungskraft und Seitenkraft stehen senkrecht zur gekrängten
        // Mittschiffsebene, haben also auch einen senkrechten Anteil (nach unten
        // positiv). Letzte Spalte: Höhe des Angriffspunkts für das Stampfmoment;
        // die Widerstände greifen vereinfacht in O an.
        let sh = sin(heel);
        let gz = if y.floating.is_some() { 0.0 } else { -hydro.rm_gz };
        type Row = ((Vec3, Vec3), f64, f64, f64, f64);
        let row = |axes, ahead, normal, mx, z| -> Row { (axes, ahead, normal, mx, z) };
        let zce = aero.z_ce;
        let mut loads = [[0.0; 6]; N_COMP];
        for (c, ((ahead, to_lee), fx, normal, mx, z)) in [
            (Component::Sails, row(sail, aero.sail_drive, aero.sail_heel, aero.sail_heel * zce, zce)),
            (
                Component::Windage,
                row(sail, aero.windage_drive, aero.windage_heel, aero.windage_heel * zce, plan.z_hull),
            ),
            (Component::HullFriction, row(track, -hydro.hull_friction, 0.0, 0.0, 0.0)),
            (Component::AppendageFriction, row(track, -hydro.appendage_friction, 0.0, 0.0, 0.0)),
            (Component::Propulsion, row(track, -hydro.propulsion, 0.0, 0.0, 0.0)),
            (Component::WaveDrag, row(track, -self.wave_drag, 0.0, 0.0, 0.0)),
            (Component::Residuary, row(track, -residuary, 0.0, 0.0, 0.0)),
            (Component::Induced, row(track, -hydro.induced, 0.0, 0.0, 0.0)),
            (Component::SideForce, row(track, 0.0, -hydro.side, -hydro.rm_side, 0.0)),
            (Component::CrossFlow, row(hull, 0.0, -crossflow, crossflow * depth, 0.0)),
            (Component::Hydrostatics, row(track, 0.0, 0.0, gz, 0.0)),
            (Component::SpeedStability, row(track, 0.0, 0.0, -hydro.rm_speed, 0.0)),
            (Component::Crew, row(track, 0.0, 0.0, -crew, 0.0)),
        ] {
            let force = s.q.unrotate(ahead * fx + to_lee * (normal * ch) + Vec3::Z * (normal * sh));
            // nur Segel und Windwiderstand haben einen Hebel längs
            let x = match z > 0.0 {
                true if sail_x != 0.0 && c == Component::Sails => sail_x + aero.forward,
                true => sail_x,
                false => 0.0,
            };
            loads[c as usize] = join(force, Vec3::new(lee * mx, -z * force.x, x * force.y));
        }
        loads[Component::Propulsion as usize][0] += self.controls.thrust;
        loads[Component::Munk as usize] = join(Vec3::ZERO, hull_munk);
        let mut gamma_rate = [0.0; N_STRIPS];
        // Das eigene Wellensystem folgt der Fahrt, nicht dem Hin und Her in den Wellen
        let steady = if y.sea.is_some() { s.slow[0] } else { speed };
        let froude = steady.max(0.0) / libm::sqrt(G * y.boat.hull.lwl);
        if let Some(st) = &y.strips {
            let flow = |r: Vec3| v_body + w_body.cross(r) - s.q.unrotate(water.velocity(s.pos + s.q.rotate(r), t));
            let d = &y.boat.dynamics;
            let stern = d.stern_wave(froude, roll);
            let wet = |r: Vec3, dz: f64| {
                let p = s.pos + s.q.rotate(r);
                let own = if r.x < 0.5 * d.rudder_x { stern } else { 0.0 };
                ((p.z + own + water.elevation(p.x, p.y, t)) / dz + 0.5).clamp(0.0, 1.0)
            };
            let l = st.evaluate(&s.gamma, s.rudder, flow, wet, 4.0 * self.dt);
            loads[Component::Keel as usize] = l.load[0];
            loads[Component::Rudder as usize] = l.load[1];
            gamma_rate = l.gamma_rate;
        }
        let (mut sail_rate, mut boom_rate) = ([0.0; N_SAIL], [0.0; SAILS]);
        if let (Some(sails), Some(rig)) = (&y.sails, rig) {
            let c = &self.controls;
            let l = sails.evaluate(rig, &s.sails, &s.boom, &c.sheeted(s), air_flow(s, t, wind), 4.0 * self.dt);
            loads[Component::Sails as usize] = [0.0; 6];
            loads[Component::Main as usize] = l.load[0];
            loads[Component::Jib as usize] = l.load[1];
            loads[Component::Code0 as usize] = l.load[2];
            (sail_rate, boom_rate) = (l.gamma_rate, l.boom_rate);
        }
        if let (Some(fit), Some(f)) = (&y.gz_fit, &y.floating) {
            let deg = (roll.abs() / DEG).min(60.0);
            let m = f.mass * G * fit.eval(deg);
            loads[Component::StabilityFit as usize][3] = if roll > 0.0 { -m } else { m };
        }
        if let Some(f) = &y.floating {
            loads[Component::Hydrostatics as usize] = match field {
                Some(w) => f.mesh.pressure_in(s.pos, s.q, &w.mesh).load,
                None => f.mesh.pressure(s.pos, s.q, water, t).load,
            };
            let weight = s.q.unrotate(Vec3::Z * (f.mass * G));
            loads[Component::Weight as usize] = join(weight, f.cog.cross(weight));
            let down = |force: f64, moment: f64| join(s.q.unrotate(Vec3::Z * force), s.q.unrotate(stb * moment));
            if let Some(c) = &y.boat.crew {
                // Das Gewicht selbst steckt in der Masse, hier nur sein Hebel
                let i = Component::Crew as usize;
                loads[i] = add6(&loads[i], &down(0.0, -c.mass * G * c.x * cos(roll)));
            }
            if let Some(r) = &y.running {
                let [force, heeling, moment] = r.load(froude, roll);
                let i = Component::SpeedStability as usize;
                let side = if roll < 0.0 { -heeling } else { heeling };
                loads[i] = add6(&loads[i], &down(force, moment));
                loads[i] = add6(&loads[i], &join(Vec3::ZERO, s.q.unrotate(fwd * side)));
            }
            let pitch_rate = s.q.rotate(w_body).dot(stb);
            loads[Component::Radiation as usize] = join(
                s.q.unrotate(Vec3::Z * (-y.damping[0] * (v_world - water.velocity(s.pos, t)).z)),
                s.q.unrotate(stb * (-y.damping[1] * pitch_rate)),
            );
        }
        let (mut memory_rate, mut slow_rate) = ([0.0; N_MEMORY], [0.0; 6]);
        let mut plunge = Plunge::default();
        if let Some(sea) = &y.sea {
            let (radiated, rate) = sea.radiation(&s.memory, &s.nu);
            // Impuls quer zur Fahrt: Moment wie das Munk-Moment, hier für den Teil mit Gedächtnis. Der
            // stationäre Anteil steckt in den Kräften für glattes Wasser
            let along = sea.momentum(&s.memory);
            loads[Component::Radiation as usize] = radiated;
            loads[Component::Radiation as usize][4] += s.slow[0] * (along[2] - sea.still(2) * s.slow[3]);
            loads[Component::Radiation as usize][5] -= s.slow[0] * (along[1] - sea.still(1) * s.slow[2]);
            memory_rate = rate;
            let mut f = sea.diffraction(water.components(), (s.pos.x, s.pos.y, yaw), s.slow[0], t);
            // Kiel und Ruder: Zusatzmasse mal Beschleunigung des Wassers. Den Druck auf
            // ihr Volumen enthält schon die Druckintegration.
            for (r, m) in y.foil_mass {
                let a = s.q.unrotate(water.acceleration(s.pos + s.q.rotate(r), t));
                let side = Vec3::Y * (m * a.y);
                f = add6(&f, &join(side, r.cross(side)));
            }
            loads[Component::Diffraction as usize] = f;
            let (now_levels, now_sections, now_rollers);
            let (levels, waves, rollers) = match field {
                Some(w) => (&w.levels, &w.sections, &w.rollers),
                None => {
                    now_levels = sea.levels(water, s.pos, s.q, s.slow[0], t);
                    now_sections = y.section_waves(water, s.pos, s.q, t);
                    now_rollers = y.rollers(water, s.pos, s.q, t);
                    (&now_levels, &now_sections, &now_rollers)
                }
            };
            let own = sea.own(levels, &s.memory, s.slow[0]);
            loads[Component::OwnWaves as usize] = sea.waterline(s.pos, s.q, levels, &own);
            loads[Component::Breaking as usize] = sea.rollers(s.pos, s.q, &s.nu, levels, &own, rollers);
            // Munk-Moment des schwankenden Anstellwinkels. Stationär hebt es die Spiegelung
            // an der Oberfläche auf. Den Anteil der Welle enthält die Beugung.
            let w = v_body.z;
            let a = &sea.added_mass;
            // In unbegrenztem Wasser hebt der Drehimpuls m_z q w die Längskraft der mitdrehenden
            // Zusatzmasse im Mittel genau auf. An der Oberfläche leistet das die Strömung am
            // Rumpf nicht: die Terme zweiter Ordnung des Drucks sind dort klein
            // (docs/validierung.md, M7). Nur zusammen mit den eigenen Wellen vollständig.
            if sea.has_waterline() {
                loads[Component::OwnWaves as usize][0] += a[2][2] * w_body.y * v_body.z;
            }
            loads[Component::Munk as usize][4] += (a[2][2] - a[0][0]) * v_body.x * (w - s.slow[3]);
            // Gegen das Wasser: In langen Wellen heben sich die Anteile von Boot und Welle auf
            let lwl = y.boat.hull.lwl;
            let orbital = [0.25 * lwl, -0.25 * lwl]
                .map(|x| water.velocity(s.pos + s.q.rotate(Vec3::new(x, 0.0, 0.5 * y.boat.hull.tc)), t))
                .iter()
                .fold(Vec3::ZERO, |a, b| a + *b * 0.5);
            let rel = v_body - s.q.unrotate(orbital);
            let pass = s.slow[0].max(0.0) / (PASSING * lwl);
            slow_rate[..4].copy_from_slice(&[
                (speed - s.slow[0]) / SLOW,
                (w - s.slow[1]) / SLOW,
                (rel.y - s.slow[2]) * pass,
                (rel.z - s.slow[3]) * pass,
            ]);
            if let Some(sections) = &y.sections {
                let up = s.q.unrotate(Vec3::Z);
                let flow: Vec<f64> = waves.iter().map(|e| s.q.unrotate(e.velocity).z).collect();
                let xs: Vec<f64> = sections.stations().collect();
                let wet: Vec<Wet> = sections
                    .stations()
                    .zip(waves)
                    .enumerate()
                    .map(|(i, (x, e))| {
                        let (own, half) = (sea.own_at(&own, x), sections.reach(i));
                        let height = [1.0, -1.0].map(|side| s.pos.z + up.dot(Vec3::new(x, side * half, 0.0)));
                        Wet {
                            height: core::array::from_fn(|k| height[k] + e.elevation[k] + own[k]),
                            // Gleichförmige Fahrt mit Trimm taucht nicht ein
                            speed: v_body.z - w_body.y * x - flow[i] - s.slow[1],
                            water_accel: s.q.unrotate(e.acceleration).z,
                            gradient: {
                                let (lo, hi) = (i.saturating_sub(1), (i + 1).min(xs.len() - 1));
                                (flow[hi] - flow[lo]) / (xs[hi] - xs[lo])
                            },
                        }
                    })
                    .collect();
                plunge = sections.plunge(v_body.x, w_body.y, &wet);
                loads[Component::Immersion as usize] = plunge.load;
            }
        }
        if slow_trim {
            slow_rate[4] = (atan2(at_sails.1.abs(), at_sails.0) - s.slow[4]) / self.controls.trim_time;
        }
        let mut track_loads = [[0.0; 6]; N_COMP];
        let mut sum = [0.0; 6];
        for c in Component::ALL {
            let i = c as usize;
            let (force, moment) = split(&loads[i]);
            let w = s.q.rotate(force);
            track_loads[i] = [w.dot(along), w.dot(across_lee), w.z, lee * moment.x, moment.y, lee * moment.z];
            if self.enabled.get(c) {
                sum = add6(&sum, &loads[i]);
            }
        }

        // Coriolis ohne Munk-Anteil, der steht einzeln in der Bilanz
        let cor = add6(&kirchhoff(&y.total_mass, &s.nu), &join(Vec3::ZERO, munk(&y.added_mass)));
        let rhs = add6(&sum, &scale6(&cor, -1.0));

        let yaw_rate = ideal_helm_yaw_rate(yaw + ref_drift, self.controls.course);
        let mut mass = y.total_mass;
        if self.enabled.get(Component::Immersion) {
            for (m, p) in mass.iter_mut().flatten().zip(plunge.mass.iter().flatten()) {
                *m += p;
            }
        }
        let (accel, reactions) = constrained_accel(&mass, &rhs, s, &self.locks, yaw_rate);
        // Trägheit des zusätzlich mitgerissenen Wassers: steckt in der Masse, in der Bilanz als Kraft
        {
            let i = Component::Immersion as usize;
            loads[i] = add6(&loads[i], &scale6(&mul6(&plunge.mass, &accel), -1.0));
            let (force, moment) = split(&loads[i]);
            let w = s.q.rotate(force);
            track_loads[i] = [w.dot(along), w.dot(across_lee), w.z, lee * moment.x, moment.y, lee * moment.z];
        }

        let track = yaw + ref_drift;
        let (command, pilot_rate) = match self.controls.helm {
            Helm::Course => autopilot(track, self.controls.course, s.q.rotate(w_body).z, s.pilot),
            Helm::Rudder(a) => (a, 0.0),
        };
        if self.controls.main_in_hand {
            slow_rate[5] = mainsheet(s.slow[5], lee * s.rudder, lee * wrap(self.controls.course - track));
        }
        let steering = y.strips.is_some() && !self.locks.yaw;
        let (rudder_rate, pilot_rate) =
            if steering { (rudder_rate(command, s.rudder), pilot_rate) } else { (0.0, 0.0) };

        Output {
            speed,
            lee,
            heel,
            leeway,
            aero,
            hydro,
            loads,
            track_loads,
            reactions,
            accel,
            gamma_rate,
            rudder_rate,
            pilot_rate,
            sail_rate,
            boom_rate,
            memory_rate,
            slow_rate,
        }
    }
}
