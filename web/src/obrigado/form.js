// Grundform der Obrigado (Dehler 37 Cruising, Flügelkiel).
// Bootskoordinaten in Metern: x = nach vorn ab Heck, y = nach Steuerbord, z = nach oben ab Wasserlinie.
// Kurven abgegriffen aus Seiten-, Decks- und Spantriss (Yachting World 1/1995, manuals/Dehler 37 CWS Test.pdf).

export function kurve(pts) {                       // monotone kubische Interpolation
  const n = pts.length, d = [], m = [];
  for (let i = 0; i < n - 1; i++) d.push((pts[i + 1][1] - pts[i][1]) / (pts[i + 1][0] - pts[i][0]));
  m[0] = d[0]; m[n - 1] = d[n - 2];
  for (let i = 1; i < n - 1; i++) m[i] = d[i - 1] * d[i] <= 0 ? 0 : 2 * d[i - 1] * d[i] / (d[i - 1] + d[i]);
  return x => {
    if (x <= pts[0][0]) return pts[0][1];
    if (x >= pts[n - 1][0]) return pts[n - 1][1];
    let i = 0; while (x > pts[i + 1][0]) i++;
    const h = pts[i + 1][0] - pts[i][0], t = (x - pts[i][0]) / h, t2 = t * t, t3 = t2 * t;
    return (2 * t3 - 3 * t2 + 1) * pts[i][1] + (t3 - 2 * t2 + t) * h * m[i] + (3 * t2 - 2 * t3) * pts[i + 1][1] + (t3 - t2) * h * m[i + 1];
  };
}
export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
export const lerp = (a, b, t) => a + (b - a) * t;
export const glatt = (x, a, b) => { const t = clamp((x - a) / (b - a)); return t * t * (3 - 2 * t); };

export const LUEA = 11.2;
// halbe Breite an der Deckskante, Kiellinie des Rumpfs, Höhe der Deckskante
export const breite = kurve([[0, 1.10], [.41, 1.2], [1, 1.34], [1.65, 1.47], [3, 1.66], [4, 1.735], [4.75, 1.75], [5.73, 1.71], [6.9, 1.555], [7.77, 1.33], [8.82, .98], [9.8, .59], [10.5, .295], [11, .085], [11.2, .006]]);
export const kiellinie = kurve([[0, .27], [.5, .17], [1, .05], [1.3, 0], [1.87, -.13], [2.5, -.225], [3.2, -.31], [4.1, -.41], [4.8, -.5], [5.5, -.52], [7, -.52], [7.7, -.49], [8.4, -.4], [9.1, -.35], [9.6, -.28], [10, -.19], [10.38, 0], [10.6, .25], [10.9, .7], [11.2, 1.2]]);
export const deckskante = kurve([[0, .99], [.45, 1.01], [3, 1.02], [5, 1.06], [7, 1.12], [9, 1.19], [11.2, 1.26]]);
const p1y = kurve([[0, .84], [3, .75], [5.5, .7], [7.5, .62], [9, .46], [10.4, .34], [11.2, .334]]);
const p1z = kurve([[0, .02], [5.5, 0], [7.5, .03], [9, .12], [10.4, .3], [11.2, .333]]);
const p2y = kurve([[0, 1.02], [5.5, 1.02], [7.5, .98], [9, .85], [10.4, .69], [11.2, .667]]);
const p2z = kurve([[0, .16], [3, .2], [5.5, .25], [7.5, .34], [9, .48], [10.4, .63], [11.2, .667]]);

export function spant(x, t) {                      // Punkt [y, z] auf dem Spant, t: 0 Kiel .. 1 Deckskante
  const b = breite(x), k = kiellinie(x), h = deckskante(x) - k, s = 1 - t;
  const B1 = 3 * s * s * t, B2 = 3 * s * t * t, B3 = t * t * t;
  return [b * (B1 * p1y(x) + B2 * p2y(x) + B3), k + h * (B1 * p1z(x) + B2 * p2z(x) + B3)];
}
export function spantT(x, z) {
  let a = 0, b = 1; for (let i = 0; i < 24; i++) { const m = (a + b) / 2; spant(x, m)[1] < z ? a = m : b = m; } return (a + b) / 2;
}
export const rumpfY = (x, z) => z >= deckskante(x) ? breite(x) : z <= kiellinie(x) ? 0 : spant(x, spantT(x, z))[0];
export function rumpfZ(x, y) {
  let a = 0, b = 1; for (let i = 0; i < 24; i++) { const m = (a + b) / 2; spant(x, m)[0] < y ? a = m : b = m; } return spant(x, (a + b) / 2)[1];
}
// Spiegel: nach achtern ausgestellt und gewölbt
export const spiegelX = (y, z) => { const t = clamp((z - .24) / .8, 0, 1.25); return lerp(.17 * (y / 1.15) ** 2, .47 + .06 * (y / 1.15) ** 2, t); };
export function rumpfPunkt(u, t) {                 // u: 0 Heck .. 1 Bug
  const A = .9; const xs = A + (LUEA - A) * (u - .1) / .9;
  if (u >= .1) return [Math.min(xs, LUEA), ...spant(Math.min(xs, LUEA), t)];
  let x = .3; for (let i = 0; i < 8; i++) { const [y, z] = spant(x, t); x = lerp(spiegelX(y, z), A, u / .1); }
  return [x, ...spant(x, t)];
}

// Aufbau: Fuß, Schulter, Dachmitte
const ybR = kurve([[.4, 1.05], [1.65, 1.2], [3.18, 1.3], [4.7, 1.3], [5.73, 1.17], [7, .94], [7.9, .76], [8.9, .57], [9.2, .52]]);
const rund = x => x < 8.55 ? 1 : Math.sqrt(Math.max(0, 1 - ((x - 8.55) / .47) ** 4)) || .001;
const neig = kurve([[.4, .05], [2.5, .12], [3.2, .2], [6, .2], [7.5, .15], [9, .1]]);
const zShR = kurve([[.4, 1.2], [1.9, 1.32], [3.15, 1.43], [5.1, 1.47], [6.7, 1.43], [7.9, 1.36], [8.8, 1.28], [9.1, 1.24]]);
const zCR = kurve([[3.1, 1.74], [5, 1.71], [7.1, 1.6], [8, 1.5], [8.8, 1.36], [9.1, 1.26]]);
export const AUFB = { von: .45, schott: 3.15, bis: 9.02 };
const vorn = x => 1 - glatt(x, 8.72, 9.02);
export const fussY = x => ybR(x) * (x > 8.55 ? lerp(.35, 1, rund(x)) : 1);
export const schulterY = x => Math.max(.02, fussY(x) - neig(x));
export const deckZ = (x, y) => { const b = Math.max(.02, breite(x)); return deckskante(x) + .05 * (1 - clamp(Math.abs(y) / b) ** 2); };
export const fussZ = x => deckZ(x, fussY(x));
export const schulterZ = x => lerp(deckZ(x, schulterY(x)) + .004, zShR(x), vorn(x));
export const dachZ = (x, y = 0) => { const s = schulterZ(x), c = lerp(deckZ(x, 0) + .006, zCR(x), vorn(x)); return s + (c - s) * (1 - clamp(Math.abs(y) / schulterY(x)) ** 2.3); };

// Rigg
export const MASTX = 7.1, MASTFUSS = 1.6, MASTTOP = 16.65;
export const mastX = z => MASTX - .6 * (z - MASTFUSS) / 15.05;   // Mastfall aus dem Seitenriss
