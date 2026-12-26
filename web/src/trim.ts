import table from "../../validation/m4_trim.csv?raw";
import code0Table from "../../validation/code0_trim.csv?raw";
import { clamp, type Trim, type Triple } from "./protocol";

/**
 * Trimmhilfe: interpoliert die in M4 je Windstärke und -winkel optimierten Trimms.
 * Jenseits von 135° öffnen die Schoten linear bis 85° bei 165° (Setzung); gerefft
 * wird von Hand. Mit Code 0 gelten dessen eigene Trimms der Obrigado.
 */
type Sails = "jib" | "code0" | "both";
/** tws, twa, Schoten, Twist, Wölbung je Groß, Fock, Code 0 */
type Row = [number, number, Triple, Triple, Triple];

const parse = (text: string) =>
  text
    .split("\n")
    .filter((l) => /^\d/.test(l))
    .map((l) => l.split(",").map(Number));
const three = (r: number[], i: number) => r.slice(i, i + 3) as Triple;
const zeros = parse(code0Table);
const code0Rows = (jib: number) =>
  zeros.filter((r) => r[2] === jib && r[3] === 1).map((r): Row => [r[0], r[1], three(r, 6), three(r, 9), three(r, 12)]);
const tables: Record<Sails, Row[]> = {
  jib: parse(table)
    .filter((r) => r[2] === 1)
    .map((r) => [r[0], r[1], [r[6], r[7], 14], [r[8], r[9], 12], [r[10], r[11], 0.12]]),
  code0: code0Rows(0),
  both: code0Rows(1),
};

function bracket(xs: number[], x: number): [number, number, number] {
  const v = clamp(x, xs[0], xs[xs.length - 1]);
  let i = 0;
  while (i < xs.length - 2 && v > xs[i + 1]) i++;
  return [i, i + 1, (v - xs[i]) / (xs[i + 1] - xs[i])];
}

export function assist(tws: number, twa: number, boom: number, set: Sails): Trim {
  const rows = tables[set];
  const winds = [...new Set(rows.map((r) => r[0]))];
  const angles = [...new Set(rows.map((r) => r[1]))];
  const a = Math.abs(twa);
  const [w0, w1, fw] = bracket(winds, tws);
  const [a0, a1, fa] = bracket(angles, a);
  const value = (col: 2 | 3 | 4) => {
    const at = (w: number, k: number) => rows.find((r) => r[0] === winds[w] && r[1] === angles[k])![col];
    const corners = [at(w0, a0), at(w0, a1), at(w1, a0), at(w1, a1)];
    const weights = [(1 - fw) * (1 - fa), (1 - fw) * fa, fw * (1 - fa), fw * fa];
    return [0, 1, 2].map((i) => corners.reduce((s, c, n) => s + weights[n] * c[i], 0)) as Triple;
  };
  const free = clamp((a - 135) / 30, 0, 1);
  // Halse: Steht der Baum in Luv, wird dichtgeholt, bis er übergeht
  const gybing = a > 120 && twa * boom > 0;
  return {
    sheet: gybing ? [10, 10, 10] : (value(2).map((s) => s + (85 - s) * free) as Triple),
    twist: value(3),
    camber: value(4).map((c) => c * 100) as Triple,
  };
}
