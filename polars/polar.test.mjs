// node --test polars/
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { LIMITS, periodInWater, Polar } from "./polar.js";

const data = JSON.parse(readFileSync(new URL("./obrigado.json", import.meta.url), "utf8"));
const p = new Polar(data);
const near = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol, `${what ?? ""} ${a} statt ${b}`);

test("glattes Wasser: Welle und Periode ohne Wirkung", () => {
  const at = { tws: 11, twa: 62 };
  near(p.at("voll", { ...at, hs: 0, tp: 3, wave: 0 }).speed, p.at("voll", { ...at, hs: 0, tp: 9, wave: 120 }).speed, 1e-9);
});

test("mehr Welle von vorn macht nie schneller, kein Sprung zwischen Rasterpunkten", () => {
  for (const s of p.sails)
    for (const tws of [6, 11, 17, 25])
      for (const twa of [45, 70, 120, 160]) {
        let last = Infinity;
        for (let hs = 0; hs <= 4; hs += 0.25) {
          const v = p.at(s.id, { tws, twa, hs, tp: 5.5, wave: 20 }).speed;
          assert.ok(v <= last + 0.011, `${s.id} ${tws}/${twa} Hs ${hs}: ${v} nach ${last}`);
          last = v;
        }
      }
});

test("Backbord und Steuerbord gleich, zu hoch am Wind null", () => {
  const [a, b] = [50, 310].map((twa) => p.best({ tws: 12, twa }));
  assert.equal(a.sail, b.sail);
  near(a.speed, b.speed, 1e-9);
  assert.equal(p.best({ tws: 12, twa: 15 }).speed, 0);
  assert.ok(p.at("voll", { tws: 40, twa: 90 }).outside);
});

test("Segelwahl hält die Grenzen ein und refft bei Wind", () => {
  for (const tws of [5, 9, 13, 17, 21, 28])
    for (let twa = 35; twa <= 180; twa += 5) {
      const r = p.best({ tws, twa });
      if (r.sail === "code0") assert.ok(r.aws <= LIMITS.code0Aws && r.awa >= 45 && r.awa <= 110);
      assert.ok(r.over || r.heel <= LIMITS.heel);
    }
  assert.match(p.best({ tws: 28, twa: 60 }).sail, /reff2|^fock/);
  assert.notEqual(p.best({ tws: 8, twa: 90 }, { sails: ["voll", "reff1"] }).sail, "code0");
});

test("Strom: Galilei-Probe", () => {
  // Wind und Strom gemeinsam um denselben Vektor verschoben: gleiche Fahrt durchs Wasser
  const a = p.sail({ wind: { tws: 12, twd: 0 }, track: 60 });
  const b = p.sail({ wind: { tws: 10, twd: 0 }, current: { drift: 2, set: 0 }, track: 60 });
  near(a.speed, b.speed, 1e-9, "Fahrt");
  near(b.tws, 12, 1e-9, "Wind übers Wasser");
  // Stromdreieck
  near(b.sog, Math.hypot(b.speed * 0.5 + 2, b.speed * Math.sin(Math.PI / 3)), 1e-9, "SOG");
});

test("Vorhalten trifft den Kurs über Grund", () => {
  const r = p.sailTo({ wind: { tws: 12, twd: 270 }, current: { drift: 2, set: 90 }, cog: 0 });
  near(((r.cog + 180) % 360) - 180, 0, 0.1, "COG");
  assert.ok(r.sog > 3);
  // 9 kn Strom lassen sich nicht aussegeln
  assert.equal(p.sailTo({ wind: { tws: 10, twd: 0 }, current: { drift: 9, set: 90 }, cog: 270 }), null);
});

test("Wellenwirkung lässt sich skalieren", () => {
  const at = { tws: 12, twa: 50, tp: 5, wave: 50 };
  const v = (hs, waveDrag) => p.best({ ...at, hs }, { sails: ["voll"], waveDrag }).speed;
  near(v(1, 0), v(0), 1e-9);
  near(v(2, 0.25), v(1), 1e-9, "Kraft wächst mit Hs²");
});

test("Wellenperiode im Strom", () => {
  const { tp } = periodInWater(6, -1.5);
  const sigma = (2 * Math.PI) / tp;
  near(sigma + (sigma ** 2 / (9.81 / (1852 / 3600))) * -1.5, (2 * Math.PI) / 6, 1e-9);
  assert.ok(periodInWater(3, -4).blocked);
  assert.equal(periodInWater(6, 0).tp, 6);
});

test("Mehr Welle macht mit keinem Segel schneller, auch nicht bei wenig Wind", () => {
  const { tws, twa, hs, tp, wave, sails, speed } = data;
  const seas = tp.length * wave.length;
  assert.equal(speed.length, sails.length * tws.length * twa.length * hs.length * seas);
  let worst = 0;
  for (let i = 0; i < speed.length; i++) if (Math.floor(i / seas) % hs.length) worst = Math.max(worst, speed[i] - speed[i - seas]);
  assert.ok(worst <= 10, `${worst / 100} kn schneller`);
});
