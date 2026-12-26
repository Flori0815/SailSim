/**
 * Abschnitte einer geplanten Route aus dem Link des Törnplaners:
 *   ?boot=obrigado#titel=Kiel → Marstal&i=0&route=<Abschnitt>_<Abschnitt>…
 * Je Abschnitt 15 Werte mit Komma, Reihenfolge wie in `Leg`. Der Link kommt von außen, darum wird alles geprüft.
 */
import { clamp, DEG, wrap, type Controls } from "./protocol";

/** Segelstellungen des Planers, siehe polars/README.md */
const SAILS: Record<string, [name: string, reef: number, jib: number, code0: boolean]> = {
  voll: ["Groß voll, Fock", 0, 1, false],
  reff1: ["1. Reff, Fock voll", 1, 1, false],
  reff1_fock80: ["1. Reff, Fock 80 %", 1, 0.8, false],
  reff2_fock80: ["2. Reff, Fock 80 %", 2, 0.8, false],
  reff2_fock60: ["2. Reff, Fock 60 %", 2, 0.6, false],
  reff2_fock40: ["2. Reff, Fock 40 %", 2, 0.4, false],
  code0: ["Groß voll, Code 0", 0, 1, true],
  fock: ["Nur Fock", -1, 1, false],
  motor: ["Motor", 0, 1, false],
};

export interface Leg {
  /** s seit 1970 */
  start: number;
  end: number;
  sail: string;
  /** Wind über Grund, kn und woher; Böen kn */
  tws: number;
  twd: number;
  gust: number;
  /** Wind übers Wasser zum Kurs, + von Steuerbord */
  twa: number;
  hs: number;
  tp: number;
  sea: number;
  drift: number;
  set: number;
  /** Was der Planer erwartet: Fahrt durchs Wasser, über Grund, Krängung */
  stw: number;
  sog: number;
  heel: number;
}
const FIELDS = ["start", "end", "sail", "tws", "twd", "gust", "twa", "hs", "tp", "sea", "drift", "set", "stw", "sog", "heel"] as const;

export interface Route {
  title: string;
  legs: Leg[];
  at: number;
}

/** null: kein Link vom Planer. Wirft, wenn er beschädigt ist */
export function fromHash(hash: string): Route | null {
  const q = new URLSearchParams(hash.slice(1));
  const code = q.get("route");
  if (code === null) return null;
  // Der Unterstrich steht auch in Segelnamen wie reff1_fock80, ein Abschnitt beginnt aber immer mit der Uhrzeit
  const legs = code.split(/_(?=\d)/).map((part) => {
    const v = part.split(",");
    const leg = Object.fromEntries(FIELDS.map((f, i) => [f, f === "sail" ? v[i] : v[i] ? Number(v[i]) : NaN])) as unknown as Leg;
    if (v.length !== FIELDS.length || !Object.hasOwn(SAILS, leg.sail) || FIELDS.some((f) => f !== "sail" && !Number.isFinite(leg[f]))) throw new Error("Der Link zur Route ist unvollständig");
    return leg;
  });
  return { title: (q.get("titel") ?? "").slice(0, 120), legs, at: clamp(Math.trunc(Number(q.get("i"))) || 0, 0, legs.length - 1) };
}
export const toHash = (r: Route) => `#${new URLSearchParams({ titel: r.title, i: String(r.at) })}&route=${r.legs.map((l) => FIELDS.map((f) => l[f]).join(",")).join("_")}`;

export const sailName = (l: Leg) => SAILS[l.sail][0];

/** Wo die Regler enden, dazu die Polare des Planers */
export const RANGE = { tws: [2, 35], hs: [0, 4], tp: [2, 11], drift: [0, 4] } as const;
/** Höher segelt die Obrigado nicht sinnvoll (Setzung); betrifft nur Abschnitte unter Motor */
const CLOSE = 45;
const compass = (a: number) => ((Math.round(a) % 360) + 360) % 360;

/** Regler für einen Abschnitt, `gust`: in der Böe statt im Mittelwind */
export function settings(l: Leg, gust: boolean): Partial<Controls> {
  const within = (k: keyof typeof RANGE, v: number) => clamp(v, RANGE[k][0], RANGE[k][1]);
  const [tws, drift] = [within("tws", gust ? Math.max(l.tws, l.gust) : l.tws), within("drift", l.drift)];
  // Kurs aus dem Windwinkel im Mittelwind: In der Böe steuert der Autopilot denselben Kurs weiter
  const mean = within("tws", l.tws);
  const wind = [0, 1].map((k) => {
    const part = k ? Math.sin : Math.cos;
    return mean * part(l.twd * DEG) + drift * part(l.set * DEG);
  });
  const twa = closeMotor(l) ? CLOSE * (l.twa < 0 ? -1 : 1) : l.twa;
  const [, reef, jib, code0] = SAILS[l.sail];
  return {
    ...{ helm: "auto", assist: true, reef, jib, code0, keepJib: false, tws, twd: compass(l.twd) },
    ...{ course: compass(Math.atan2(wind[1], wind[0]) / DEG - twa) },
    ...{ hs: within("hs", l.hs), tp: within("tp", l.tp), sea: compass(l.sea), drift, set: compass(l.set) },
  };
}
export const closeMotor = (l: Leg) => l.sail === "motor" && Math.abs(wrap(l.twa)) < CLOSE;
