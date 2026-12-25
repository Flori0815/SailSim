import table from "../../validation/m4_trim.csv?raw";
import { clamp, type Trim } from "./protocol";

/**
 * Trimmhilfe: interpoliert die in M4 je Windstärke und -winkel optimierten Trimms.
 * Jenseits von 135° öffnen die Schoten linear bis 85° bei 165° (Setzung); gerefft
 * wird von Hand.
 */
const rows = table
  .split("\n")
  .filter((l) => /^\d/.test(l))
  .map((l) => l.split(",").map(Number))
  .filter((r) => r[2] === 1);
const winds = [...new Set(rows.map((r) => r[0]))];
const angles = [...new Set(rows.map((r) => r[1]))];

function bracket(xs: number[], x: number): [number, number, number] {
  const v = clamp(x, xs[0], xs[xs.length - 1]);
  let i = 0;
  while (i < xs.length - 2 && v > xs[i + 1]) i++;
  return [i, i + 1, (v - xs[i]) / (xs[i + 1] - xs[i])];
}

export function assist(tws: number, twa: number, boom: number): Trim {
  const a = Math.abs(twa);
  const [w0, w1, fw] = bracket(winds, tws);
  const [a0, a1, fa] = bracket(angles, a);
  const at = (w: number, k: number, col: number) =>
    rows.find((r) => r[0] === winds[w] && r[1] === angles[k])![col];
  const value = (col: number) => {
    const lo = at(w0, a0, col) * (1 - fa) + at(w0, a1, col) * fa;
    const hi = at(w1, a0, col) * (1 - fa) + at(w1, a1, col) * fa;
    return lo * (1 - fw) + hi * fw;
  };
  const free = clamp((a - 135) / 30, 0, 1);
  const open = (s: number) => s + (85 - s) * free;
  // Halse: Steht der Baum in Luv, wird dichtgeholt, bis er übergeht
  const gybing = a > 120 && twa * boom > 0;
  return {
    sheet: gybing ? [10, 10] : [open(value(6)), open(value(7))],
    twist: [value(8), value(9)],
    camber: [value(10) * 100, value(11) * 100],
  };
}
