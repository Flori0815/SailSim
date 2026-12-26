#![allow(dead_code)]
use sim_core::{boat::Boat, sim::Yacht, tables::OrcTables};
use std::{fs, path::PathBuf};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(rel: &str) -> String {
    let p = root().join(rel);
    fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e}. ORC-Tabellen fehlen? -> scripts/fetch_orc.sh", p.display()))
}

pub fn boat() -> Boat {
    Boat::from_toml(&read("boats/yd41.toml")).unwrap()
}

pub fn tables() -> OrcTables {
    OrcTables::parse(
        &read("data/orc/main.dat"),
        &read("data/orc/jib.dat"),
        &read("data/orc/fcdmult.dat"),
        &read("data/orc/kheff.dat"),
        &read("data/orc/rrk.dat"),
        &read("data/orc/ORCi_Drag_Surfaces.csv"),
    )
    .unwrap()
}

pub fn yacht() -> Yacht {
    Yacht::new(boat(), tables())
}

/// Stufe M2: Rumpfnetz statt GZ-Kurve
pub fn yacht_mesh() -> Yacht {
    Yacht::with_mesh(boat(), tables()).unwrap()
}

/// Stufe M3: Kiel und Ruder als Streifen, 6 DOF. `fit_gz`: GZ auf die Vorgabe
pub fn yacht_strips(fit_gz: bool) -> Yacht {
    let foils = [read("foils/naca0020.csv"), read("foils/naca0010.csv")];
    Yacht::with_strips(boat(), tables(), [&foils[0], &foils[1]], fit_gz).unwrap()
}

pub fn strips_of(b: &Boat) -> Yacht {
    let foils = [read("foils/naca0020.csv"), read("foils/naca0010.csv")];
    Yacht::with_strips(b.clone(), tables(), [&foils[0], &foils[1]], false).unwrap()
}

/// Stufe M4: Segelstreifen auf Rumpfstufe `y`
pub fn with_sails(y: Yacht) -> Yacht {
    y.with_sails(&read("foils/sail.csv")).unwrap()
}

/// Zeilen einer Referenz-CSV (Kommentar und Kopfzeile übersprungen).
pub fn csv(rel: &str) -> Vec<Vec<f64>> {
    read(rel)
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').map(|v| v.parse().unwrap()).collect())
        .collect()
}

#[track_caller]
pub fn close(name: &str, got: f64, want: f64, rel: f64, abs: f64) {
    let tol = abs.max(rel * want.abs());
    assert!((got - want).abs() <= tol, "{name}: {got} statt {want} (Toleranz {tol:e})");
}
