//! Jede Kraftkomponente gegen Python-VPP: 24 Gleichgewichtspunkte und 40
//! Zufallszustände daneben. Gleiche Formeln, also Rundungsfehler-Genauigkeit.
mod common;
use common::*;
use sim_core::units::{DEG, REF_KNOT};

#[test]
fn resistance_matches_reference() {
    let y = yacht();
    let rows = csv("validation/reference/yd41_resistance.csv");
    assert_eq!(rows.len(), 8);
    for r in rows {
        // Akzeptanz M1: 0,5 %. Gleiche Formeln erlauben aber 1e-9.
        let h = y.hydro.forces(r[0] * REF_KNOT, 0.0, 0.0, 0.0, None);
        close("Fn", h.froude, r[1], 1e-12, 0.0);
        close("Restwiderstand", h.residuary, r[2], 1e-9, 0.0);
        close("Reibung", h.hull_friction + h.appendage_friction, r[3], 1e-9, 0.0);
    }
}

#[test]
fn forces_match_reference() {
    let y = yacht();
    let rows = csv("validation/reference/yd41_forces.csv");
    assert_eq!(rows.len(), 64);
    for r in rows {
        let (tws, twa, v) = (r[0] * REF_KNOT, r[1] * DEG, r[2] * REF_KNOT);
        let (heel, leeway) = (r[3] * DEG, r[4] * DEG);
        let h = y.hydro.forces(v, heel, leeway, leeway, Some(tws));
        let c = |n: &str, got: f64, want: f64| close(&format!("{n} bei {:?}", &r[..7]), got, want, 1e-9, 1e-8);
        c("Restwiderstand", h.residuary, r[7]);
        c("Reibung", h.hull_friction + h.appendage_friction, r[8]);
        c("induziert", h.induced, r[9]);
        c("Seitenkraft", h.side, r[10]);
        c("GZ", h.rm_gz, r[11]);
        c("RM Fahrt", h.rm_speed, r[12]);
        c("RM Crew", h.rm_crew, r[13]);
        c("Fx", h.drag(), r[14]);
        c("Mx", h.righting(), r[16]);

        let a = y.aero.forces_steady(v, heel, tws, twa, r[5], r[6]);
        c("AWA", a.awa / DEG, r[17]);
        c("AWS", a.aws, r[18]);
        c("Aero Fx", a.sail_drive + a.windage_drive, r[19]);
        c("Aero Fy", a.side(heel), r[20]);
        c("Aero Mx", a.moment(), r[21]);
    }
}
