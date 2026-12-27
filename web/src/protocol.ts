export type Triple = [number, number, number];

/** Nachrichten zwischen Oberfläche und Physik-Worker. Winkel in Grad, Wind in Knoten. */
export interface Controls {
  helm: "auto" | "hand";
  /** Sollkurs der Bahn durchs Wasser */
  course: number;
  /** positiv = dreht nach Steuerbord */
  rudder: number;
  /** Trimm folgt den optimierten Werten aus M4 */
  assist: boolean;
  /** Groß, Fock, Code 0 */
  sheet: Triple;
  twist: Triple;
  /** Prozent der Sehne */
  camber: Triple;
  /** Bindereff im Groß: 0 = voll, sonst Nummer des Reffs, −1 = geborgen (per Link oder unter Maschine) */
  reef: number;
  /** Fock ausgerollt, 0…1 */
  jib: number;
  code0: boolean;
  /** Fock bleibt hinter dem Code 0 stehen */
  keepJib: boolean;
  /** Maschine: Fahrt durchs Wasser, die sie hält, kn; 0 = aus */
  motor: number;
  tws: number;
  /** Richtung, aus der der Wind kommt; beides über Grund */
  twd: number;
  /** signifikante Wellenhöhe in m, 0 = glattes Wasser */
  hs: number;
  /** Spitzenperiode in s */
  tp: number;
  /** Richtung, aus der die Wellen kommen */
  sea: number;
  /** Wassertiefe in m */
  depth: number;
  /** Strom in Knoten und Richtung, in die er setzt */
  drift: number;
  set: number;
}

/** Ab dieser Tiefe rechnet der Kern mit tiefem Wasser */
export const DEEP = 50;
/** Kürzeste Periode zu einer Wellenhöhe: Steilheit Hs/Wellenlänge höchstens 1/20 (Setzung) */
export const steepest = (hs: number) => Math.sqrt((2 * Math.PI * 20 * hs) / 9.81);

/** Regler beim Öffnen der Seite */
export const START: Controls = {
  helm: "auto",
  course: 310,
  rudder: 0,
  assist: true,
  sheet: [5, 11, 14],
  twist: [12, 15, 12],
  camber: [12, 12, 12],
  reef: 0,
  jib: 1,
  code0: false,
  keepJib: false,
  motor: 0,
  tws: 10,
  twd: 0,
  hs: 0,
  tp: 4,
  sea: 0,
  depth: DEEP,
  drift: 0,
  set: 90,
};

/** Boot aus der Adresse, `?boot=obrigado` */
export const BOATS: [string, string][] = [["YD-41", "yd41"], ["Obrigado", "obrigado"]];

export type Trim = Pick<Controls, "sheet" | "twist" | "camber">;

export type ToWorker =
  | { type: "controls"; controls: Controls }
  | { type: "rate"; rate: number }
  | { type: "reset" }
  | { type: "enable"; index: number; on: boolean }
  | { type: "bench" };

export interface Rig {
  /** Mast, Baumhöhe, Topp, Baumlänge, J, Fock unten und oben, Ruder, siehe `WasmSim.rig` */
  lines: Float64Array;
  reefs: number[];
  /** Hals vor O, Höhe Hals und Kopf, Unterliek; leer ohne Code 0 */
  code0: number[];
}

/** Strömung und Wind, wie ihn das Boot auf dem bewegten Wasser hat */
export interface Flow {
  /** Strom nach Nord und Ost, m/s */
  current: [number, number];
  /** Weg des Wassers über Grund, m */
  moved: [number, number];
  /** kn und Grad, woher */
  tws: number;
  twd: number;
  /** Die eingestellten Wellen kommen gegen den Strom nicht an */
  blocked: boolean;
}

export interface Hull {
  vertices: Float64Array;
  triangles: Uint32Array;
  /** erste Ecke von Kiel und Ruder */
  parts: Uint32Array;
}

export type FromWorker =
  | { type: "ready"; fields: string[]; hull: Hull; rig: Rig }
  | { type: "frame"; snapshot: Float64Array; sails: Float64Array; waves: Float64Array; trim: Trim; set: number[]; flow: Flow; eased: number; rate: number }
  | { type: "bench"; factor: number; fine: number }
  | { type: "diverged" }
  | { type: "error"; message: string };

export const KNOT = 1852 / 3600;
export const DEG = Math.PI / 180;

/** Winkel nach (−180, 180] */
export const wrap = (a: number) => {
  const x = ((a % 360) + 360) % 360;
  return x > 180 ? x - 360 : x;
};
export const clamp = (x: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, x));
