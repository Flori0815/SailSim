//! Trimm wie an Bord: Die Schot steht, die Crew folgt dem Mittel des Winds. Nur die Großschot fliegt sofort,
//! wenn das Ruder nicht mehr hält.
mod common;
use common::*;
use sim_core::aero::sheet;
use sim_core::boat::Boat;
use sim_core::env::{FlatWater, LogWind, WindField};
use sim_core::math::Vec3;
use sim_core::sim::{Sim, SimState, Yacht};
use sim_core::units::{DEG, REF_KNOT};

fn obrigado() -> Yacht {
    strips_of(&Boat::from_toml(&read("boats/obrigado.toml")).unwrap())
}

/// Wind, der von `from` bis `to` Sekunden auf das `k`-Fache steigt
struct Gust {
    base: LogWind,
    from: f64,
    to: f64,
    k: f64,
}

impl WindField for Gust {
    fn velocity(&self, p: Vec3, t: f64) -> Vec3 {
        let ramp = |x: f64| (x / 2.0).clamp(0.0, 1.0);
        self.base.velocity(p, t) * (1.0 + (self.k - 1.0) * (ramp(t - self.from) - ramp(t - self.to)))
    }
}

/// Im Trimm ändert die Kennlinie nichts, weit davon weg ziehen die Segel schlechter
#[test]
fn a_fixed_sheet_never_beats_perfect_trim_by_much() {
    for code0 in [false, true] {
        for trim in [25.0, 40.0, 60.0, 90.0] {
            let at = |off: f64| sheet::ratio(code0, trim, off);
            assert_eq!(at(0.0), [1.0, 1.0]);
            assert!(at(-20.0)[0] < 0.6, "killt nicht: {code0} {trim} {:?}", at(-20.0));
            let glide = |r: [f64; 2]| r[0] / r[1];
            assert!(glide(at(20.0)) < 0.6, "reißt nicht ab: {code0} {trim} {:?}", at(20.0));
        }
    }
}

/// Dreht der Wind schneller, als getrimmt wird, fehlt Vortrieb. Nach einigen Zeitkonstanten ist nachgetrimmt
#[test]
fn slow_hands_follow_a_wind_shift() {
    let y = obrigado();
    let mut s = Sim::new(y, SimState::at_rest(), 0.01);
    s.state.nu[0] = 3.0;
    s.controls.trim_time = 60.0;
    s.trim_now(&LogWind::from_twa(12.0 * REF_KNOT, 60.0 * DEG));
    let veered = LogWind::from_twa(12.0 * REF_KNOT, 80.0 * DEG);
    let drive = |s: &Sim| s.output(&FlatWater, &veered).aero.sail_drive;
    let late = drive(&s);
    s.trim_now(&veered);
    let trimmed = drive(&s);
    s.controls.trim_time = 0.0;
    let perfect = drive(&s);
    assert!((trimmed / perfect - 1.0).abs() < 1e-9);
    assert!(late < 0.95 * perfect, "{late} gegen {perfect}");
}

/// Das Mittel über Böen und Bewegung liegt unter dem Vortrieb bei ruhigem Wind, ohne Schwankung ist es derselbe
#[test]
fn flutter_costs_drive() {
    let y = obrigado();
    let plan = y.aero.plan(2.0);
    let wind = (7.0, 4.0);
    let at = |f: [f64; 2]| y.aero.mean_forces(&plan, wind, wind, 1.0, f).sail_drive;
    let still = y.aero.forces(&plan, wind, wind, 1.0).sail_drive;
    assert!((at([0.0; 2]) / still - 1.0).abs() < 1e-12);
    assert!(at([0.5, 0.5]) < still && at([1.0, 1.0]) < at([0.5, 0.5]));
}

/// Bö von 20 s bei vollen Segeln: mittleres Anluven und mittlere Krängung in Grad, wie weit die Großschot flog und
/// wo sie am Ende steht
fn gust(sails: bool, hand: bool) -> [f64; 4] {
    let (y, tws, k) = if sails { (with_sails(obrigado()), 16.0, 1.9) } else { (obrigado(), 14.0, 1.4) };
    let mut s = Sim::new(y, SimState::at_rest(), 0.01);
    (s.state.nu[0], s.controls.main_in_hand) = (3.5, hand);
    let wind = Gust { base: LogWind::from_twa(tws * REF_KNOT, 60.0 * DEG), from: 60.0, to: 80.0, k };
    s.controls.trim.sheet = [22.0 * DEG, 24.0 * DEG, 24.0 * DEG];
    s.trim_now(&wind.base);
    s.controls.trim_time = 60.0;
    let mut r = [0.0; 4];
    for i in 0..14000 {
        s.step(&FlatWater, &wind);
        if (6400..8000).contains(&i) {
            // Wind von Steuerbord, anluven dreht nach Steuerbord
            let e = s.state.q.to_euler();
            r[0] += e.2 / DEG / 1600.0;
            r[1] += e.0.abs() / DEG / 1600.0;
        }
        r[2] = r[2].max(s.state.slow[5] / DEG);
    }
    r[3] = s.state.slow[5] / DEG;
    r
}

/// Mit der Großschot in der Hand schießt das Boot nicht in den Wind, danach wird wieder dichtgeholt. Die mittlere
/// Krängung taugt nicht als Maß: Ein Boot, das anluvt, richtet sich dabei von selbst auf
#[test]
fn dumping_the_mainsheet_keeps_the_boat_from_rounding_up() {
    for sails in [false, true] {
        let (held, hand) = (gust(sails, false), gust(sails, true));
        println!("Streifen {sails}: fest {held:.1?}, in der Hand {hand:.1?}");
        assert_eq!(held[2], 0.0);
        assert!(held[0] > 15.0, "Bö zu schwach, das Boot luvt auch so nicht an: {held:?}");
        assert!(hand[2] > 20.0, "Großschot flog nicht: {hand:?}");
        assert!(hand[0] < 0.6 * held[0], "luvt trotzdem an: {hand:?} gegen {held:?}");
        assert!(hand[3] < 1.0, "nicht wieder dicht: {hand:?}");
    }
}
