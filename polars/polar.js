/**
 * Polaren der Obrigado abfragen: Segelwahl, Seegang, Strom. Ohne Abhängigkeiten, Browser und Node.
 *
 *   import { loadPolar } from "https://flori0815.github.io/SailSim/polare/polar.js";
 *   const polar = await loadPolar("https://flori0815.github.io/SailSim/polare/obrigado.json");
 *   polar.sail({ wind: { tws: 14, twd: 300 }, current: { drift: 1.5, set: 90 },
 *                waves: { hs: 1, tp: 5, from: 300 }, track: 350 });
 *
 * Winkel in Grad, Geschwindigkeiten in kn, Höhen in m, Perioden in s. Wind und Wellen: woher.
 * Strom: wohin.
 */
const RAD = Math.PI / 180;
/** g in kn/s, für die Wellen im Strom */
const G = 9.81 / (1852 / 3600);
const turn = (a) => ((a % 360) + 360) % 360;
const between = (a, b) => Math.abs(((((a - b) % 360) + 540) % 360) - 180);
const vector = (length, angle) => [length * Math.cos(angle * RAD), length * Math.sin(angle * RAD)];
const polar = ([n, e]) => [Math.hypot(n, e), turn(Math.atan2(e, n) / RAD)];

/** Wann ein Segel nicht mehr gefahren wird. Krängung: Setzung; Code 0: UK Sailmakers, scheinbarer Wind */
export const LIMITS = { heel: 25, code0Aws: 16, code0Awa: [45, 110] };

export async function loadPolar(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: ${r.status}`);
  return new Polar(await r.json());
}

export class Polar {
  constructor(data) {
    this.data = data;
    this.axes = [data.tws, data.twa, data.hs, data.tp, data.wave];
    this.sails = data.sails;
    const cells = this.axes.reduce((n, a) => n * a.length, data.sails.length);
    if (data.speed.length !== cells) throw new Error("Polare unvollständig");
  }

  /** Ein Segel. `wave`: woher die Wellen kommen, vom Bug aus. Alles gegen das Wasser. */
  at(sail, { tws, twa, hs = 0, tp = 5, wave = 0 }) {
    const { data, axes } = this;
    const k = data.sails.findIndex((s) => s.id === sail);
    if (k < 0) throw new Error(`Segel „${sail}“ gibt es nicht`);
    const a = between(twa, 0);
    // Höher am Wind und über dem Raster gibt es keinen Wert, unter 3 kn linear bis null
    const outside = tws > axes[0].at(-1) || hs > axes[2].at(-1);
    if (a < axes[1][0] || tws <= 0) return { sail, speed: 0, heel: 0, leeway: 0, outside };
    if (tws > axes[0].at(-1)) return { sail, speed: 0, heel: 90, leeway: 0, outside };
    let corners = [[k, 1]];
    [tws, a, hs, tp, between(wave, 0)].forEach((x, d) => {
      const axis = axes[d];
      let i = 1;
      while (i < axis.length - 1 && axis[i] < x) i++;
      const f = Math.min(1, Math.max(0, (x - axis[i - 1]) / (axis[i] - axis[i - 1])));
      corners = corners.flatMap(([n, w]) => [[n * axis.length + i - 1, w * (1 - f)], [n * axis.length + i, w * f]].filter((c) => c[1] > 0));
    });
    const mean = (field, unit) => corners.reduce((s, [n, w]) => s + w * field[n], 0) / unit;
    const calm = Math.min(1, tws / axes[0][0]);
    return { sail, speed: calm * mean(data.speed, 100), heel: mean(data.heel, 10), leeway: mean(data.leeway, 10), outside };
  }

  /**
   * Schnellstes Segel innerhalb der Grenzen. `sails`: Auswahl an ids, sonst alle. `waveDrag`:
   * Faktor auf den Zusatzwiderstand im Seegang, 0 = ohne, 0,5 = in hohen Wellen eher wie die Zeitsimulation. Hält keines
   * die Krängung ein, das mit der geringsten und `over: true`. Krängung 90: nicht segelbar.
   */
  best(at, { sails = this.sails.map((s) => s.id), limits, waveDrag = 1 } = {}) {
    limits = { ...LIMITS, ...limits };
    // Der Zusatzwiderstand wächst mit Hs²
    at = { ...at, hs: (at.hs ?? 0) * Math.sqrt(waveDrag) };
    const all = sails.map((id) => {
      const r = this.at(id, at);
      const [x, y] = vector(at.tws, between(at.twa, 0));
      [r.aws, r.awa] = polar([x + r.speed, y]);
      return r;
    });
    const [low, high] = limits.code0Awa;
    const flies = (r) => r.aws <= limits.code0Aws && r.awa >= low && r.awa <= high;
    const allowed = all.filter((r) => !this.sails.find((s) => s.id === r.sail).code0 || flies(r));
    if (!allowed.length) return { ...all[0], speed: 0, over: true };
    const fine = allowed.filter((r) => r.heel <= limits.heel);
    if (fine.length) return { ...fine.reduce((a, b) => (b.speed > a.speed ? b : a)), over: false };
    return { ...allowed.reduce((a, b) => (b.heel < a.heel || (b.heel === a.heel && b.speed > a.speed) ? b : a)), over: true };
  }

  /**
   * Fahrt auf `track` (Kurs durchs Wasser) bei Wind über Grund, Strom und Wellen, wie
   * Vorhersagen sie angeben. Liefert auch Fahrt und Kurs über Grund (sog, cog) und den Kurs,
   * den der Bug zeigt (heading, um die Abdrift nach Luv).
   */
  sail({ wind, current = { drift: 0, set: 0 }, waves = { hs: 0, tp: 5, from: 0 }, track }, options) {
    const c = vector(current.drift, current.set);
    const w = vector(wind.tws, wind.twd);
    // „woher“: Der Strom kommt als Gegenwind dazu
    const [tws, twd] = polar([w[0] + c[0], w[1] + c[1]]);
    const twa = turn(twd - track + 180) - 180;
    const { tp, blocked } = periodInWater(waves.tp, current.drift * Math.cos((waves.from + 180 - current.set) * RAD));
    const r = this.best({ tws, twa, hs: waves.hs, tp, wave: waves.from - track }, options);
    const v = vector(r.speed, track);
    const [sog, cog] = polar([v[0] + c[0], v[1] + c[1]]);
    return { ...r, tws, twd, twa, sog, cog, heading: turn(track + Math.sign(twa) * r.leeway), blocked: blocked && waves.hs > 0 };
  }

  /** Vorhalten: Fahrt auf dem Kurs über Grund `cog`; `null`, wenn der Strom das nicht zulässt */
  sailTo({ cog, ...at }, options) {
    const off = (track) => {
      const r = this.sail({ ...at, track }, options);
      return { r, miss: ((r.cog - cog + 540) % 360) - 180 };
    };
    let best = null;
    let last = off(cog - 90);
    for (let d = -88; d <= 90; d += 2) {
      const next = off(cog + d);
      // Nulldurchgang, nicht der Sprung bei 180°
      if (last.miss * next.miss <= 0 && Math.abs(last.miss - next.miss) < 90) {
        let [a, b] = [cog + d - 2, cog + d];
        const low = last.miss;
        for (let i = 0; i < 25; i++) {
          const m = (a + b) / 2;
          if (off(m).miss * low > 0) a = m;
          else b = m;
        }
        const hit = off(b);
        if (Math.abs(hit.miss) < 0.5 && (!best || hit.r.sog > best.sog)) best = hit.r;
      }
      last = next;
    }
    return best;
  }
}

/**
 * Wellenperiode im mitbewegten Wasser, tiefes Wasser: ω = σ + σ²U/g. `along`: Strom in
 * Laufrichtung der Wellen. `blocked`: Gegen diesen Strom brechen sie; gerechnet wird mit der
 * kürzesten, die noch ankommt.
 */
export function periodInWater(tp, along) {
  if (Math.abs(along) < 1e-6) return { tp, blocked: false };
  const omega = (2 * Math.PI) / tp;
  const root = 1 + (4 * along * omega) / G;
  if (root < 0) return { tp: tp / 2, blocked: true };
  return { tp: (2 * Math.PI) / (((Math.sqrt(root) - 1) * G) / (2 * along)), blocked: false };
}
