//! Physikkern der Segelyacht-Simulation.
//!
//! Ohne I/O, ohne Threads, ohne Zeitabfrage. Intern nur SI und Radiant.
//! Welt: NED (x Nord, y Ost, z unten). Körper: x vorn, y Steuerbord, z unten,
//! Ursprung O in Mitte LWL, Mittschiffsebene, Ruhewasserlinie.
pub mod aero;
pub mod boat;
pub mod body;
pub mod breaking;
pub mod control;
pub mod current;
pub mod env;
pub mod foil;
pub mod hull;
pub mod interp;
pub mod math;
pub mod seakeeping;
pub mod sim;
pub mod tables;
pub mod trim;
pub mod units;
pub mod waves;
