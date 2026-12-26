/** Oberfläche: Regler, Anzeigen, Kräfte. Die Physik läuft in worker.ts. */
import { BOATS, DEEP, DEG, KNOT, START, steepest, wrap, type Controls, type Flow, type FromWorker, type ToWorker, type Trim } from "./protocol";
import { Scene, type View } from "./scene";
import PhysicsWorker from "./worker?worker";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const num = (x: number, digits = 0) => {
  const s = x.toLocaleString("de-DE", { minimumFractionDigits: digits, maximumFractionDigits: digits });
  return /[1-9]/.test(s) ? s.replace("-", "−") : s.replace("-", "");
};
const compass = (a: number) => String(Math.round(((a % 360) + 360) % 360) % 360).padStart(3, "0");

const controls: Controls = structuredClone(START);

const asked = new URLSearchParams(location.search).get("boot");
const boat = BOATS.find(([, id]) => id === asked)?.[1] ?? BOATS[0][1];
const worker = new PhysicsWorker({ name: boat });
const send = (m: ToWorker) => worker.postMessage(m);
const push = () => send({ type: "controls", controls });

let scene: Scene | undefined;
try {
  scene = new Scene($<HTMLCanvasElement>("scene"));
} catch {
  notice("Dieser Browser zeigt kein WebGL. Regler und Kräfte funktionieren trotzdem.");
}

let snapshot: Float64Array | undefined;
let index: Record<string, number> = {};
let trim: Trim = controls;
/** Wind übers Wasser: ihn spürt das Boot, auf ihn beziehen sich TWA und Polare */
let flow: Flow = { current: [0, 0], moved: [0, 0], tws: controls.tws, twd: controls.twd, blocked: false };
let achieved = 0;
let rate = 1;

// ---- Bausteine ----

function el<K extends keyof HTMLElementTagNameMap>(tag: K, props: object = {}, ...kids: (Node | string)[]) {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids);
  return e;
}

function notice(text: string, ms = 0) {
  const n = $("notice");
  n.textContent = text;
  if (ms) setTimeout(() => n.textContent === text && (n.textContent = ""), ms);
}

/** Knopfreihe mit genau einer Auswahl */
function choice<T>(host: HTMLElement, options: [string, T][], start: T | undefined, pick: (v: T) => void) {
  const buttons = options.map(([label, v]) =>
    el("button", { type: "button", textContent: label, onclick: () => (set(v), pick(v)) }),
  );
  const set = (v: T | undefined) =>
    buttons.forEach((b, i) => b.setAttribute("aria-pressed", String(options[i][1] === v)));
  host.append(...buttons);
  set(start);
  return set;
}

interface Slider {
  root: HTMLElement;
  show(v: number): void;
}

function slider(label: string, [min, max, step]: number[], text: (v: number) => string, input: (v: number) => void): Slider {
  const out = el("output");
  const range = el("input", { type: "range", min: String(min), max: String(max), step: String(step) });
  const show = (v: number) => {
    if (range.valueAsNumber !== v) range.value = String(v);
    out.textContent = text(v);
    range.setAttribute("aria-valuetext", out.textContent);
  };
  range.oninput = () => {
    show(range.valueAsNumber);
    input(range.valueAsNumber);
  };
  range.setAttribute("aria-label", label);
  return { root: el("div", { className: "slider" }, el("span", {}, label), out, range), show };
}

const group = (title: string, ...kids: (Node | string)[]) => el("fieldset", {}, el("legend", {}, title), ...kids);

// ---- Regler ----

const deg = (v: number) => `${num(v)}°`;

const tws = slider("Stärke", [2, 25, 0.5], (v) => `${num(v, 1)} kn`, (v) => ((controls.tws = v), push()));
const twd = slider("Richtung, aus", [0, 359, 1], (v) => `${compass(v)}°`, (v) => ((controls.twd = v), push()));

const height = slider(
  "Höhe",
  [0, 3, 0.1],
  (v) => (v ? `${num(v, 1)} m` : "glatt"),
  (v) => {
    controls.hs = v;
    // Steilere Wellen brächen: die Periode wächst mit
    controls.tp = Math.max(controls.tp, Math.ceil(2 * steepest(v)) / 2);
    showSea();
  },
);
const period = slider("Periode", [2, 9, 0.5], (v) => `${num(v, 1)} s`, (v) => {
  controls.tp = v;
  controls.hs = Math.min(controls.hs, Math.floor(10 * (v / steepest(1)) ** 2) / 10);
  showSea();
});
const seaFrom = slider("Wellen aus", [0, 359, 1], (v) => `${compass(v)}°`, (v) => ((controls.sea = v), push()));
const depth = slider("Wassertiefe", [4, DEEP, 1], (v) => (v < DEEP ? `${num(v)} m` : "tief"), (v) => ((controls.depth = v), push()));
function showSea() {
  height.show(controls.hs);
  period.show(controls.tp);
  seaFrom.show(controls.sea);
  depth.show(controls.depth);
  push();
}

const drift = slider("Strom", [0, 4, 0.1], (v) => (v ? `${num(v, 1)} kn` : "keiner"), (v) => ((controls.drift = v), showCurrent()));
const setTo = slider("Setzt nach", [0, 359, 1], (v) => `${compass(v)}°`, (v) => ((controls.set = v), showCurrent()));
const currentHint = el("p", { className: "hint" });
function showCurrent() {
  drift.show(controls.drift);
  setTo.show(controls.set);
  setTo.root.hidden = currentHint.hidden = !controls.drift;
  push();
}

const course = slider("Sollkurs", [0, 359, 1], (v) => `${compass(v)}°`, (v) => ((controls.course = v), push()));
const rudder = slider(
  "Ruder",
  [-35, 35, 1],
  (v) => (v ? `${num(Math.abs(v))}° ${v > 0 ? "Stb" : "Bb"}` : "mittschiffs"),
  (v) => ((controls.rudder = v), push()),
);
const helmRow = el("div", { className: "group" });
const setHelm = choice<Controls["helm"]>(helmRow, [["Autopilot", "auto"], ["Hand", "hand"]], "auto", (v) => {
  // Übergabe ohne Ruck: Kurs und Ruder dort, wo das Boot gerade ist
  if (v === "auto") controls.course = Math.round(state().track);
  else controls.rudder = snapshot ? Math.round(snapshot[index.rudder] / DEG) : 0;
  helm(v);
});

function helm(v: Controls["helm"]) {
  controls.helm = v;
  controls.course = ((controls.course % 360) + 360) % 360;
  setHelm(v);
  course.root.hidden = courseSteps.hidden = v !== "auto";
  rudder.root.hidden = midships.hidden = v !== "hand";
  course.show(controls.course);
  rudder.show(controls.rudder);
  push();
}

const courseSteps = el(
  "div",
  { className: "row" },
  ...[-10, -1, 1, 10].map((d) =>
    el("button", {
      type: "button",
      textContent: `${d > 0 ? "+" : "−"}${Math.abs(d)}°`,
      onclick: () => ((controls.course += d), helm("auto")),
    }),
  ),
);
const midships = el(
  "div",
  { className: "row" },
  el("button", { type: "button", textContent: "Ruder mittschiffs", onclick: () => ((controls.rudder = 0), helm("hand")) }),
);
/** Gleicher Windwinkel auf dem anderen Bug */
const turn = el("button", {
  type: "button",
  textContent: "Wenden",
  onclick: () => {
    const c = controls.helm === "auto" ? controls.course : Math.round(state().track);
    controls.course = Math.round(flow.twd + wrap(flow.twd - c));
    helm("auto");
  },
});

const pair = (key: keyof Trim, k: 0 | 1 | 2, label: string, range: number[], text: (v: number) => string) => {
  const s = slider(label, range, text, (v) => {
    // Wer selbst zieht, trimmt selbst
    if (controls.assist) {
      Object.assign(controls, structuredClone({ sheet: trim.sheet, twist: trim.twist, camber: trim.camber }));
      controls.assist = assist.checked = false;
    }
    controls[key][k] = v;
    push();
  });
  return { ...s, key, k };
};
const percent = (v: number) => `${num(v, 1)} %`;
const trims = [
  pair("sheet", 0, "Großschot", [0, 85, 0.5], deg),
  pair("sheet", 1, "Fockschot", [8, 85, 0.5], deg),
  pair("sheet", 2, "Schot Code 0", [10, 85, 0.5], deg),
  pair("twist", 0, "Twist Groß", [0, 30, 0.5], deg),
  pair("twist", 1, "Twist Fock", [0, 30, 0.5], deg),
  pair("twist", 2, "Twist Code 0", [0, 30, 0.5], deg),
  pair("camber", 0, "Wölbung Groß", [4, 14, 0.5], percent),
  pair("camber", 1, "Wölbung Fock", [4, 16, 0.5], percent),
  pair("camber", 2, "Wölbung Code 0", [4, 16, 0.5], percent),
];
const assist = el("input", {
  type: "checkbox",
  checked: true,
  onchange: () => {
    if (!assist.checked) Object.assign(controls, structuredClone({ sheet: trim.sheet, twist: trim.twist, camber: trim.camber }));
    controls.assist = assist.checked;
    push();
  },
});
const showTrim = () => trims.forEach((s) => s.show(trim[s.key][s.k]));

const reefRow = el("div", { className: "group", role: "group", ariaLabel: "Groß" });
const reefs = (depths: number[]) =>
  choice(reefRow, [["Voll", 0], ...depths.map((_, i): [string, number] => [`${i + 1}. Reff`, i + 1])], controls.reef, (v) => ((controls.reef = v), push()));
const furl = slider(
  "Fock",
  [0, 1, 0.05],
  (v) => (v >= 1 ? "ganz ausgerollt" : v < 0.1 ? "eingerollt" : `${num(100 * v)} % ausgerollt`),
  (v) => ((controls.jib = v), push()),
);
const code0 = el("input", { type: "checkbox", onchange: () => ((controls.code0 = code0.checked), showSails()) });
const keepRow = el("div", { className: "group", role: "group", ariaLabel: "Fock hinter dem Code 0" });
choice(keepRow, [["Fock einrollen", false], ["Fock stehen lassen", true]], controls.keepJib, (v) => ((controls.keepJib = v), showSails()));
const code0Hint = el("p", { className: "hint" });

/** Welche Regler gerade etwas bewirken */
function showSails() {
  furl.show(controls.jib);
  keepRow.hidden = !controls.code0;
  const jib = !controls.code0 || controls.keepJib;
  furl.root.hidden = !jib;
  trims.forEach((t) => (t.root.hidden = t.k === 1 ? !jib : t.k === 2 && !controls.code0));
  push();
}
function showCode0(s: Float64Array) {
  const [awa, aws] = [Math.abs(s[index.awa]) / DEG, s[index.aws] / KNOT];
  // Einsatzbereich: UK Sailmakers, Cruising Code Zero für nicht überlappende Fock
  const text = code0.disabled
    ? "Für dieses Boot sind keine Maße hinterlegt."
    : controls.code0 && (aws > 16 || awa < 45 || awa > 110)
      ? `Außerhalb des Einsatzbereichs: gedacht für 45 bis 110° und bis 16 kn scheinbaren Wind, jetzt ${num(awa)}° und ${num(aws)} kn.`
      : "";
  if (code0Hint.textContent !== text) code0Hint.textContent = text;
}

const rateRow = el("div", { className: "group" });
choice(rateRow, [["Pause", 0], ["⅓×", 1 / 3], ["1×", 1], ["3×", 3], ["10×", 10]], 1, (v) => ((rate = v), send({ type: "rate", rate })));
const speed = el("p", { className: "hint", id: "rate" });
const bench = el("button", {
  type: "button",
  textContent: "Rechenleistung messen",
  onclick: () => {
    bench.disabled = true;
    benchOut.textContent = "Misst, etwa 3 Sekunden …";
    send({ type: "bench" });
  },
});
const benchOut = el("p", { className: "hint", id: "bench", role: "status" });

const boatRow = el("div", { className: "group" });
choice(boatRow, BOATS, boat, (id) => (location.search = `?boot=${id}`));
const boatHint = el("p", {
  className: "hint",
  textContent: boat === "obrigado" ? "Kielflügel, Stabilität, Propellernabe und Bugstrahltunnel sind geschätzt. Die Trimmhilfe stammt von der YD-41, mit Code 0 von der Obrigado selbst. Die Maße des Code 0 sind geschätzt." : "",
});

const raw = el("input", { type: "checkbox", onchange: () => scene && (scene.calculation = raw.checked) });

$("controls").append(
  group("Boot", boatRow, boatHint),
  group("Steuern", helmRow, course.root, courseSteps, rudder.root, midships, el("div", { className: "row" }, turn)),
  Object.assign(group("Wahrer Wind", tws.root, twd.root), { className: "wind" }),
  group(
    "Seegang",
    height.root,
    period.root,
    seaFrom.root,
    depth.root,
    el("p", {
      className: "hint",
      textContent: "Höhe und Periode des Spektrums, einzelne Wellen werden bis doppelt so hoch. Die Bremswirkung der Wellen ist eher zu klein.",
    }),
  ),
  group("Strömung", drift.root, setTo.root, currentHint),
  group(
    "Segel",
    el("p", {}, "Groß"),
    reefRow,
    furl.root,
    el("label", { className: "check" }, code0, "Code 0 setzen"),
    code0Hint,
    keepRow,
  ),
  group("Trimm", el("label", { className: "check" }, assist, "Trimmhilfe"), el("p", { className: "hint" }, "Rechnet mit vollen Segeln. Gerefft bitte von Hand nachtrimmen."), ...trims.map((t) => t.root)),
  group(
    "Darstellung",
    el("label", { className: "check" }, raw, "Rechenmodell zeigen"),
    el("p", {
      className: "hint",
      textContent: "Rumpfnetz und Wellen, mit denen gerechnet wird. Bootsdetails, Bugwelle, Schaum und Gischt sind nur Bild und wirken nicht auf das Boot.",
    }),
  ),
  group(
    "Zeit",
    rateRow,
    speed,
    el("div", { className: "row" }, el("button", { type: "button", textContent: "Neu starten", onclick: () => send({ type: "reset" }) }), bench),
    benchOut,
  ),
  el("a", { href: "./lizenzen.txt", textContent: "Lizenzen" }),
);
tws.show(controls.tws);
twd.show(controls.twd);
showSails();
showSea();
showCurrent();
showTrim();
helm("auto");

// Blickrichtung relativ zum Boot, damit „Von Luv“ auch nach der Wende stimmt
const cameras: [string, () => number, View?][] = [
  ["Von Lee", () => flow.twd + 180],
  ["Von Luv", () => flow.twd],
  ["Von achtern", () => state().yaw + 180],
  ["Bug", () => state().yaw + 62 * Math.sign(wrap(flow.twd + 180 - state().yaw)), "bow"],
  ["An Bord", () => state().yaw + 180, "aboard"],
];
$("cameras").append(
  ...cameras.map(([textContent, at, mode]) => el("button", { type: "button", textContent, onclick: () => scene?.view(at(), mode) })),
);

// ---- Anzeigen ----

/** Kiel- und Bahnrichtung in Grad */
function state() {
  const s = snapshot;
  if (!s) return { yaw: controls.course, track: controls.course };
  const yaw = Math.atan2(2 * (s[4] * s[7] + s[5] * s[6]), 1 - 2 * (s[6] ** 2 + s[7] ** 2)) / DEG;
  return { yaw, track: yaw + (s[index.lee] * s[index.leeway]) / DEG };
}

const gauge = (label: string, unit: string) => {
  const v = document.createTextNode("–");
  $("gauges").append(el("div", {}, el("dt", {}, label), el("dd", {}, v, el("small", {}, unit))));
  return v;
};
const gauges = {
  speed: gauge("Fahrt", " kn"),
  course: gauge("Kurs", "°"),
  heel: gauge("Krängung", "°"),
  leeway: gauge("Abdrift", "°"),
  twa: gauge("TWA", "°"),
  awa: gauge("AWA", "°"),
  aws: gauge("AWS", " kn"),
  rudder: gauge("Ruder", "°"),
  sog: gauge("FüG", " kn"),
  cog: gauge("KüG", "°"),
};
Object.entries(gauges).forEach(([k, v]) => (v.parentElement!.id = `g-${k}`));

function showGauges(s: Float64Array) {
  const { track } = state();
  const f = (k: string) => s[index[k]];
  const twa = wrap(flow.twd - track);
  const set = (t: Text, v: string) => t.data !== v && (t.data = v);
  set(gauges.speed, num(f("speed") / KNOT, 1));
  set(gauges.course, compass(track));
  set(gauges.heel, num(f("heel") / DEG, 1));
  set(gauges.leeway, num(f("leeway") / DEG, 1));
  set(gauges.twa, num(twa));
  // Vorzeichen wie TWA: positiv von Steuerbord
  set(gauges.awa, num(-f("lee") * Math.abs(f("awa") / DEG)));
  set(gauges.aws, num(f("aws") / KNOT, 1));
  set(gauges.rudder, num(f("rudder") / DEG));
  const [cn, ce] = flow.current;
  const moving = Math.hypot(cn, ce) > 0.02;
  gauges.sog.parentElement!.parentElement!.hidden = gauges.cog.parentElement!.parentElement!.hidden = !moving;
  if (moving) {
    const [n, e] = [f("speed") * Math.cos(track * DEG) + cn, f("speed") * Math.sin(track * DEG) + ce];
    set(gauges.sog, num(Math.hypot(n, e) / KNOT, 1));
    set(gauges.cog, compass(Math.atan2(e, n) / DEG));
  }
  const text = `Übers Wasser weht der Wind mit ${num(flow.tws, 1)} kn aus ${compass(flow.twd)}°, darauf bezieht sich TWA. Die Tonnen liegen vor Anker.${flow.blocked ? " Wellen dieser Periode kommen gegen den Strom nicht an, sie brechen vorher. Das Wasser bleibt hier glatt." : ""}`;
  if (currentHint.textContent !== text) currentHint.textContent = text;
  const label = Math.abs(twa) > 90 ? "Halsen" : "Wenden";
  if (turn.textContent !== label) turn.textContent = label;
  speed.textContent =
    rate === 0 ? "Angehalten" : `Läuft mit ${num(achieved, 1)}-facher Echtzeit${achieved < 0.9 * rate ? ", mehr schafft dieses Gerät nicht" : ""}`;
}

// ---- Kräfte ----

const MEASURES = [
  { unit: "N", hint: "Newton in Fahrtrichtung. Rechts: treibt an. Links: bremst.", small: 1 },
  { unit: "N", hint: "Newton quer zur Fahrt. Rechts: nach Lee. Links: nach Luv.", small: 1 },
  { unit: "N·m", hint: "Moment in Newtonmeter. Rechts: krängt. Links: richtet auf.", small: 10 },
];
let measure = 0;
const scales = [0, 0, 0];

interface Row {
  tr: HTMLTableRowElement;
  bar: HTMLElement;
  value: HTMLElement;
  on: boolean;
  /** hat zu Längs, Quer, Krängend je beigetragen */
  seen: boolean[];
}
let rows: Row[] = [];
let total: Row;

function row(label: string, toggle?: (on: boolean) => void): Row {
  const bar = el("i");
  const value = el("td");
  const id = `c-${label.replace(/\W+/g, "-")}`;
  const r: Row = { tr: el("tr"), bar, value, on: true, seen: [false, false, false] };
  const box = el("input", { type: "checkbox", checked: true, id });
  box.onchange = () => {
    r.on = box.checked;
    r.tr.classList.toggle("off", !r.on);
    toggle?.(r.on);
  };
  r.tr.append(
    el("td", {}, ...(toggle ? [box] : [])),
    el("th", { scope: "row", title: label }, toggle ? el("label", { htmlFor: id }, label) : label),
    el("td", {}, el("div", { className: "bar" }, bar)),
    value,
  );
  return r;
}

choice($("measure"), [["Längs", 0], ["Quer", 1], ["Krängend", 2]], 0, (v) => {
  measure = v;
  showMeasure();
  if (snapshot) showForces(snapshot);
});
function showMeasure() {
  $("measure-hint").textContent = `${MEASURES[measure].hint} Ohne Haken rechnet die Komponente nicht mit.`;
  $("unit").textContent = MEASURES[measure].unit;
}
showMeasure();

function buildForces(labels: string[]) {
  rows = labels.map((l, i) => row(l, (on) => send({ type: "enable", index: i, on })));
  rows.forEach((r) => (r.tr.hidden = true));
  total = row("Summe");
  total.tr.className = "sum";
  $("rows").append(...rows.map((r) => r.tr), total.tr);
}

/** Nächste runde Zahl 1, 2, 5 · 10ⁿ */
function round(x: number) {
  const p = 10 ** Math.floor(Math.log10(x));
  return p * [1, 2, 5, 10].find((m) => m * p >= x)!;
}

function showForces(s: Float64Array) {
  const first = Object.keys(index).length - rows.length;
  const at = (i: number, m: number) => s[first + 3 * i + m];
  // Nur Komponenten, die zu dieser Größe je etwas beitragen; einmal da, bleiben sie stehen
  rows.forEach((r, i) => {
    MEASURES.forEach((m, k) => (r.seen[k] ||= Math.abs(at(i, k)) > m.small));
    r.tr.hidden = !r.seen[measure];
  });
  const v = rows.map((_, i) => at(i, measure));
  const peak = Math.max(...v.map(Math.abs), 1);
  // Der Maßstab wächst sofort und schrumpft erst bei deutlich kleineren Werten
  if (peak > scales[measure] || peak < 0.3 * scales[measure]) scales[measure] = round(peak);
  const draw = (r: Row, x: number) => {
    r.bar.className = x < 0 ? "minus" : "plus";
    r.bar.style.width = `${Math.min(50, (50 * Math.abs(x)) / scales[measure])}%`;
    r.value.textContent = num(x);
  };
  rows.forEach((r, i) => r.tr.hidden || draw(r, v[i]));
  draw(total, rows.reduce((a, r, i) => a + (r.on ? v[i] : 0), 0));
}

// ---- Nachrichten ----

worker.onmessage = (e: MessageEvent<FromWorker>) => {
  const m = e.data;
  if (m.type === "ready") {
    index = Object.fromEntries(m.fields.map((f, i) => [f, i]));
    buildForces(m.fields.slice(index.lee + 1));
    scene?.build(m.hull, m.rig);
    if (scene) notice("");
    // Das ausführliche Modell ist groß und kommt nach, bis dahin steht das Rechennetz da
    if (scene && boat === "obrigado")
      import("./obrigado/boat").then(
        (b) => scene.dress(b.obrigado()),
        () => notice("Das ausführliche Bootsmodell konnte nicht geladen werden. Gezeigt wird das Rechennetz.", 8000),
      );
    // Nur wer Maße hinterlegt hat, kann reffen und den Code 0 setzen
    reefs(m.rig.reefs);
    code0.disabled = !m.rig.code0.length;
    showSails();
  } else if (m.type === "frame") {
    ({ snapshot, trim, flow } = m);
    achieved = m.rate;
    scene?.update(m.snapshot, m.sails, m.waves, trim.camber, m.set, snapshot[index.rudder], snapshot[index.boom], flow);
  } else if (m.type === "bench") {
    bench.disabled = false;
    benchOut.textContent = `Bis ${num(m.factor, 1)}-fache Echtzeit (${num(m.fine, 1)}-fach mit halbem Zeitschritt)`;
    benchOut.dataset.factor = String(m.factor);
  } else if (m.type === "diverged") {
    notice("Die Rechnung ist instabil geworden und startet neu.", 6000);
  } else {
    notice(`Start fehlgeschlagen: ${m.message}. Die Segeltabellen kommen von GitHub, dafür braucht es Internet. Bitte neu laden.`);
  }
};
worker.onerror = (e) => notice(`Der Rechenkern ist abgestürzt: ${e.message}. Bitte neu laden.`);

let slow = 0;
function frame(now: number) {
  scene?.render(snapshot, flow.tws, flow.twd);
  // Zahlen fünfmal je Sekunde, sonst sind sie nicht lesbar
  if (snapshot && now - slow > 200) {
    slow = now;
    showGauges(snapshot);
    showForces(snapshot);
    if (controls.assist) showTrim();
    showCode0(snapshot);
  }
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
