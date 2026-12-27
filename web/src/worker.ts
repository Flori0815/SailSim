/** Physik mit festem Zeitschritt. Rechnet unabhängig von der Bildrate. */
import obrigado from "../../boats/obrigado.toml?raw";
import yd41 from "../../boats/yd41.toml?raw";
import keel from "../../foils/naca0020.csv?raw";
import rudder from "../../foils/naca0010.csv?raw";
import sail from "../../foils/sail.csv?raw";
import yd41Sea from "../../boats/yd41_seakeeping.csv?raw";
import obrigadoSea from "../../boats/obrigado_seakeeping.csv?raw";
import init, { WasmSim } from "./pkg/sim_wasm";
import wasmUrl from "./pkg/sim_wasm_bg.wasm?url";
import { DEEP, DEG, KNOT, START, wrap, type Controls, type Flow, type FromWorker, type ToWorker, type Triple } from "./protocol";
import { assist } from "./trim";

// Der Name des Workers trägt die Wahl des Boots
const [boat, seakeeping] = self.name === "obrigado" ? [obrigado, obrigadoSea] : [yd41, yd41Sea];

/** 10 ms: der Halbierungstest (docs/validierung.md) zeigt, dass das reicht */
const DT = 0.01;
const TICK_MS = 16;
/** Rechenzeit je Takt; was nicht hineinpasst, verfällt und die Zeitraffung sinkt */
const BUDGET_MS = 30;
const START_SPEED = 2.5;

// Die Tabellen liegen nicht im Repo (Rechte unklar), sondern kommen von ihrer Quelle.
const ORC_FILES = ["orc/main.dat", "orc/jib.dat", "fcdmult.dat", "kheff.dat", "rrk.dat", "ORCi_Drag_Surfaces.csv"];
const ORC_SOURCE =
  "https://raw.githubusercontent.com/marinlauber/Python-VPP/9b9fe8f3f63d902a1df207691109e42932d0a9bb/src/python_vpp/dat/";

const post = (m: FromWorker, transfer: Transferable[] = []) => self.postMessage(m, { transfer });

let sim: WasmSim;
let controls: Controls | undefined;
let index: Record<string, number> = {};
let rate = 1;
let owed = 0;
let blocked = false;
let last = 0;
const spent: { real: number; sim: number }[] = [];

async function orcFile(path: string): Promise<string> {
  // Der Bordserver des Plotters (Repo Sailrouting) liefert die Seite unter /sailsim/ und hat die Tabellen schon geholt
  const board = self.location.pathname.startsWith("/sailsim/");
  if (board || import.meta.env.DEV || self.location.hostname === "localhost") {
    const local = await fetch(`${board ? "/sailsim" : ""}/orc/${path.split("/").pop()}`).catch(() => undefined);
    if (local?.ok) return local.text();
  }
  const r = await fetch(ORC_SOURCE + path);
  if (!r.ok) throw new Error(`${path}: ${r.status}`);
  return r.text();
}

function create(orc: string[]): WasmSim {
  const [a, b, c, d, e, f] = orc;
  const s = new WasmSim(boat, a, b, c, d, e, f, keel, rudder, sail, 4);
  s.load_seakeeping(seakeeping);
  s.set_dt(DT);
  return s;
}

function flow(s: WasmSim): Flow {
  const f = s.flow();
  return { current: [f[0], f[1]], moved: [f[2], f[3]], tws: f[4] / KNOT, twd: f[5] / DEG, blocked };
}

/** Wie schnell die Crew holt und fiert, Grad je s, und wie träge sie einem gesteuerten Kurs folgt, s. Setzungen */
const HAUL = 5;
const EASE = 15;
const FOLLOW = 8;
let angle: number | null = null;

/**
 * Überträgt die Regler. Die Trimmhilfe stellt die Schoten auf Wind und Sollkurs, nicht auf jedes Gieren in den
 * Wellen, und nur so schnell, wie Hände das können. `seconds`: seit dem letzten Mal, ohne Angabe sofort
 */
function steer(s: WasmSim, c: Controls, seconds = Infinity) {
  s.set_wind(c.tws * KNOT, c.twd * DEG);
  s.set_current(c.drift * KNOT, c.set * DEG);
  blocked = !s.set_sea(c.hs, c.tp, (c.sea + 180) * DEG, c.depth < DEEP ? c.depth : Infinity) && c.hs > 0;
  s.set_controls(1, 2, c.course * DEG);
  const code0 = c.code0 && s.code0().length > 0;
  s.set_sails(c.reef < 0 ? 0 : c.reef ? (s.reefs()[c.reef - 1] ?? 1) : 1, code0 && !c.keepJib ? 0 : c.jib, code0 ? 1 : 0);
  s.set_motor(c.motor * KNOT);
  if (c.helm === "auto") s.helm_course();
  else s.helm_rudder(c.rudder * DEG);
  // Ist das Groß geborgen, liegt der Baum dichtgeholt in der Mitte; gehalst wird nach der Fock
  const stowed = c.reef < 0;
  if (c.assist) {
    const snap = s.snapshot();
    const wind = flow(s);
    const track = Math.atan2(2 * (snap[4] * snap[7] + snap[5] * snap[6]), 1 - 2 * (snap[6] ** 2 + snap[7] ** 2)) / DEG;
    const drift = (snap[index.lee] * snap[index.leeway]) / DEG;
    const twa = c.helm === "auto" ? wrap(wind.twd - c.course) : wrap(wind.twd - track - drift);
    // Von Hand gesteuert: dem Mittel der letzten Sekunden nach
    angle = angle === null || c.helm === "auto" ? twa : wrap(angle + wrap(twa - angle) * Math.min(1, seconds / FOLLOW));
    const want = assist(wind.tws, angle, snap[stowed ? index.jib : index.boom] / DEG, code0 ? (c.keepJib ? "both" : "code0") : "jib");
    const by = (now: Triple, to: Triple) => now.map((v, i) => Math.max(v - HAUL * seconds, Math.min(v + EASE * seconds, to[i]))) as Triple;
    Object.assign(c, want, { sheet: by(c.sheet, want.sheet), twist: by(c.twist, want.twist) });
  }
  if (stowed) c.sheet[0] = 0;
  const rad = (v: Triple) => new Float64Array(v.map((x) => x * DEG));
  s.set_trim(rad(c.sheet), rad(c.twist), new Float64Array(c.camber.map((x) => x / 100)));
}

function reset() {
  if (!controls) return;
  angle = null;
  steer(sim, controls);
  sim.skip_blend();
  sim.skip_reefing();
  sim.reset(controls.course * DEG, START_SPEED);
  owed = 0;
}

function tick() {
  const now = performance.now();
  const real = Math.min(now - last, 200) / 1000;
  last = now;
  if (!controls) return;
  owed += real * rate;
  let done = 0;
  while (owed >= DT && performance.now() - now < BUDGET_MS) {
    // Regler und Trimmhilfe alle 50 ms Simulationszeit
    const n = Math.min(5, Math.floor(owed / DT));
    steer(sim, controls, n * DT);
    sim.step(n);
    owed -= n * DT;
    done += n * DT;
  }
  if (owed >= DT) owed = 0;
  spent.push({ real, sim: done });
  if (spent.length > 60) spent.shift();
  const sum = spent.reduce((a, b) => ({ real: a.real + b.real, sim: a.sim + b.sim }));

  const snapshot = sim.snapshot();
  if (!snapshot.every(Number.isFinite)) {
    post({ type: "diverged" });
    reset();
    return;
  }
  const sails = sim.sails();
  const waves = sim.waves();
  const { sheet, twist, camber } = controls;
  post({ type: "frame", snapshot, sails, waves, trim: { sheet, twist, camber }, set: [...sim.sail_set()], flow: flow(sim), eased: sim.eased() / DEG, rate: sum.sim / sum.real }, [
    snapshot.buffer,
    sails.buffer,
    waves.buffer,
  ]);
}

/** Sekunden Simulation je Sekunde Rechenzeit, bei 10 und 5 ms Schritt */
function bench(orc: string[]) {
  const run = (dt: number) => {
    const s = create(orc);
    s.set_dt(dt);
    const c = structuredClone(controls ?? START);
    steer(s, c);
    s.skip_blend();
    s.skip_reefing();
    s.reset(c.course * DEG, START_SPEED);
    s.step(200);
    const t = performance.now();
    let n = 0;
    while (performance.now() - t < 1500) {
      steer(s, c);
      s.step(5);
      n += 5;
    }
    s.free();
    return (n * dt * 1000) / (performance.now() - t);
  };
  post({ type: "bench", factor: run(DT), fine: run(DT / 2) });
  last = performance.now();
}

async function main() {
  const [, ...orc] = await Promise.all([init({ module_or_path: wasmUrl }), ...ORC_FILES.map(orcFile)]);
  sim = create(orc);
  const fields = WasmSim.fields();
  index = Object.fromEntries(fields.map((f, i) => [f, i]));
  self.onmessage = (e: MessageEvent<ToWorker>) => {
    const m = e.data;
    if (m.type === "controls") {
      const first = !controls;
      controls = m.controls;
      if (first) reset();
    } else if (m.type === "rate") rate = m.rate;
    else if (m.type === "reset") reset();
    else if (m.type === "enable") sim.enable(m.index, m.on);
    else bench(orc);
  };
  const hull = { vertices: sim.hull_vertices(), triangles: sim.hull_triangles(), parts: sim.hull_parts() };
  const rig = { lines: sim.rig(), reefs: [...sim.reefs()], code0: [...sim.code0()] };
  post({ type: "ready", fields, hull, rig });
  last = performance.now();
  setInterval(tick, TICK_MS);
}

main().catch((e) => post({ type: "error", message: String(e?.message ?? e) }));
