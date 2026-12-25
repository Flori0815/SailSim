/** Nachrichten zwischen Oberfläche und Physik-Worker. Winkel in Grad, Wind in Knoten. */
export interface Controls {
  helm: "auto" | "hand";
  /** Sollkurs der Bahn durchs Wasser */
  course: number;
  /** positiv = dreht nach Steuerbord */
  rudder: number;
  /** Trimm folgt den optimierten Werten aus M4 */
  assist: boolean;
  /** Groß, Fock */
  sheet: [number, number];
  twist: [number, number];
  /** Prozent der Sehne */
  camber: [number, number];
  /** 2 = volle Segel, 1 = kleinste Fock, darunter gerefftes Groß */
  red: number;
  tws: number;
  /** Richtung, aus der der Wind kommt */
  twd: number;
  /** signifikante Wellenhöhe in m, 0 = glattes Wasser */
  hs: number;
  /** Spitzenperiode in s */
  tp: number;
  /** Richtung, aus der die Wellen kommen */
  sea: number;
  /** Wassertiefe in m */
  depth: number;
}

/** Ab dieser Tiefe rechnet der Kern mit tiefem Wasser */
export const DEEP = 50;
/** Kürzeste Periode zu einer Wellenhöhe: Steilheit Hs/Wellenlänge höchstens 1/20 (Setzung) */
export const steepest = (hs: number) => Math.sqrt((2 * Math.PI * 20 * hs) / 9.81);

/** Boot aus der Adresse, `?boot=obrigado` */
export const BOATS: [string, string][] = [["YD-41", "yd41"], ["Obrigado", "obrigado"]];

export type Trim = Pick<Controls, "sheet" | "twist" | "camber">;

export type ToWorker =
  | { type: "controls"; controls: Controls }
  | { type: "rate"; rate: number }
  | { type: "reset" }
  | { type: "enable"; index: number; on: boolean }
  | { type: "bench" };

export interface Hull {
  vertices: Float64Array;
  triangles: Uint32Array;
  /** erste Ecke von Kiel und Ruder */
  parts: Uint32Array;
}

export type FromWorker =
  | { type: "ready"; fields: string[]; hull: Hull; rig: Float64Array }
  | { type: "frame"; snapshot: Float64Array; sails: Float64Array; waves: Float64Array; trim: Trim; rate: number }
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
