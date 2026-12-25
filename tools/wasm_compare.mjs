// Plan 6.1: nativ gegen WASM, gleiche Zeitreihe innerhalb 1e-9.
// Vorher: siehe README, Abschnitt WASM. Aufruf aus dem Wurzelverzeichnis.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const { WasmSim } = createRequire(import.meta.url)("./pkg/sim_wasm.js");
const TOL = 1e-9;
const [HS, TP] = [1, 4];
const read = (p) => readFileSync(p, "utf8");
const orc = ["main.dat", "jib.dat", "fcdmult.dat", "kheff.dat", "rrk.dat", "ORCi_Drag_Surfaces.csv"];

let worst = 0;
for (const [tws, twa, flat, red, stage] of [[14, 52, 0.8, 2, 1], [20, -90, 0.87, 0.8, 1], [10, 52, 0.95, 2, 2], [10, 52, 0.95, 2, 3], [10, 60, 1, 2, 4], [12, 60, 1, 1.5, 5]]) {
  const SECONDS = stage === 5 ? 30 : 120;
  const csv = execFileSync("target/release/sailsim", [{ 1: "series", 2: "series-netz", 3: "series-6dof", 4: "series-segel", 5: "series-see" }[stage], tws, twa, flat, red, SECONDS, ...(stage === 5 ? [HS, TP] : [])].map(String), {
    encoding: "utf8", maxBuffer: 1 << 28,
  });
  const native = csv.trim().split("\n").slice(stage === 5 ? 0 : 1).map((l) => l.split(",").map(Number));
  const sim = new WasmSim(read("boats/yd41.toml"), ...orc.map((f) => read(`data/orc/${f}`)),
    read("foils/naca0020.csv"), read("foils/naca0010.csv"), read("foils/sail.csv"), Math.min(stage, 4));
  if (stage === 5) {
    sim.load_seakeeping(read("boats/yd41_seakeeping.csv"));
    // Einblenden in einem Schritt: ab hier derselbe Seegang wie nativ
    sim.set_sea(HS, TP, twa * (Math.PI / 180) + Math.PI, Infinity);
    sim.skip_blend();
  }
  sim.set_wind(tws * 0.5144, twa * (Math.PI / 180));
  sim.set_controls(flat, red, 0);
  if (native.length !== SECONDS * 10) throw new Error(`nur ${native.length} Zeilen`);
  let ms = 0;
  for (const row of native) {
    const t0 = performance.now();
    sim.step(20); // 20 · 5 ms = 0,1 s wie in der CLI
    ms += performance.now() - t0;
    const snap = sim.snapshot();
    if (snap.length !== row.length) throw new Error(`${snap.length} statt ${row.length} Werte`);
    row.forEach((v, i) => {
      const e = Math.abs(snap[i] - v) / Math.max(1, Math.abs(v));
      if (!(e <= TOL)) throw new Error(`t=${row[0]} Spalte ${i}: WASM ${snap[i]}, nativ ${v}`);
      worst = Math.max(worst, e);
    });
  }
  console.log(`TWS ${tws} TWA ${twa} Stufe M${stage}: ${native.length} Zeilen gleich, ${((SECONDS * 1000) / ms).toFixed(0)}-fache Echtzeit in WASM`);
}
console.log(`größte Abweichung ${worst}`);
