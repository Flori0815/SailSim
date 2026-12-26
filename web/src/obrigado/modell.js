// 3D-Modell der Obrigado: Außenschiff und Rigg, nur für die Anzeige. Übernommen aus dem Artefakt
// „Obrigado in 3D“, ohne Innenraum und Segel. Bewegliche Teile (Baum, Ruder, Rad) dreht boat.ts.
import * as THREE from 'three';
import { mergeGeometries, mergeVertices } from 'three/addons/utils/BufferGeometryUtils.js';
import * as F from './form.js';
import SCHRIFT from './schrift.js';
import { TEILE } from './teile.js';

export const V = (x, y, z) => new THREE.Vector3(x, z, y);          // Boot -> three.js
const { clamp, lerp, glatt } = F;
const PI = Math.PI;

// ---------- Texturen ----------
export function leinwand(w, h, malen, opt = {}) {
  const c = document.createElement('canvas'); c.width = w; c.height = h;
  malen(c.getContext('2d'), w, h);
  const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8;
  if (opt.wdh) { t.wrapS = t.wrapT = THREE.RepeatWrapping; }
  return t;
}
export function zufall(s) { return () => (s = (s * 16807) % 2147483647) / 2147483647; }
const NAVY = '#1f2a4d', BLAU = '#22325f', CREME = '#f1ebe2', GRUND = '#1f5f8c';

function schrift(g, sch, x, y, gr, farbe) { g.save(); g.translate(x, y); g.scale(gr, gr); g.fillStyle = farbe; g.fill(new Path2D(sch.d)); g.restore(); }
function dehlerZeichen(g, x, y, h, farbe) {        // Werftzeichen am Bug, vereinfacht
  g.save(); g.translate(x, y); g.scale(h, h); g.strokeStyle = farbe; g.lineWidth = .1; g.beginPath();
  g.moveTo(-.45, 0); g.lineTo(.42, 0); g.moveTo(-.35, -.05); g.lineTo(.1, -1); g.lineTo(.1, -.08); g.moveTo(.12, -.8); g.quadraticCurveTo(.5, -.45, .38, 0); g.stroke(); g.restore();
}
const Z0 = -.5, Z1 = 1.3;
const RUMPFTEX = () => leinwand(4096, 2048, (g, W, H) => {
  const h = H / 2, sy = h / (Z1 - Z0), sx = W / F.LUEA;
  [1, -1].forEach((s, k) => {
    const X = x => s > 0 ? x * sx : W - x * sx, Y = z => k * h + (Z1 - z) * sy;
    g.save(); g.beginPath(); g.rect(0, k * h, W, h); g.clip();
    g.fillStyle = CREME; g.fillRect(0, k * h, W, h);
    const af = x => .1 + .05 * glatt(x, 7, 10.6) + .05 * glatt(3 - x, 0, 3);
    const band = (z0, z1, xa, xb, f, sch = 0) => {
      g.fillStyle = f; g.beginPath(); const N = 80;
      for (let i = 0; i <= N; i++) { const x = lerp(xa, xb, i / N); g.lineTo(X(x), Y(z1(x))); }
      for (let i = N; i >= 0; i--) { const x = lerp(xa, xb - sch, i / N); g.lineTo(X(x), Y(z0(x))); } g.fill();
    };
    band(() => Z0 - .1, af, -.1, 11.3, GRUND);
    const r = zufall(7);                           // ausgewaschenes Antifouling
    for (let i = 0; i < 900; i++) { const x = r() * 11; g.fillStyle = r() < .5 ? 'rgba(20,58,92,.16)' : 'rgba(70,150,190,.10)'; g.fillRect(X(x), Y(af(x)) + 2, 1 + r() * 4, 20 + r() * 150); }
    band(x => af(x) + .03, x => af(x) + .078, .35, 10.36, NAVY, .02);
    band(x => af(x) + .1, x => af(x) + .122, .35, 10.42, NAVY, .02);
    const zs = x => F.deckskante(x) - .27;
    band(x => zs(x) - .011, x => zs(x) + .011, .4, 10.36, NAVY);
    band(x => zs(x) - .011, x => zs(x) + .011, 10.6, 10.72, NAVY);
    dehlerZeichen(g, X(10.48), Y(zs(10.48) - .02), .12 * sy, NAVY);
    const gr = .165, sch = SCHRIFT.nameI, w = sch.w * gr, xm = 9.68;
    g.save(); g.translate(X(xm) - w / 2 * sx, Y(.76)); g.scale(sx, sy); schrift(g, sch, 0, 0, gr, NAVY); g.restore();
    g.restore();
  });
});
const STREIFEN = (f1, f2, w = 256, n = 6, fuge = 5) => leinwand(w, w, (g) => {
  g.fillStyle = f1; g.fillRect(0, 0, w, w); const r = zufall(3);
  for (let i = 0; i < 260; i++) { g.fillStyle = `rgba(${r() < .5 ? '60,25,10' : '235,190,140'},${.03 + r() * .06})`; g.fillRect(r() * w, r() * w, 40 + r() * 200, 1 + r() * 2); }
  g.fillStyle = f2; for (let i = 0; i < n; i++) g.fillRect(0, i * w / n, w, fuge);
}, { wdh: true });
const KORN = (f, stark, seed = 5) => leinwand(256, 256, (g) => {
  g.fillStyle = f; g.fillRect(0, 0, 256, 256); const r = zufall(seed);
  for (let i = 0; i < 9000; i++) { g.fillStyle = `rgba(${r() < .5 ? '0,0,0' : '255,255,255'},${r() * stark})`; g.fillRect(r() * 256, r() * 256, 1.5, 1.5); }
}, { wdh: true });
function materialien() {
  const S = (name, color, rough = .5, metal = 0, x = {}) => { const m = new THREE.MeshStandardMaterial({ color, roughness: rough, metalness: metal, side: THREE.DoubleSide, ...x }); m.name = name; return m; };
  const T = (name, map, rough, x) => S(name, '#ffffff', rough, 0, { map, ...x });
  return {
    rumpf: T('Rumpf', RUMPFTEX(), .28), gfk: S('GFK weiß', '#f4f2ec', .32), gfkMatt: S('GFK genoppt', '#ebe9e2', .7),
    creme: S('GFK creme', '#e6dfcc', .5), himmel: S('Innenschale', '#ddd5c6', .85),
    tbs: T('TBS-Belag', KORN('#978463', .16), .95), teak: T('Teakstäbe', STREIFEN('#94785e', '#453528'), .8),
    blau: S('Blau Aufbau', BLAU, .4), navy: S('Navy', NAVY, .45), schwarz: S('Schwarz', '#17181b', .5), gummi: S('Scheuerleiste', '#1c2030', .65),
    niro: S('Niro', '#d5d9dc', .22, .95), alu: S('Alu', '#c3c7ca', .38, .8), zink: S('Verzinkt', '#8f9598', .6, .7), bronze: S('Bronze', '#a8844e', .32, .9), guss: S('Kiel Antifouling', '#1f5b87', .75),
    glas: S('Acryl getönt', '#1b1a22', .08, 0, { transparent: true, opacity: .94 }), tag: S('Fenster von innen', '#ffffff', .4, 0, { emissive: '#cfe3ee', emissiveIntensity: .75 }), klar: S('Folie klar', '#cfe0ea', .06, 0, { transparent: true, opacity: .28, depthWrite: false }), spiegel: S('Spiegel', '#e8eef2', .04, 1),
    tuch: T('Sprayhood', KORN('#55545a', .08, 17), .95), persenning: S('Persenning', '#6d716a', .95), persenningH: S('Baumpersenning', '#cfcbc0', .95), segel: S('Segeltuch', '#f6f4ee', .85, 0, { emissive: '#f0efe8', emissiveIntensity: .16 }), latte: S('Segellatte', '#c8c8c4', .8), code0: S('Code 0', '#e9edf2', .8),
    steck: S('Steckschott grau', '#6c7074', .6), instr: S('Instrument grau', '#525a61', .5), lcdA: S('Anzeige aus', '#59604c', .3), schirm: S('Bildschirm aus', '#0c1118', .12), beige: S('Schaltbox', '#d9cba6', .5), lederbraun: S('Leder braun', '#6b5544', .8), sohle: S('Cockpitboden grau', '#a6a9a8', .85),
    solar: S('Solarzellen', '#22252f', .25), draht: S('Draht', '#b4b9bd', .35, .85), leineW: S('Leine hell', '#dcd9cf', .95), leineR: S('Leine rot', '#a8434a', .95), leineG: S('Leine grün', '#2f7a5b', .95), leineB: S('Leine blau', '#34589c', .95),
    kunstblau: S('Kunstleder blau', '#1f3f73', .45), kunstgrau: S('Kunstleder grau', '#a9adb3', .6), platteW: S('Arbeitsplatte', '#e6e4dc', .4), weiss: S('Weiß', '#f5f4f0', .25), rot: S('Rot', '#b3261e', .4), lcd: S('Anzeige', '#7e8a5c', .3), schlauch: S('Schlauch blau', '#1f4fa3', .4), grauBilge: S('Bilgenfarbe', '#7d8283', .8), motor: S('Motor', '#7b8083', .45, .4),
    wasser: S('Wasser', '#2b5d70', .12, 0, { transparent: true, opacity: .62, depthWrite: false }),
  };
}

// Nur große Teile werfen Schatten
const WIRFT = new Set(['rumpf', 'deck', 'aufbau', 'cockpit', 'mast', 'salinge', 'baum', 'sprayhood', 'steuer', 'rad', 'kiel']);

// ---------- Baukasten ----------
export class Bau {
  constructor() { this.m = materialien(); this.teile = new Map(); }
  add(teil, mat, geo) {
    if (!TEILE[teil]) return;
    if (!this.m[mat]) throw new Error('Material fehlt: ' + mat);
    let g = geo.index ? geo.toNonIndexed() : geo;
    if (teil === 'schott') { // Schotten enden sicher innerhalb der Außenhaut
      const p = g.attributes.position;
      for (let i = 0; i < p.count; i++) { const x = p.getX(i), z = p.getY(i), y = p.getZ(i); if (z > F.kiellinie(x) + .02 && z < F.deckskante(x) - .03) { const m = Math.max(0, F.rumpfY(x, z) - .035); if (Math.abs(y) > m) p.setZ(i, Math.sign(y) * m); } }
    }
    if (['deck', 'cockpit', 'aufbau', 'belag'].includes(teil)) { // nichts ragt achtern über den Spiegel hinaus
      const p = g.attributes.position;
      for (let i = 0; i < p.count; i++) if (p.getX(i) < .62) p.setX(i, Math.max(p.getX(i), F.spiegelX(p.getZ(i), p.getY(i)) + .001));
    }
    if (!g.attributes.normal) g.computeVertexNormals();
    if (!g.attributes.uv) g.setAttribute('uv', new THREE.BufferAttribute(new Float32Array(g.attributes.position.count * 2), 2));
    for (const k of Object.keys(g.attributes)) if (!['position', 'normal', 'uv'].includes(k)) g.deleteAttribute(k);
    if (!this.teile.has(teil)) this.teile.set(teil, new Map());
    const t = this.teile.get(teil); if (!t.has(mat)) t.set(mat, []); t.get(mat).push(g);
  }
  fertig() {
    const wurzel = new THREE.Group(); wurzel.name = 'Obrigado'; const gruppen = {};
    for (const [id, mats] of this.teile) {
      const teil = new THREE.Group(); teil.name = TEILE[id]; gruppen[id] = teil; wurzel.add(teil);
      for (const [mat, geos] of mats) {
        const mesh = new THREE.Mesh(mergeVertices(mergeGeometries(geos), 1e-5), this.m[mat]);
        mesh.castShadow = WIRFT.has(id) && !this.m[mat].transparent; mesh.receiveShadow = true; teil.add(mesh);
      }
    }
    return { wurzel, gruppen };
  }
}
// Fläche aus Punktfunktion f(i/n, j/m) -> [x,y,z]
export function flaeche(n, m, f, uv) {
  const p = [], t = [], ix = [];
  for (let i = 0; i <= n; i++) for (let j = 0; j <= m; j++) { const q = f(i / n, j / m); p.push(q[0], q[2], q[1]); const w = uv ? uv(i / n, j / m, q) : [q[0] / .5, q[1] / .5]; t.push(w[0], w[1]); }
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) { const a = i * (m + 1) + j, b = a + m + 1; ix.push(a, b, a + 1, b, b + 1, a + 1); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(t, 2)); g.setIndex(ix); g.computeVertexNormals(); return g;
}
const uvBox = (g, s = 2) => { // einfache Kastenprojektion in Metern
  if (g.index) g = g.toNonIndexed(); g.computeVertexNormals(); const p = g.attributes.position, n = g.attributes.normal, u = [];
  for (let i = 0; i < p.count; i++) { const a = [Math.abs(n.getX(i)), Math.abs(n.getY(i)), Math.abs(n.getZ(i))]; const k = a.indexOf(Math.max(...a)); u.push(...(k === 0 ? [p.getY(i) * s, p.getZ(i) * s] : k === 1 ? [p.getX(i) * s, p.getZ(i) * s] : [p.getY(i) * s, p.getX(i) * s])); }
  g.setAttribute('uv', new THREE.Float32BufferAttribute(u, 2)); return g;
};
export function platte(pts, z0, z1, { r = 0, loecher = [], fase = 0 } = {}) { // Grundriss (x,y) hochgezogen
  const mk = (q, S, r) => {
    q = q.filter((p, i) => { const a = q[(i + q.length - 1) % q.length]; return Math.hypot(p[0] - a[0], p[1] - a[1]) > 1e-4; });
    const s = new S(), n = q.length;
    if (!r) q.forEach((p, i) => i ? s.lineTo(p[0], -p[1]) : s.moveTo(p[0], -p[1]));
    else q.forEach((p, i) => { const a = q[(i + n - 1) % n], b = q[(i + 1) % n]; const v = (A) => { const dx = A[0] - p[0], dy = A[1] - p[1], l = Math.hypot(dx, dy) || 1e-6, k = Math.min(p[2] ?? r, l * .49) / l; return [p[0] + dx * k, -(p[1] + dy * k)]; }; const s1 = v(a), s2 = v(b); i ? s.lineTo(...s1) : s.moveTo(...s1); s.quadraticCurveTo(p[0], -p[1], ...s2); });
    s.closePath(); return s;
  };
  const s = mk(pts, THREE.Shape, r); loecher.forEach(l => s.holes.push(mk(l, THREE.Path, .04)));
  const g = new THREE.ExtrudeGeometry(s, { depth: Math.max(.001, z1 - z0 - 2 * fase), bevelEnabled: fase > 0, bevelThickness: fase, bevelSize: fase, bevelOffset: -fase, bevelSegments: 2, curveSegments: 8 });
  g.translate(0, 0, fase); g.rotateX(-PI / 2); g.translate(0, z0, 0); return uvBox(g);
}
export const kasten = (x0, x1, y0, y1, z0, z1, r = 0) => r ? platte([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], z0, z1, { r, fase: Math.min(r, (z1 - z0) / 3, .02) }) : uvBox(new THREE.BoxGeometry(x1 - x0, z1 - z0, y1 - y0).translate((x0 + x1) / 2, (z0 + z1) / 2, (y0 + y1) / 2));
export function wand(pts, richtung, dicke, opt) {   // senkrechte Platte: pts in (y,z) bei x=konst oder (x,z) bei y=konst
  const g = platte(pts.map(p => [p[0], p[1], p[2]]), 0, dicke, opt);
  const p = g.attributes.position, a = []; for (let i = 0; i < p.count; i++) a.push([p.getX(i), p.getY(i), p.getZ(i)]);
  a.forEach(([u, d, h], i) => richtung.x !== undefined ? p.setXYZ(i, richtung.x - d, h, u) : p.setXYZ(i, u, h, richtung.y - d));
  return uvBox(g);
}
export function rohr(pts, r = .0125, { eng = false, seg, rad = 8, zu = false } = {}) {
  const v = pts.map(p => p.isVector3 ? p : V(...p));
  const k = eng ? new THREE.CurvePath() : new THREE.CatmullRomCurve3(v, zu, 'centripetal');
  if (eng) for (let i = 1; i < v.length; i++) k.add(new THREE.LineCurve3(v[i - 1], v[i]));
  return new THREE.TubeGeometry(k, seg ?? Math.max(1, (v.length - 1) * (eng ? 1 : 8)), r, rad, zu);
}
export const draht = (a, b, r = .003, rad = 5) => { const A = V(...a), B = V(...b), d = B.clone().sub(A), g = new THREE.CylinderGeometry(r, r, d.length(), rad, 1); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize())); g.translate(...A.add(B).multiplyScalar(.5).toArray()); return g; };
export const dreh = (prof, x, y, z, seg = 24) => new THREE.LatheGeometry(prof.map(p => new THREE.Vector2(...p)), seg).translate(x, z, y);
export const kugel = (r, x, y, z) => new THREE.SphereGeometry(r, 16, 12).translate(x, z, y);
export const auf = (g, x, y, z, { nick = 0, roll = 0, gier = 0 } = {}) => { g.rotateY(gier); g.rotateX(roll); g.rotateZ(nick); return g.translate(x, z, y); };
const beide = fn => { fn(1); fn(-1); };
const dachNick = (x, y = 0) => Math.atan2(F.dachZ(x + .05, y) - F.dachZ(x - .05, y), .1);
const dachRoll = (x, y) => -Math.atan2(F.dachZ(x, y + .05) - F.dachZ(x, y - .05), .1);

// ---------- Rumpf ----------
function rumpf(B) {
  const uvT = s => (u, v, q) => { const h = (q[2] - Z0) / (Z1 - Z0); return [s > 0 ? q[0] / F.LUEA : 1 - q[0] / F.LUEA, s > 0 ? .5 + h / 2 : h / 2]; };
  const us = u => u < .1 ? u : 1 - (1 - u) * (1 - .45 * glatt(u, .6, 1) * (u - .6));
  beide(s => B.add('rumpf', 'rumpf', flaeche(150, 48, (u, t) => { const p = F.rumpfPunkt(us(u), t); return [p[0], s * p[1], p[2]]; }, uvT(s))));
  // Scheuerleiste
  beide(s => { const pr = [[-.005, -.045], [.022, -.04], [.03, -.01], [.026, .014], [-.005, .02]]; B.add('scheuer', 'gummi', flaeche(110, 4, (u, t) => { const x = lerp(.62, 11.05, u), q = pr[Math.round(t * 4)], e = Math.min(1, (x - .62) * 12); return [x, s * (F.breite(x) + q[0] * e), F.deckskante(x) - .055 + q[1] * e]; })); });
  // Spiegel
  B.add('spiegel', 'gfk', flaeche(70, 40, (u, t) => { const q = F.rumpfPunkt(0, u), y = q[1] * (t * 2 - 1); return [F.spiegelX(y, q[2]), y, q[2]]; }));
  // Oberer Rand folgt dem Querschnitt: Fußreling, Laufdeck, Süll
  const X = .54, rand = y => { const a = Math.abs(y), b = F.breite(X), f = F.fussY(X), h = F.schulterY(X); return a < h ? F.schulterZ(X) : a < f ? lerp(F.schulterZ(X), F.fussZ(X), (a - h) / (f - h)) : a < b - .06 ? F.deckZ(X, a) : F.deckskante(X) + .05; };
  B.add('spiegel', 'gfk', flaeche(160, 6, (u, t) => { const y = (u * 2 - 1) * (F.breite(X) - .002), z = lerp(F.deckskante(X) - .02, rand(y), t); return [F.spiegelX(y, z), y, z]; }));
  // Badeplattform (Fuge, Scharniere), Name, Leiter
  const sp = (y, z, d = -.004) => [F.spiegelX(y, z) + d, y, z];
  const ym = .06; const kl = [[-.42, .47], [-.42, 1.02], [.54, 1.02], [.54, .47]];
  B.add('spiegel', 'schwarz', rohr([...kl, kl[0]].flatMap((p, i, A) => i ? [...Array(8)].map((_, k) => [0, 1].map(c => lerp(A[i - 1][c], p[c], (k + 1) / 8))) : [p]).map(p => sp(p[0], p[1], -.002)), .005, { eng: true, rad: 4 }));
  [-.22, .34].forEach(y => B.add('spiegel', 'niro', kasten(F.spiegelX(y, .47) - .02, F.spiegelX(y, .47) + .02, y - .025, y + .025, .42, .52, .008)));
  const nt = leinwand(1024, 512, (g) => { const k = 1024 / .84; g.scale(k, k); schrift(g, SCHRIFT.name, .42 - SCHRIFT.name.w * .15 / 2, .2, .15, NAVY); });
  B.m.heckname = new THREE.MeshStandardMaterial({ map: nt, transparent: true, roughness: .32, side: THREE.DoubleSide }); B.m.heckname.name = 'Heckname';
  B.add('spiegel', 'heckname', flaeche(12, 6, (u, t) => { const y = lerp(-.36, .48, u), z = lerp(.56, .98, t); return sp(y, z, -.003); }, (u, t) => [u, t]));
  const ly = -.62; [-.13, .13].forEach(d => B.add('leiter', 'niro', rohr([[.62, ly + d, 1.55], [.5, ly + d, 1.6], [.36, ly + d, 1.5], [F.spiegelX(ly, 1) - .06, ly + d, 1.05], [F.spiegelX(ly, .55) - .07, ly + d, .52]], .0125)));
  [.55, .78, 1.0, 1.24].forEach(z => B.add('leiter', 'niro', rohr([[F.spiegelX(ly, z) - .065, ly - .13, z], [F.spiegelX(ly, z) - .065, ly + .13, z]], .0125, { eng: true })));
  // Auspuff Bb achtern
  { const x = 1.02, z = .4, y = -F.rumpfY(x, z); B.add('durchlass', 'niro', auf(new THREE.TorusGeometry(.036, .008, 8, 24), x, y - .003, z, { roll: -.25 })); B.add('durchlass', 'schwarz', auf(new THREE.CircleGeometry(.034, 20), x, y - .004, z, { roll: -.25 })); }
  // Bugstrahlruder: ovale Tunnelöffnungen auf der Außenhaut
  beide(s => {
    const X = 9.2, Z = -.09, R = .095, pt = (a, r, o) => { const x = X + Math.cos(a) * r, z = Z + Math.sin(a) * r; const zz = Math.max(z, F.kiellinie(x) + .02); return [x, s * (F.rumpfY(x, zz) + o), zz]; };
    B.add('bugstrahl', 'guss', rohr([...Array(24)].map((_, i) => pt(i / 24 * 2 * PI, R + .008, .001)), .012, { zu: true, seg: 60 }));
    B.add('bugstrahl', 'schwarz', flaeche(28, 4, (u, t) => pt(u * 2 * PI, R * t, .004)));
  });
  [[8.55, -.3], [8.55, .3]].forEach(([x, y]) => { const z = F.rumpfZ(x, Math.abs(y)); B.add('durchlass', 'schwarz', dreh([[0, -.012], [.028, -.012], [.034, 0]], x, y, z)); });
  [[6.1, -1], [5.2, -1]].forEach(([x, s]) => { const z = -.12, y = s * F.rumpfY(x, z); B.add('durchlass', 'bronze', auf(new THREE.TorusGeometry(.02, .006, 6, 16), x, y, z, { roll: .6 })); });
  // Bugbeschlag (dunkler Schutz am Steven)
  beide(s => B.add('bugbaum', 'zink', flaeche(8, 6, (u, t) => { const z = lerp(.93, 1.19, t), xk = lerp(10.98, 11.17, t), x = lerp(xk - .02, xk - lerp(.03, .26, t), u); return [x, s * (F.rumpfY(x, Math.max(z, F.kiellinie(x))) + .003), Math.max(z, F.kiellinie(x))]; })));
}

function anhaenge(B) {
  // Flügelkiel: Profil je Höhe. t 0 Wurzel .. 1 Sohle
  const zU = -.45, zS = -1.5, vo = F.kurve([[0, 6.93], [.5, 6.93], [.8, 6.98], [.93, 6.95], [.98, 6.87], [1, 6.76]]), hi = F.kurve([[0, 5.78], [.12, 5.72], [.5, 5.52], [.85, 5.24], [1, 5.2]]), di = F.kurve([[0, .1], [.08, .062], [.4, .058], [.75, .105], [.92, .11], [1, .05]]);
  const naca = c => 2.6 * (.2969 * Math.sqrt(c) - .126 * c - .3516 * c * c + .2843 * c ** 3 - .1036 * c ** 4) * 1.9;
  beide(s => B.add('kiel', 'guss', flaeche(40, 60, (u, t) => { t = 1 - (1 - t) ** 1.7; const c = (1 - Math.cos(u * PI)) / 2, x = lerp(vo(t), hi(t), c); return [x, s * di(t) * naca(c), lerp(zU, zS, t)]; })));
  B.add('kiel', 'guss', flaeche(40, 4, (u, w) => { const c = (1 - Math.cos(u * PI)) / 2; return [lerp(vo(1), hi(1), c), (w * 2 - 1) * di(1) * naca(c), zS]; }));
  beide(s => [1, -1].forEach(o => B.add('kiel', 'guss', flaeche(24, 16, (u, w) => { const c = (1 - Math.cos(u * PI)) / 2, y = lerp(.03, .52, w), xv = lerp(6.2, 5.42, w ** 1.1), xh = lerp(5.2, 5.02, w), e = Math.sqrt(Math.max(0, 1 - w ** 8)), d = .062 * lerp(1, .55, w) * e; return [lerp(xv, xh, c), s * y, -1.33 - .07 * w - .05 * c + o * d * naca(c) * .8]; }))));
  // Ruder 2020
  const rO = .06, rU = -1.45, rv = t => lerp(1.03, .8, t), rh = t => lerp(.37, .34, t);
  beide(s => B.add('ruder', 'guss', flaeche(24, 14, (u, t) => { const c = (1 - Math.cos(u * PI)) / 2, x = lerp(rv(t), rh(t), c); let z = lerp(rO, rU, t); if (t < .08) z = Math.min(z, F.kiellinie(x) - .012); return [x, s * lerp(.062, .035, t) * naca(c), z]; })));
  B.add('ruder', 'guss', flaeche(24, 2, (u, w) => { const c = (1 - Math.cos(u * PI)) / 2; return [lerp(rv(1), rh(1), c), (w * 2 - 1) * .035 * naca(c), rU]; }));
  B.add('ruder', 'niro', draht([.78, 0, .02], [.78, 0, .5], .03, 16));
  // Welle, Wellenbock, Prowell-Propeller
  const w0 = [3.12, 0, -.2], w1 = [1.62, 0, -.47], ri = V(...w1).sub(V(...w0)).normalize(), nick = Math.atan2(w0[2] - w1[2], w0[0] - w1[0]);
  B.add('welle', 'niro', draht(w0, w1, .015, 14));
  const bx = 1.95, bz = -.47 + (bx - 1.62) * Math.tan(nick);
  B.add('welle', 'guss', draht([bx + .07, 0, bz + .07 * Math.tan(nick)], [bx - .07, 0, bz - .07 * Math.tan(nick)], .032, 18));
  B.add('welle', 'guss', flaeche(16, 6, (u, t) => { const a = u * 2 * PI; return [bx + lerp(0, .05, t) + Math.cos(a) * lerp(.055, .07, t), Math.sin(a) * .014, lerp(bz + .02, F.kiellinie(bx) + .02, t)]; }));
  const nabe = new THREE.LatheGeometry([[0, .075], [.03, .073], [.043, .055], [.05, .02], [.05, -.03], [.036, -.05], [.02, -.055]].map(p => new THREE.Vector2(...p)), 24);
  const q = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), ri), P = V(1.66, 0, -.463);
  B.add('propeller', 'bronze', nabe.applyQuaternion(q).translate(...P.toArray()));
  B.add('propeller', 'zink', new THREE.SphereGeometry(.036, 16, 8, 0, 2 * PI, 0, PI / 2).translate(0, .062, 0).applyQuaternion(q).translate(...P.toArray()));
  for (let k = 0; k < 3; k++) {                   // Blattumriss aus dem Foto: gerade Kante, runde Spitze
    const g = flaeche(16, 8, (u, w) => { const r = lerp(.05, .213, u), br = .085 * Math.pow(Math.max(0, 1 - Math.pow(u, 3.2)), .5), st = Math.atan2(.27, 2 * PI * r) ; const a = lerp(-.62 * br, br, w), l = a; return [r, l * Math.cos(st), l * Math.sin(st)]; });
    g.rotateX(PI / 2); g.rotateY(k * 2 * PI / 3 + .4); B.add('propeller', 'bronze', g.applyQuaternion(q).translate(...P.toArray()));
    const s = new THREE.CylinderGeometry(.007, .007, .02, 8).translate(.044, .04, 0); s.rotateY(k * 2 * PI / 3); B.add('propeller', 'niro', s.applyQuaternion(q).translate(...P.toArray()));
  }
}

// ---------- Deck und Aufbau ----------
const fenster = [[3.19, 3.6, 0], [3.86, 4.5, 0], [4.76, 5.39, 0], [5.63, 6.25, 1]];
export const seiteP = (x, h, o = 0) => {           // Punkt auf der Aufbauseite, h 0 Fuß .. 1 Schulter
  const y0 = F.fussY(x), y1 = F.schulterY(x), z0 = F.fussZ(x), z1 = F.schulterZ(x), w = Math.atan2(y0 - y1, z1 - z0);
  return [x, lerp(y0, y1, h) + o * Math.cos(w), lerp(z0, z1, h) + o * Math.sin(w)];
};
const COCK = { h0: .5, h1: 1.45, sitz: .93, boden: .5 };
const suellY = x => F.schulterY(x) - .13;
function deck(B) {
  const xs = (u, a, b) => lerp(a, b, u), di = u => u < .7 ? u / .7 * .92 : .92 + (u - .7) / .3 * .08;
  beide(s => {
    // Fußreling aus GFK, Laufdeck
    const pr = x => { const b = F.breite(x), k = Math.min(1, b / .12); return [[b, -.012], [b, .035], [b - .012 * k, .05], [b - .05 * k, .05], [b - .075 * k, .004]]; };
    B.add('deck', 'gfk', flaeche(120, 4, (u, t) => { const x = xs(u, .46, 11.2), q = pr(x)[Math.round(t * 4)]; return [x, s * q[0], F.deckskante(x) + q[1]]; }));
    B.add('deck', 'gfk', flaeche(120, 6, (u, t) => { const x = xs(di(u), .46, 9.02), a = F.fussY(x), b = Math.max(a, F.breite(x) - .07), y = lerp(a, b, t); return [x, s * y, F.deckZ(x, y)]; }));
    B.add('deck', 'gfk', flaeche(40, 8, (u, t) => { const x = xs(u, 9.0, 11.17), b = Math.max(0, F.breite(x) - .07 * Math.min(1, F.breite(x) / .12)); return [x, s * b * t, F.deckZ(x, b * t)]; }));
    // TBS-Felder mit weißen Stegen
    const feld = (x0, x1, i0, a0, schraeg = 0) => B.add('belag', 'tbs', flaeche(36, 5, (u, t) => {
      let x = lerp(x0, x1, u); const inn = x < 9.02 ? F.fussY(x) + .045 : i0; const b = Math.max(inn + .01, F.breite(x) - a0), y = lerp(inn, b, t); x += schraeg * (t - .5) * (1 - 2 * Math.abs(u - .5)) * 0; return [x, s * y, F.deckZ(x, y) + .004];
    }, (u, t, q) => [q[0] * 3, q[1] * 3]));
    feld(.95, 2.35, 0, .13); feld(2.39, 4.12, 0, .13); feld(4.17, 6.0, 0, .13); feld(6.95, 8.72, 0, .13);
    B.add('belag', 'tbs', flaeche(48, 5, (u, t) => { const x = lerp(8.76, 9.78, u), a = x < 9.04 ? F.fussY(x) + .04 : .02, y = lerp(a, Math.max(a, F.breite(x) - .13), t); return [x, s * y, F.deckZ(x, y) + .004]; }, (u, t, q) => [q[0] * 3, q[1] * 3]));
    B.add('belag', 'tbs', flaeche(16, 4, (u, t) => { const x = lerp(9.86, 10.24, u), y = lerp(0, F.breite(x) - .17, t); return [x, s * y, F.deckZ(x, y) + .004]; }, (u, t, q) => [q[0] * 3, q[1] * 3]));
    // Aufbauseite mit blauem Feld und weißen Doppellinien
    const zf = (x0, x1, h0, h1, mat, o, n = 60) => B.add('aufbau', mat, flaeche(n, 2, (u, t) => { const x = lerp(x0, x1, x1 > 9 ? di(u) : u), q = seiteP(x, lerp(h0(x), h1(x), t), o); return [q[0], s * q[1], q[2]]; }));
    zf(.47, 9.02, () => 0, () => 1, 'gfk', 0, 120);
    const o = F.kurve([[.9, .86], [5.5, .86], [7.3, .8], [8.4, .52]]), u0 = F.kurve([[.9, .1], [6, .1], [7.6, .24], [8.4, .5]]), m = F.kurve([[.9, .3], [6, .36], [8.4, .51]]);
    const l = x => .035 * (1 - glatt(x, 7.2, 8.3));
    zf(.95, 8.4, x => m(x) + 3 * l(x), o, 'blau', .003); zf(.95, 8.4, x => m(x) - l(x), x => m(x) + l(x), 'blau', .003); zf(.95, 8.4, u0, x => m(x) - 3 * l(x), 'blau', .003);
    // Kante Schulter (Handlaufwulst)
    B.add('aufbau', 'gfk', rohr([...Array(60)].map((_, i) => { const x = lerp(.5, 8.98, di(i / 59)), q = seiteP(x, 1, -.008); return [x, s * q[1], q[2] - .004]; }), .012, { seg: 118, rad: 6 }));
    // Fenster
    fenster.forEach(([a, b, spitz], i) => {
      const H = .25, hm = .47, ring = (g, n = 10) => {
        const w = (b - a) / 2 + g, hh = H + g * 2.6, r = .06 + g, P = []; const kx = (a + b) / 2;
        const ecken = [[w, hh], [-w, hh], [-w, -hh], [w, -hh]];
        ecken.forEach(([ex, eh], k) => { const cx = ex - Math.sign(ex) * r * (spitz && k === 0 ? 2.4 : 1), ch = eh - Math.sign(eh) * r * 2.9; for (let j = 0; j <= n; j++) { const an = k * PI / 2 + j / n * PI / 2; P.push([kx + cx + Math.cos(an) * r * (spitz && k === 0 ? 2.4 : 1), hm + ch + Math.sin(an) * r * 2.9]); } });
        return P;
      };
      const R0 = ring(0), R1 = ring(.032), N = R0.length, P = (p, o) => { const q = seiteP(p[0], p[1], o); return [q[0], s * q[1], q[2]]; };
      B.add('fenster', 'alu', flaeche(N, 3, (u, t) => { const k = Math.round(u * N) % N, j = Math.round(t * 3); return P(j < 2 ? R1[k] : R0[k], [.002, .02, .02, .004][j]); }));
      const c = [(a + b) / 2, hm]; B.add('fenster', 'glas', flaeche(N, 1, (u, t) => P(t ? R0[Math.round(u * N) % N] : c, .008)));
    });
  });
  // Dach
  B.add('aufbau', 'gfk', flaeche(110, 28, (u, t) => { const x = lerp(AX0, 9.02, di(u)), y = (t * 2 - 1) * F.schulterY(x); return [x, y, F.dachZ(x, y)]; }));
  // Genopptes Feld vor dem Mast
  beide(s => B.add('aufbau', 'gfkMatt', flaeche(12, 6, (u, t) => { const x = lerp(8.02, 8.72, u), y = s * lerp(.012, F.schulterY(x) - .1, t); return [x, y, F.dachZ(x, y) + .002]; })));
  const dz = leinwand(1024, 300, (g) => { g.font = 'italic 900 150px "Arial Black",Arial,sans-serif'; g.fillStyle = '#5e2348'; g.fillText('Dehler', 40, 170); g.fillStyle = '#8c8f96'; g.fillText('37', 690, 170); g.font = 'italic 60px Arial,sans-serif'; g.fillText('cruising', 640, 245); });
  B.m.deckname = new THREE.MeshStandardMaterial({ map: dz, transparent: true, roughness: .35, side: THREE.DoubleSide }); B.m.deckname.name = 'Schriftzug Deck';
  B.add('aufbau', 'deckname', flaeche(6, 12, (u, t) => { const x = lerp(8.62, 8.78, u), y = lerp(-.27, .27, t); return [x, y, F.dachZ(x, y) + .004]; }, (u, t) => [1 - t, 1 - u]));
  // Luken
  const luke = (x, w, l) => { const z = F.dachZ(x), n = dachNick(x); const g = [[-l, -w], [l, -w], [l, w], [-l, w]];
    B.add('luken', 'gfk', auf(platte(g.map(p => [p[0] * 1.16, p[1] * 1.16]), -.05, .012, { r: .07 }), x, 0, z, { nick: n }));
    B.add('luken', 'alu', auf(platte(g, 0, .04, { r: .06, fase: .008, loecher: [g.map(p => [p[0] * .86, p[1] * .86])] }), x, 0, z, { nick: n }));
    B.add('luken', 'glas', auf(platte(g.map(p => [p[0] * .88, p[1] * .88]), .024, .036, { r: .04 }), x, 0, z, { nick: n }));
    beide(s => { B.add('luken', 'alu', auf(kasten(-l - .02, -l + .035, s * w * .45 - .035, s * w * .45 + .035, .02, .05, .006), x, 0, z, { nick: n })); B.add('luken', 'schwarz', auf(kasten(l * .72, l * .9, s * w * .5 - .018, s * w * .5 + .018, .036, .055, .006), x, 0, z, { nick: n })); }); };
  luke(6.09, .26, .3); luke(7.84, .27, .31);
  // Garage des Schiebeluks mit Solarpanel, Schiebeluk
  const ga = [[3.3, -.47], [5.02, -.47, .02], [5.28, -.3, .02], [5.28, .3, .02], [5.02, .47, .02], [3.3, .47]];
  B.add('niedergang', 'gfk', (() => { const g = platte(ga, 0, 1, { r: .02 }); const p = g.attributes.position; for (let i = 0; i < p.count; i++) { const x = p.getX(i), y = p.getZ(i), o = p.getY(i) > .5; p.setY(i, F.dachZ(x, y) + (o ? lerp(.095, .045, clamp((x - 3.3) / 2)) - .035 * (y / .47) ** 2 : -.03)); if (o && x > 4.9) p.setX(i, x - .06); } g.computeVertexNormals(); return g; })());
  B.add('solar', 'solar', flaeche(10, 8, (u, t) => { const x = lerp(4.02, 4.56, u), y = lerp(-.39, .39, t); return [x, y, F.dachZ(x, y) + lerp(.095, .045, (x - 3.3) / 2) - .035 * (y / .47) ** 2 + .008]; }));
  for (let i = 1; i < 6; i++) { const y = lerp(-.39, .39, i / 6); B.add('solar', 'alu', rohr([4.02, 4.3, 4.56].map(x => [x, y, F.dachZ(x, y) + lerp(.095, .045, (x - 3.3) / 2) - .035 * (y / .47) ** 2 + .009]), .0012, { eng: true, rad: 3 })); }
  cockpit(B); decksbeschlaege(B);
}
const AX0 = 3.15;

// Steuerrad: Ebene, Höhe und Radius aus drei Fotos zurückgerechnet
const RAD = { x: 1.27, z: 1.11, R: .68, r: .019, xs: 1.495, rk: .55, speichen: 8 };  // xs: Ebene der Speichen vor der Konsole, rk: Radius am Knick
const MULDE = { x0: 1.225, x1: 1.36, r: .74 };
function cockpit(B) {
  const xs = .5, xe = AX0, W = .38, sitz = COCK.sitz, bo = COCK.boden, H = 1.12, PX = 1.59;  // PX: Vorderkante der Rudergängerplicht
  const iy = x => suellY(x);
  beide(s => {
    B.add('cockpit', 'gfk', flaeche(50, 3, (u, t) => { const x = lerp(.47, xe, u), y = lerp(F.schulterY(x), iy(x), t); return [x, s * y, F.schulterZ(x) + .012 * Math.sin(t * PI)]; }));
    B.add('cockpit', 'gfk', flaeche(50, 5, (u, t) => { const x = lerp(.47, xe, u), y = iy(x), un = x < PX ? bo : sitz; return [x, s * lerp(y, y - .05, t), lerp(F.schulterZ(x), Math.min(un, F.schulterZ(x)), t)]; }));
    // Sitzbank mit Teakfeld
    const bank = platte([[PX, s * W], [xe, s * W], ...[...Array(9)].map((_, i) => { const x = lerp(xe, PX, i / 8); return [x, s * (iy(x) - .02)]; })], bo, sitz, { r: .004 }); B.add('cockpit', 'gfk', bank);
    const teakF = (x0, x1) => B.add('teak', 'teak', (() => { const g = platte([[x0, s * (W + .05)], [x1, s * (W + .05)], [x1, s * (iy(x1) - .11), x1 > 3 ? .2 : .03], [x0, s * (iy(x0) - .11)]], sitz, sitz + .008, { r: .03 }); const p = g.attributes.position, uv = g.attributes.uv; for (let i = 0; i < p.count; i++) uv.setXY(i, p.getX(i) * 3, p.getZ(i) * 3.4); return g; })());
    teakF(1.8, 2.36); teakF(2.42, 3.02);
  });
  // Boden, Querwände, Rudergängersitz
  B.add('cockpit', 'gfkMatt', kasten(1.62, xe, -W, W, bo - .02, bo));
  // Boden der Plicht mit Mulde, in die der Radkranz eintaucht (Netzbild der Steuersäule)
  { const { x0, x1, r } = MULDE, z = y => RAD.z - Math.sqrt(r * r - y * y), b = Math.sqrt(r * r - (RAD.z - bo) ** 2);
    B.add('cockpit', 'gfkMatt', platte([[.7, -.88], [1.62, -1.0], [1.62, 1.0], [.7, .88]], bo - .02, bo, { loecher: [[[x0, -b], [x1, -b], [x1, b], [x0, b]]] }));
    B.add('cockpit', 'gfkMatt', flaeche(1, 32, (u, t) => { const y = lerp(-b, b, t); return [lerp(x0, x1, u), y, z(y)]; }));
    [x0, x1].forEach(x => B.add('cockpit', 'gfkMatt', flaeche(1, 32, (u, t) => { const y = lerp(-b, b, t); return [x, y, lerp(z(y), bo, u)]; }))); }
  beide(s => B.add('cockpit', 'gfk', kasten(PX - .02, PX, s > 0 ? W : -1.0, s > 0 ? 1.0 : -W, bo, sitz)));
  B.add('cockpit', 'gfk', platte([[.53, -.9], [.86, -.93], [.92, -.4], [.92, .4], [.86, .93], [.53, .9]], bo, H, { r: .02 }));
  [[-.8, -.46], [-.41, .41], [.46, .8]].forEach(([a, b]) => { const h = y => Math.abs(y) < .42 ? .58 : .585, v = y => lerp(.875, .83, clamp((Math.abs(y) - .4) / .44)); B.add('teak', 'teak', (() => { const g = platte([[h(a), a], [v(a), a], [v(b), b], [h(b), b]], H, H + .008, { r: .03 }); const p = g.attributes.position, uv = g.attributes.uv; for (let i = 0; i < p.count; i++) uv.setXY(i, p.getZ(i) * 3, p.getX(i) * 3.4); return g; })()); });
  beide(s => B.add('cockpit', 'instr', kasten(.565, .905, s * .435 - .0025, s * .435 + .0025, H, H + .0015)));
  B.add('cockpit', 'gfk', platte([[.49, -.98], [.56, -.96], [.56, .96], [.49, .98]], H - .1, 1.2, { r: .02 }));
  // Bodenbeläge: grau im Fußraum, zwei braune Felder und runder Deckel am Steuerstand
  B.add('cockpit', 'sohle', platte([[1.85, -W + .04], [xe - .06, -W + .04], [xe - .06, W - .04], [1.85, W - .04]], bo, bo + .004, { r: .03 }));
  beide(s => B.add('cockpit', 'tbs', platte([[.94, s * .25], [1.19, s * .25], [1.19, s * .85], [.94, s * .83]], bo, bo + .004, { r: .03 })));
  B.add('cockpit', 'instr', dreh([[0, .01], [.07, .01], [.078, 0]], .95, .03, bo, 32));
  // Kajütschott mit Niedergang
  const dk = [...Array(21)].map((_, i) => { const y = lerp(-1, 1, i / 20) * (F.schulterY(xe) - .01); return [y, F.dachZ(xe, y)]; });
  B.add('niedergang', 'gfk', wand([[-iy(xe), bo], ...dk, [iy(xe), bo]], { x: xe }, .03, { loecher: [[[-.334, .97], [.334, .97], [.36, 1.68], [-.36, 1.68]]] }));
  // Drei graue Steckschotten, schwarze Lukkante, Blechschrauben am Süll, runder Einsatz an Steuerbord
  [0, 1, 2].forEach(i => { const z0 = .975 + i * .234, z1 = z0 + .229, b = z => .336 + (z - .97) * .036; B.add('steck', 'steck', wand([[-b(z0), z0], [b(z0), z0], [b(z1), z1], [-b(z1), z1]], { x: xe - .012 }, .014)); });
  B.add('steck', 'schwarz', wand([[-.33, .98], [.33, .98], [.353, 1.67], [-.353, 1.67]], { x: xe + .004 }, .004));
  B.add('steck', 'steck', wand([[-.27, 1.6], [.27, 1.6], [.3, 1.67], [-.3, 1.67]], { x: xe - .022 }, .012)); B.add('steck', 'schwarz', wand([[-.055, 1.585], [.055, 1.585], [.055, 1.66], [-.055, 1.66]], { x: xe - .032 }, .008, { r: .012 })); B.add('steck', 'niro', dreh([[0, .008], [.012, .008], [.012, 0]], 0, 0, 0, 16).rotateZ(PI / 2).translate(xe - .038, 1.635, 0));
  B.add('niedergang', 'schwarz', wand([[-.42, 1.68], [.42, 1.68], [.4, 1.725], [0, 1.75], [-.4, 1.725]], { x: xe - .02 }, .05, { r: .01 }));
  beide(s => [.2, .25].forEach(y => [.89, .93].forEach(z => B.add('niedergang', 'niro', kugel(.005, xe - .03, s * y, z)))));
  B.add('niedergang', 'niro', dreh([[0, .004], [.04, .004], [.052, .01], [.055, 0]], 0, 0, 0, 32).rotateZ(PI / 2).translate(xe - .03, 1.36, .47));
  beide(s => B.add('niedergang', 'schwarz', wand([[s * .33, .7], [s * .355, .7], [s * .385, 1.7], [s * .36, 1.7]], { x: xe - .012 }, .03)));
  // Fenster der Achterkabine in der Front der Backbordbank
  { const x0 = 2.32, x1 = 2.8, z0 = .63, z1 = .8; B.add('fenster', 'alu', wand([[x0, z0], [x1, z0], [x1, z1], [x0, z1]], { y: -W + .012 }, .02, { r: .06 })); B.add('fenster', 'glas', wand([[x0 + .025, z0 + .025], [x1 - .025, z0 + .025], [x1 - .025, z1 - .025], [x0 + .025, z1 - .025]], { y: -W + .016 }, .006, { r: .05 })); }
  steuerstand(B, bo);
  // Traveller vor dem Steuerstand
  B.add('traveller', 'gfk', kasten(1.66, 1.76, -W - .02, W + .02, sitz - .06, sitz + .005, .01)); B.add('traveller', 'schwarz', kasten(1.69, 1.73, -.78, .78, sitz + .006, sitz + .03)); B.add('traveller', 'alu', kasten(1.66, 1.76, -.06, .06, sitz + .03, sitz + .06, .01));
}

// Steuerstand: Form nach zwei Netzbildern einer Dehler 37 Cr. Der Rudergänger sitzt achtern, das Rad steht vor der Konsole.
function steuerstand(B0, bo) {
  // Die Konsole ist in eigenen Maßen beschrieben und sitzt um KX weiter vorn: Der Radkranz läuft um sie herum
  const KX = .125, B = { add: (t, m, g) => B0.add(t, m, g.translate(KX, 0, 0)) };
  // Längsschnitt der Konsole [x, z, halbe Breite], von achtern unten über das Pult nach vorn unten
  const ko = [[.925, bo, .21], [.965, .74, .23], [1.02, .83, .29], [1.05, .88, .45], [1.045, 1.0, .465], [1.035, 1.16, .47], [1.045, 1.195, .47], [1.06, 1.21, .47], [1.25, 1.362, .47], [1.275, 1.37, .468], [1.3, 1.355, .465], [1.31, 1.25, .46], [1.31, .95, .44], [1.31, .86, .3], [1.19, .74, .24], [1.095, bo, .22]];
  const rand = v => Math.max(0, (Math.abs(v) - .9) / .1) ** 2, mulde = (y, i) => i > 2 && i < 6 ? .035 * (1 - glatt(Math.abs(y), .2, .29)) : 0;
  const punkt = (i, v) => { const [x, z, w] = ko[i], y = v * w; return [lerp(x, 1.18, rand(v) * .14) + mulde(y, i), y, z - rand(v) * (i > 6 && i < 12 ? .02 : 0)]; };
  const n = ko.length - 1; B.add('steuer', 'gfk', flaeche(n, 64, (u, t) => { const v = t * 2 - 1; return punkt(Math.round(u * n), Math.sign(v) * (1 - (1 - Math.abs(v)) ** 1.15)); }));
  beide(s => { const p = [], c = V(1.18, s * .465, 1.12), q = ko.map((_, i) => V(...punkt(i, s))); for (let i = 3; i < 12; i++) p.push(...c.toArray(), ...q[i].toArray(), ...q[i + 1].toArray()); p.push(...c.toArray(), ...q[12].toArray(), ...q[3].toArray()); for (let i = 0; i < 3; i++) for (const k of [[i, i + 1, 15 - i], [i + 1, 14 - i, 15 - i]]) p.push(...k.flatMap(m => q[m].toArray())); p.push(...[3, 12, 13].flatMap(m => q[m].toArray()), ...[2, 3, 13].flatMap(m => q[m].toArray()));
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3)); B.add('steuer', 'gfk', g); });
  B.add('steuer', 'gfk', platte([[.895, -.24], [1.097, -.24], [1.097, .24], [.895, .24]], bo, bo + .05, { r: .04, fase: .012 }));
  // Pultfläche: lokales System mit x die Schräge hinauf, y nach Steuerbord, z senkrecht zur Fläche
  const a = Math.atan2(.152, .19), M = new THREE.Matrix4().makeBasis(new THREE.Vector3(Math.cos(a), Math.sin(a), 0), new THREE.Vector3(-Math.sin(a), Math.cos(a), 0), new THREE.Vector3(0, 0, 1)).setPosition(1.155, 1.286, 0), pult = g => g.applyMatrix4(M);
  // Instrumente nach den Originalbildern des Pults: Plotter, Kompass, Autopilot ST6002, Windanzeige, Tridata unter dem Plotter.
  B.add('instrumente', 'schwarz', pult(kasten(-.08, .08, -.385, -.15, 0, .022, .012))); B.add('instrumente', 'schirm', pult(kasten(-.057, .067, -.371, -.164, .022, .024)));
  B.add('instrumente', 'schwarz', pult(kasten(.02, .11, -.455, -.395, 0, .008, .004))); B.add('instrumente', 'instr', pult(dreh([[0, .022], [.013, .02], [.016, .008]], .08, -.425, 0, 20))); B.add('instrumente', 'instr', pult(kasten(.035, .05, -.435, -.415, .008, .011)));
  const geraet = (y, bild) => { // Gehäuse 110 x 115 mm, Blende unten mit Tasten
    B.add('instrumente', 'instr', pult(kasten(-.057, .057, y - .054, y + .054, 0, .024, .012))); bild(y);
  }, knopf = (m, x, y, r = .0065) => B.add('instrumente', m, pult(dreh([[0, .0275], [r * .8, .0275], [r, .024]], x, y, 0, 14)));
  geraet(.16, y => { B.add('instrumente', 'lcdA', pult(kasten(-.002, .043, y - .04, y + .04, .024, .0255))); [-.024, 0, .024].forEach(d => knopf('schwarz', -.02, y + d)); [-.012, .012].forEach(d => knopf('schwarz', -.04, y + d)); [-.038, .038].forEach(d => knopf('rot', -.038, y + d, .009)); });
  geraet(.275, y => {
    B.add('instrumente', 'weiss', pult(dreh([[0, .0255], [.038, .0255], [.038, .023]], .012, y, 0, 36))); B.add('instrumente', 'lcdA', pult(kasten(-.014, 0, y - .012, y + .012, .0255, .0262)));
    [[1, 'rot'], [-1, 'leineG']].forEach(([d, m]) => B.add('instrumente', m, pult(flaeche(8, 1, (u, t) => { const w = lerp(.35, 1.05, u), r = lerp(.03, .036, t); return [.012 + Math.cos(w) * r, y - d * Math.sin(w) * r, .0262]; }))));
    B.add('instrumente', 'schwarz', pult(draht([.012, y, .0275], [.041, y + .006, .0275], .0012, 5))); [-.033, -.011, .011, .033].forEach(d => knopf('schwarz', -.043, y + d));
  });
  { const y = -.17, x = 1.055; B.add('instrumente', 'instr', wand([[y - .055, 1.02], [y + .055, 1.02], [y + .055, 1.135], [y - .055, 1.135]], { x: x + .03 }, .04, { r: .012, fase: .004 })); B.add('instrumente', 'lcdA', wand([[y - .042, 1.055], [y + .042, 1.055], [y + .042, 1.12], [y - .042, 1.12]], { x: x - .009 }, .003)); [-.033, -.011, .011, .033].forEach(d => B.add('instrumente', 'schwarz', wand([[y + d - .006, 1.03], [y + d + .006, 1.03], [y + d + .006, 1.04], [y + d - .006, 1.04]], { x: x - .009 }, .004))); }
  const kx = 1.165, ky = -.02; B.add('steuer', 'gfk', dreh([[.095, 1.2], [.088, 1.35], [.082, 1.36], [0, 1.36]], kx, ky, 0, 40)); B.add('instrumente', 'schwarz', dreh([[.086, 1.358], [.087, 1.378], [.079, 1.39], [.062, 1.394]], kx, ky, 0, 48)); B.add('instrumente', 'schirm', kugel(.06, kx, ky, 1.396)); B.add('instrumente', 'schwarz', kasten(kx + .048, kx + .085, ky - .022, ky + .022, 1.38, 1.43, .012));
  // Schaltbox am Steuerbordende
  B.add('steuer', 'beige', pult(kasten(-.09, .075, .375, .485, .0, .085, .015))); B.add('steuer', 'schwarz', pult(kasten(-.1, .085, .36, .376, -.005, .05, .005))); B.add('steuer', 'schwarz', pult(rohr([[-.02, .365, .03], [-.02, .335, .035], [-.045, .33, .06], [-.085, .33, .085]], .008))); B.add('steuer', 'schwarz', pult((() => { const g = kugel(.016, -.09, .33, .088); return g; })()));
  // Motorpanel mit Bügel, Griffe, graue Halter
  B.add('steuer', 'schwarz', wand([[-.15, .885], [.15, .885], [.15, 1.01], [-.15, 1.01]], { x: 1.085 }, .012, { r: .01 })); [[-.09, .037], [.0, .022], [.07, .016]].forEach(([y, r]) => B.add('steuer', 'instr', dreh([[0, .012], [r, .012], [r, 0]], 0, 0, 0, 24).rotateZ(PI / 2).translate(1.076, .95, y)));
  B.add('steuer', 'niro', rohr([[1.09, -.17, .88], [1.01, -.165, .87], [.99, -.13, .87], [.99, .13, .87], [1.01, .165, .87], [1.09, .17, .88]], .011)); B.add('steuer', 'niro', rohr([[1.06, -.31, 1.1], [1.0, -.3, 1.1], [.985, -.26, 1.1], [.985, .26, 1.1], [1.0, .3, 1.1], [1.06, .31, 1.1]], .0125));
  beide(s => {
{ const d = (m, pr) => B.add('steuer', m, dreh(pr, 0, 0, 0, 28).rotateZ(PI / 2).translate(1.05, 1.03, s * .385)); d('schwarz', [[.028, .02], [.032, .036], [.042, .036], [.046, .028], [.046, 0]]); d('instr', [[0, .02], [.028, .02]]); }
    B.add('steuer', 'niro', rohr([[1.07, s * .45, 1.12], [1.06, s * .51, 1.11], [1.1, s * .535, 1.1], [1.24, s * .535, 1.1], [1.28, s * .51, 1.1], [1.28, s * .45, 1.1]], .011));
  });
  // Frontplatte der Konsole mit dunkler Fuge
  [['instr', .425, .004], ['gfk', .42, .008]].forEach(([m, w, d]) => B.add('steuer', m, wand([[-w, .905 - (w - .42)], [w, .905 - (w - .42)], [w, 1.325 + w - .42], [-w, 1.325 + w - .42]], { x: 1.314 + d }, d, { r: .045 })));
  [[-.36, 1.2], [.36, 1.2], [-.3, .96], [.3, .96], [-.09, 1.17], [.09, 1.03]].forEach(([y, z]) => B.add('steuer', 'niro', kugel(.006, 1.323, y, z)));
  steuerrad(B0);
  // Schutzbügel zwischen Rad und Traveller
  B0.add('steuer', 'niro', rohr([[1.63, -.21, bo], [1.63, -.21, 1.4], [1.625, -.205, 1.66], [1.615, -.17, 1.76], [1.61, -.1, 1.8], [1.61, .1, 1.8], [1.615, .17, 1.76], [1.625, .205, 1.66], [1.63, .21, 1.4], [1.63, .21, bo]], .016, { seg: 160, rad: 14 }));
}

// Der Kranz läuft um die Konsole. Die Speichen gehen von ihm schräg nach vorn, knicken vor der Frontplatte ab und laufen in einer Ebene zur Nabe.
function steuerrad(B) {
  const { x, z, R, r, xs, rk, speichen } = RAD, P = (x, q, w) => [x, Math.cos(w) * q, z + Math.sin(w) * q];
  B.add('rad', 'lederbraun', auf(new THREE.TorusGeometry(R, r, 16, 128).rotateY(PI / 2), x, 0, z));
  // Naht des Lederbezugs auf der Innenseite, Manschetten an den Speichen
  B.add('rad', 'schwarz', flaeche(180, 1, (u, t) => P(x + (t - .5) * .003, R - r - .0006, u * 2 * PI)));
  for (let k = 0; k < speichen; k++) {
    const w = (k + .5) / speichen * 2 * PI, m = (a, b, t) => lerp(a, b, t);
    B.add('rad', 'niro', rohr([P(x + .004, R - .004, w), P(m(x, xs, .45), m(R, rk, .45), w), P(m(x, xs, .8), m(R, rk, .8), w), P(xs - .006, rk - .012, w), P(xs, rk - .06, w), P(xs, rk * .5, w), P(xs, .02, w)], .01, { seg: 60, rad: 12 }));
    B.add('rad', 'lederbraun', draht(P(x - .001, R - .003, w - .02), P(x - .001, R - .003, w + .02), r + .0015, 14));
  }
  // Weiße Scheibe an der Frontplatte, Welle, polierte Nabe mit schwarzer Kappe
  const nabe = (m, pr) => B.add('rad', m, dreh(pr, 0, 0, 0, 36).rotateZ(-PI / 2).translate(0, z, 0));
  nabe('weiss', [[.06, 1.44], [.06, 1.456], [.054, 1.461], [0, 1.461]]); nabe('niro', [[.016, 1.45], [.016, xs - .015]]);
  nabe('niro', [[0, xs - .02], [.024, xs - .02], [.0265, xs - .016], [.0265, xs + .05], [.024, xs + .054], [0, xs + .054]]); nabe('schwarz', [[.02, xs + .053], [.02, xs + .062], [.014, xs + .067], [0, xs + .068]]);
}

function winsch(B, teil, x, y, z, r, h) {
  B.add(teil, 'schwarz', dreh([[r * 1.25, 0], [r * 1.25, h * .12], [r * 1.1, h * .16]], x, y, z)); B.add(teil, 'alu', dreh([[r * 1.12, h * .14], [r * .95, h * .3], [r * .92, h * .6], [r * 1.05, h * .72]], x, y, z));
  B.add(teil, 'schwarz', dreh([[r * 1.05, h * .72], [r * 1.18, h * .8], [r * 1.18, h * .92], [r * .8, h], [.018, h]], x, y, z)); B.add(teil, 'niro', dreh([[.018, h * .9], [.03, h * 1.01], [.0, h * .9]], x, y, z));
}
function klampe(B, x, y, z, gier = 0) { const l = .11; B.add('klampen', 'alu', auf(rohr([[-l, 0, .045], [-.05, 0, .05], [.05, 0, .05], [l, 0, .045]], .01), x, y, z, { gier })); [-.035, .035].forEach(d => B.add('klampen', 'alu', auf(draht([d, 0, 0], [d, 0, .05], .011, 10), x, y, z, { gier }))); }

function decksbeschlaege(B) {
  beide(s => {
    winsch(B, 'winschen', 1.72, s * (F.schulterY(1.72) - .065), F.schulterZ(1.72) + .01, .062, .16); winsch(B, 'winschen', 3.42, s * .62, F.dachZ(3.42, .62), .05, .13);
    B.add('winschen', 'schwarz', kasten(1.95, 2.17, s * (F.schulterY(2.05) - .065) - .06, s * (F.schulterY(2.05) - .065) + .06, F.schulterZ(2.05), F.schulterZ(2.05) + .055, .01));
    for (let i = 0; i < 3; i++) B.add('winschen', 'alu', kasten(1.98, 2.1, s * (F.schulterY(2.05) - .065) - .045 + i * .035, s * (F.schulterY(2.05) - .065) - .025 + i * .035, F.schulterZ(2.05) + .055, F.schulterZ(2.05) + .068));
    // Handlauf achtern, Genuaschiene vorn
    const hy = x => lerp(.97, .4, glatt(x, 3.6, 8.7) * .55 + .45 * clamp((x - 3.6) / 4.7));
    const L = (x0, x1, o) => [...Array(16)].map((_, i) => { const x = lerp(x0, x1, i / 15), y = hy(x); return [x, s * y, F.dachZ(x, y) + o]; });
    B.add('handlauf', 'alu', rohr(L(3.95, 5.75, .045), .014)); [3.98, 4.55, 5.15, 5.72].forEach(x => { const y = hy(x), z = F.dachZ(x, y); B.add('handlauf', 'alu', draht([x, s * y, z - .01], [x, s * y, z + .045], .013, 8)); });
    B.add('genuaschiene', 'alu', rohr(L(6.0, 8.2, .012), .014, { rad: 6 })); [6.0, 8.22].forEach(x => { const y = hy(x); B.add('genuaschiene', 'zink', kasten(x - .035, x + .035, s * y - .028, s * y + .028, F.dachZ(x, y) - .01, F.dachZ(x, y) + .04, .01)); });
    { const x = 6.62, y = hy(x), z = F.dachZ(x, y); B.add('genuaschiene', 'zink', kasten(x - .07, x + .07, s * y - .03, s * y + .03, z + .02, z + .05, .01)); B.add('genuaschiene', 'schwarz', auf(new THREE.TorusGeometry(.028, .014, 8, 20), x, s * y, z + .09)); }
    // Fallenumlenker und Leinen vom Mastfuß nach achtern
    [[6.55, .36], [6.3, .78]].forEach(([x, y], k) => { const z = F.dachZ(x, y); B.add('leinen', 'schwarz', auf(kasten(-.03, .03, -.085, .085, 0, .035, .01), x, s * y, z, { nick: dachNick(x, y), roll: dachRoll(x, s * y) })); [-.045, 0, .045].forEach(d => B.add('leinen', 'alu', dreh([[0, .036], [.018, .036], [.018, .03]], x, s * (y + d), z, 12)));
      const f = k ? ['leineW', 'leineB'] : s > 0 ? ['leineW', 'leineB'] : ['leineR', 'leineG'];
      f.forEach((c, i) => { const d = (i - .5) * .045, y0 = .1 + .02 * i + k * .05; B.add('leinen', c, rohr([[7.06, s * y0, F.dachZ(7.06, y0) + .05], [6.8, s * lerp(y0, y + d, .5), F.dachZ(6.8, lerp(y0, y, .5)) + .035], [x, s * (y + d), z + .02], [x - .12, s * (y + d), F.dachZ(x - .12, y + d) + .006]], .005, { rad: 5 })); }); });
    // Leinentunnel aus GFK achtern der Umlenker
    [[5.2, 6.44, .365, .36, .058], [5.8, 6.2, .84, .785, .085]].forEach(([x0, x1, y0, y1, w]) => B.add('aufbau', 'gfk', flaeche(24, 6, (u, t) => { const e = Math.min(1, (1 - u) * 14), x = lerp(x0, x1, u), y = lerp(y0, y1, u) + [-1, -.99, -.72, 0, .72, .99, 1][Math.round(t * 6)] * w, h = [-.01, .004, .036, .04, .036, .004, -.01][Math.round(t * 6)]; return [x, s * y, F.dachZ(x, y) + h * (e < .5 ? .9 : 1) * (x0 > 5.5 ? Math.min(1, u * 5 + .1) : 1)]; })));
    [[6.44, .36, .053], [6.2, .785, .078]].forEach(([x, y, w]) => B.add('aufbau', 'schwarz', flaeche(1, 8, (u, t) => { const q = y + (t * 2 - 1) * w; return [x - .002, s * q, F.dachZ(x, q) + (u ? .032 * Math.min(1, (1 - Math.abs(t * 2 - 1)) * 4) : 0)]; })));
    // Fallenstopper vor der Winsch am Niedergang
    B.add('winschen', 'schwarz', kasten(3.6, 3.78, s * .62 - .075, s * .62 + .075, F.dachZ(3.69, .62) - .01, F.dachZ(3.69, .62) + .05, .008)); [-.045, 0, .045].forEach(d => B.add('winschen', 'alu', kasten(3.62, 3.72, s * .62 + d - .012, s * .62 + d + .012, F.dachZ(3.69, .62) + .05, F.dachZ(3.69, .62) + .064, .003)));
    klampe(B, 10.32, s * .24, F.deckZ(10.32, .24), s * -.36); klampe(B, 4.75, s * (F.breite(4.75) - .04), F.deckskante(4.75) + .05); klampe(B, .8, s * (F.breite(.8) - .055), F.deckskante(.8) + .05, s * .15);
    // Püttinge
    [[6.62, .035], [6.24, 0]].forEach(([x, d], k) => { const y = 1.2 - k * .03, z = F.deckZ(x, y); B.add('puettinge', 'niro', kasten(x - .07, x + .07, s * y - .045, s * y + .045, z, z + .008, .008)); (k ? [0] : [-.045, 0, .045]).forEach(e => B.add('puettinge', 'niro', kasten(x + e - .008, x + e + .008, s * y - .02, s * y + .02, z, z + .055))); });
    reling(B, s);
    // Einfüllstutzen auf dem Laufdeck
    B.add('klampen', 'niro', dreh([[0, .006], [.03, .006], [.036, 0]], 4.3, s * (F.breite(4.3) - .2), F.deckZ(4.3, 1.5) + .004)); if (s > 0) B.add('klampen', 'niro', dreh([[0, .006], [.03, .006], [.036, 0]], 4.45, F.breite(4.45) - .2, F.deckZ(4.45, 1.5) + .004));
  });
  // Bug: Ankerkasten, Ankerwinsch, Bugbaum mit Anker, Bugkorb
  const dz = x => F.deckZ(x, 0);
  B.add('klampen', 'schwarz', rohr([[9.83, -.42, 0], [9.83, .42, 0], [10.26, .22, 0], [10.26, -.22, 0], [9.83, -.42, 0]].map(p => [p[0], p[1], F.deckZ(p[0], p[1]) + .004]), .003, { eng: true, rad: 4 }));
  B.add('ankerwinsch', 'niro', platte([[10.38, -.09], [10.62, -.07], [10.62, .07], [10.38, .09]], dz(10.5), dz(10.5) + .035, { r: .05, fase: .01 })); B.add('ankerwinsch', 'niro', dreh([[.075, .03], [.07, .06], [.045, .07], [.062, .085], [.066, .1], [0, .105]], 10.46, 0, dz(10.46))); B.add('ankerwinsch', 'niro', auf(kasten(-.05, .06, -.035, .035, 0, .07, .02), 10.58, 0, dz(10.58) + .03, { nick: -.2 }));
  const bz = x => lerp(1.27, 1.29, clamp((x - 10.6) / 1.35));
  beide(s => B.add('bugbaum', 'schwarz', flaeche(24, 5, (u, t) => { // Verkleidung läuft vom Deck über den Steven nach vorn
    const x = lerp(10.62, 11.98, u), aus = Math.max(x < 11.05 ? F.breite(x) + .035 : 0, lerp(.13, .045, clamp((x - 11.05) / .9))), h = lerp(.05, .15, glatt(x, 10.6, 11.15)) * lerp(1, .55, clamp((x - 11.2) / .8)), q = [[Math.max(.0, aus - .06), 0], [aus - .012, 0], [aus, -.012], [aus, -h * .7], [aus * .75, -h], [x > 11.1 ? 0 : aus * .75, -h]][Math.round(t * 5)]; return [x, s * q[0], bz(x) + .03 + q[1]]; })));
  B.add('bugbaum', 'schwarz', flaeche(8, 2, (u, t) => { const x = lerp(11.12, 11.98, u), a = Math.max(.04, lerp(.13, .045, clamp((x - 11.05) / .9)) - .05); return [x, (t * 2 - 1) * a, bz(x) + .028]; })); B.add('bugbaum', 'schwarz', kasten(11.96, 11.985, -.045, .045, 1.24, 1.32));
  B.add('bugbaum', 'niro', rohr([[11.93, 0, 1.31], [11.93, 0, 1.36], [11.97, 0, 1.36], [11.97, 0, 1.31]], .006)); B.add('bugbaum', 'niro', draht([11.7, 0, 1.2], [11.07, 0, .98], .008, 8));
  // Anker mit Schaft und breiter Schaufel, Kette
  B.add('anker', 'zink', rohr([[11.05, .06, 1.33], [11.45, .06, 1.3], [11.72, .06, 1.22], [11.74, .05, 1.05], [11.62, .04, .97]], .016)); B.add('anker', 'zink', flaeche(14, 12, (u, t) => { const v = t * 2 - 1, w = .17 * Math.sin(Math.min(1, u * 1.15 + .12) * PI * .82); return [lerp(11.76, 11.34, u) , .04 + v * w, .93 + .09 * v * v + .1 * u * u - .02]; }));
  for (let i = 0; i < 16; i++) { const x = lerp(10.66, 11.04, i / 15); B.add('anker', 'zink', auf(new THREE.TorusGeometry(.016, .0045, 6, 12).scale(1.35, 1, 1), x, .055, lerp(dz(10.66) + .06, 1.33, i / 15), { roll: i % 2 ? PI / 2 : 0 })); }
}

function reling(B, s) {
  const by = x => F.breite(x) - .045, dk = x => F.deckskante(x) + .05, H = .62, st = [2.5, 3.95, 5.5, 7.15, 8.8];
  const top = x => [x, s * (by(x) - .02), dk(x) + H];
  st.forEach(x => { B.add('reling', 'niro', draht([x, s * by(x), dk(x) - .02], top(x), .0125, 10)); B.add('reling', 'niro', dreh([[.028, 0], [.022, .03], [.014, .05]], x, s * by(x), dk(x) - .01, 14)); });
  // Bugkorb: zwei Hälften mit abgesenkter Mitte
  const zb = dk(10.3);
  B.add('bugkorb', 'niro', rohr([[9.72, s * by(9.72), dk(9.72) - .02], [9.98, s * (by(9.98) + .01), dk(9.98) + .36], [10.24, s * (by(10.24) + .03), zb + .6], [10.5, s * .28, zb + .655], [10.98, s * .245, zb + .66], [11.12, s * .24, zb + .62], [11.13, s * .22, zb + .46], [11.12, s * .12, zb + .31], [11.12, 0, zb + .29]], .0135, { seg: 80 }));
  B.add('bugkorb', 'niro', rohr([[10.62, s * (by(10.62) + .0), dk(10.62) - .03], [10.72, s * .235, zb + .3], [10.86, s * .25, zb + .655]], .0125)); B.add('bugkorb', 'niro', rohr([[9.93, s * (by(9.93) + .01), dk(9.93) + .29], [10.35, s * .29, zb + .33], [10.73, s * .235, zb + .32]], .0115));
  // Heckkorb
  const pb = [[1.75, s * by(1.75), dk(1.75) - .02], [1.55, s * (by(1.55) + .005), dk(1.55) + .5], [1.35, s * (by(1.35) + .005), dk(1.35) + .64], [.75, s * (by(.75) + .01), dk(.75) + .68], [.45, s * 1.08, dk(.5) + .68], [.36, s * .95, dk(.5) + .66], [.34, s * .82, dk(.5) + .58], [.42, s * .8, dk(.5) + .15]];
  B.add('heckkorb', 'niro', rohr(pb, .0135, { seg: 80 })); B.add('heckkorb', 'niro', rohr([[1.6, s * (by(1.6) + .003), dk(1.6) + .33], [.8, s * (by(.8) + .01), dk(.8) + .35], [.44, s * 1.07, dk(.5) + .35], [.36, s * .82, dk(.5) + .34]], .0115)); B.add('heckkorb', 'niro', rohr([[.7, s * by(.7), dk(.7) - .02], [.68, s * (by(.7) + .01), dk(.7) + .67]], .0125, { eng: true }));
  // Relingsdrähte, blaue Polster am Cockpit
  const zug = (h, a, b) => { const k = [a, ...st.map(x => [x, s * (by(x) - .02 * h / H), dk(x) + h - .015]), b]; for (let i = 1; i < k.length; i++) B.add('reling', 'draht', draht(k[i - 1], k[i], .0028)); };
  zug(H, [1.5, s * (by(1.5) + .005), dk(1.5) + .55], [10.2, s * (by(10.2) + .03), zb + .57]); zug(.31, [1.62, s * by(1.62), dk(1.62) + .31], [9.93, s * (by(9.93) + .01), dk(9.93) + .29]);
  B.add('reling', 'navy', rohr([[1.68, s * (by(1.68)), dk(1.68) + .56], [2.42, s * (by(2.42) - .02), dk(2.42) + .6]], .035, { eng: true, rad: 14 }));
  if (s > 0) { B.add('heckkorb', 'niro', draht([.42, 1.04, dk(.5) + .66], [.42, 1.04, dk(.5) + .8], .012, 10)); B.add('heckkorb', 'weiss', dreh([[.02, 0], [.05, .02], [.055, .05], [.035, .08], [0, .088]], .42, 1.04, dk(.5) + .8)); }
}

// ---------- Rigg ----------
const LUM = 2.62, BAUM = 5.05, baumZ = 2.5;
const saling = [[6.45, 1.17, .36], [10.9, .92, .28]];    // Höhe, halbe Spannweite, Pfeilung
const VOR0 = [11.02, 0, 1.42], VOR1 = [F.mastX(14.3) + .1, 0, 14.3];
function rigg(B) {
  const M = F.mastX, top = F.MASTTOP;
  B.add('mast', 'alu', flaeche(1, 28, (u, t) => { const z = lerp(F.MASTFUSS - .02, top, u), a = t * 2 * PI; return [M(z) + .098 * Math.cos(a) * (Math.cos(a) < 0 ? .95 : 1), .062 * Math.sin(a), z]; }));
  B.add('mast', 'schwarz', kasten(6.98, 7.22, -.09, .09, F.dachZ(7.1) - .01, F.dachZ(7.1) + .03, .02)); B.add('mast', 'zink', draht([M(1.75) - .1, 0, 1.75], [M(16.4) - .1, 0, 16.4], .009, 6));
  B.add('mast', 'alu', kasten(M(top) - .2, M(top) + .16, -.035, .035, top - .06, top, .01));
  beide(s => {
    const n = saling.map(([z, w, p]) => [M(z) - p, s * w, z + .05]);
    n.forEach((e, i) => { const z = saling[i][0], a = [M(z) - .02, s * .05, z]; B.add('salinge', 'schwarz', flaeche(1, 14, (u, t) => { const an = t * 2 * PI, k = lerp(1, .7, u); return [lerp(a[0], e[0], u) + .034 * k * Math.cos(an), lerp(a[1], e[1], u), lerp(a[2], e[2], u) + .012 * k * Math.sin(an)]; })); B.add('salinge', 'schwarz', kugel(.02, ...e)); });
    const P = [[6.665, s * 1.2, F.deckZ(6.6, 1.2) + .05], [6.62, s * 1.2, F.deckZ(6.6, 1.2) + .05], [6.575, s * 1.2, F.deckZ(6.6, 1.2) + .05], [6.24, s * 1.17, F.deckZ(6.24, 1.17) + .05]];
    const w = (a, b, r = .0035) => B.add('wanten', 'draht', draht(a, b, r));
    w(P[0], n[0]); w(n[0], n[1]); w(n[1], [M(14.2), s * .06, 14.2]);                 // Oberwant
    w(P[1], [n[0][0] - .015, n[0][1], n[0][2]]); w(n[0], [M(10.8), s * .06, 10.8]);  // Mittelwant
    w(P[2], [M(6.35), s * .06, 6.35]); w(P[3], [M(6.25) - .05, s * .06, 6.25], .003); // Unterwanten
    P.forEach((p, i) => { const z = [n[0], n[0], [M(6.35), s * .06, 6.35], [M(6.25), s * .06, 6.25]][i], d = V(...z).sub(V(...p)).normalize(), q = (k) => { const v = V(...p).addScaledVector(d, k); return [v.x, v.z, v.y]; }; B.add('wanten', 'niro', draht(q(0), q(.32), .0065, 8)); B.add('wanten', 'schwarz', draht(q(.32), q(.38), .009, 8)); });
    // Flaggleine
    B.add('leinen', 'leineW', draht([n[0][0] + .06, s * .8, 6.5], [6.4, s * 1.1, F.deckZ(6.4, 1.1) + .2], .0022, 4));
    // Lampen auf den Salingen gibt es nicht; Decksstrahler am Mast s.u.
  });
  // Achterstag: geteilt, Talje an Backbord
  const tl = [1.75, 0, 4.6]; B.add('achterstag', 'draht', draht([M(top) - .19, 0, top - .02], tl, .0035)); B.add('achterstag', 'draht', draht(tl, [.5, .98, 1.12], .003)); B.add('achterstag', 'draht', draht(tl, [.86, -.7, 2.45], .003)); B.add('achterstag', 'schwarz', kasten(.83, .89, -.73, -.67, 2.36, 2.46, .01)); [-.02, 0, .02].forEach(d => B.add('achterstag', 'leineW', draht([.86 + d, -.7, 2.38], [.52 + d, -.98, 1.25], .004))); B.add('achterstag', 'schwarz', kasten(.48, .56, -1.02, -.94, 1.14, 1.27, .01));
  // Topp: Windex, Windgeber, Dreifarbenlaterne, UKW-Antenne
  const tx = M(top); B.add('topp', 'schwarz', draht([tx - .1, 0, top], [tx - .1, 0, top + .32], .004)); B.add('topp', 'schwarz', draht([tx - .32, .06, top + .3], [tx + .14, -.05, top + .3], .005)); B.add('topp', 'rot', flaeche(1, 1, (u, t) => [tx - .32 - .08 * u, .06, top + .27 + .06 * t]));
  B.add('topp', 'schwarz', rohr([[tx + .12, 0, top], [tx + .35, .02, top + .05], [tx + .48, .03, top + .16]], .007)); for (let k = 0; k < 3; k++) { const a = k * 2.094; B.add('topp', 'schwarz', kugel(.02, tx + .48 + Math.cos(a) * .05, .03 + Math.sin(a) * .05, top + .18)); }
  B.add('topp', 'weiss', dreh([[.035, 0], [.035, .1], [.02, .115], [0, .115]], tx + .02, 0, top + .02)); B.add('topp', 'schwarz', dreh([[.038, 0], [.038, .025]], tx + .02, 0, top)); B.add('topp', 'weiss', draht([tx - .02, .03, top], [tx - .02, .03, top + .9], .0035));
  // Dampferlicht / Decksstrahler, Mastwinsch, Spibaumbeschlag
  B.add('mast', 'schwarz', kasten(M(7.3) + .09, M(7.3) + .17, -.04, .04, 7.22, 7.34, .01)); { const g = new THREE.LatheGeometry([[.05, 0], [.05, .03], [.036, .04], [.036, .09], [.046, .1], [.046, .12], [0, .125]].map(p => new THREE.Vector2(...p)), 20); g.rotateX(-PI / 2); B.add('mast', 'zink', g.translate(M(2.4), 2.4, -.06)); }
  beide(s => B.add('mast', 'alu', rohr([[M(2.2) + .02, s * .07, 2.1], [M(2.2) + .02, s * .09, 2.16], [M(2.2) + .02, s * .09, 2.24], [M(2.2) + .02, s * .07, 2.3]], .007)));
  [[.03, 'leineW'], [-.03, 'leineR'], [.05, 'leineB'], [-.05, 'leineG']].forEach(([y, c], i) => B.add('leinen', c, draht([M(1.75) - .11 + .18 * (i % 2), y * 1.4, 1.75], [M(14) - .1 + .18 * (i % 2), y * 1.2, 14], .004, 5)));
  // Vorstag mit Facnor-Rollanlage
  const r = V(...VOR1).sub(V(...VOR0)).normalize(), vp = k => { const v = V(...VOR0).addScaledVector(r, k); return [v.x, v.z, v.y]; };
  B.add('rollanlage', 'draht', draht([11.07, 0, 1.28], vp(0), .005)); const tr = new THREE.LatheGeometry([[.02, 0], [.115, .0], [.118, .012], [.118, .02], [.06, .025], [.06, .085], [.118, .09], [.118, .11], [.05, .125], [.045, .2], [.036, .32], [.036, .62], [.03, .66]].map(p => new THREE.Vector2(...p)), 28).applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), r)); const v0 = V(...VOR0); B.add('rollanlage', 'schwarz', tr.translate(v0.x, v0.y, v0.z)); B.add('rollanlage', 'zink', draht(vp(.6), vp(12.9), .017, 10)); B.add('rollanlage', 'schwarz', draht(vp(12.35), vp(12.5), .034, 12));
  B.add('rollanlage', 'leineW', rohr([vp(.05), [10.7, .3, 1.36], [9.6, .6, 1.34], [8.8, F.breite(8.8) - .1, 1.34], [5.5, F.breite(5.5) - .12, 1.19], [2.4, F.breite(2.4) - .1, 1.16]], .004, { rad: 5, seg: 60 }));
  // Baum, Niederholer, Großschot
  const bx0 = M(baumZ) - .13, bx1 = bx0 - BAUM; B.add('baum', 'alu', flaeche(1, 24, (u, t) => { const a = t * 2 * PI; return [lerp(bx0, bx1, u), .062 * Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** .75, baumZ + .03 * u + .095 * Math.sign(Math.sin(a)) * Math.abs(Math.sin(a)) ** .8]; }));
  [bx0, bx1].forEach((x, i) => B.add('baum', 'zink', kasten(x - .012, x + .012, -.06, .06, baumZ - .085 + .03 * i, baumZ + .085 + .03 * i, .01))); B.add('baum', 'niro', kasten(bx0 - .02, M(baumZ) - .08, -.02, .02, baumZ - .03, baumZ + .03));
  const nz = F.dachZ(7) + .1, na = [M(1.9) - .12, 0, nz], nb = [bx0 - 1.25, 0, baumZ - .1]; [-.02, .02].forEach(d => B.add('baum', 'leineW', draht([na[0], d, na[2]], [nb[0], d, nb[2]], .005))); [[na, 0], [nb, 1]].forEach(([p]) => B.add('baum', 'schwarz', auf(kasten(-.05, .05, -.022, .022, -.035, .035, .01), ...p, { nick: -.6 })));
  [-.05, .05].forEach((d, i) => { B.add('grossschot', 'leineW', draht([1.71, d, 1.0], [bx1 + .35 + i * .25, d * .6, baumZ - .12], .005)); B.add('grossschot', 'schwarz', kasten(bx1 + .31 + i * .25, bx1 + .39 + i * .25, d * .6 - .02, d * .6 + .02, baumZ - .2, baumZ - .07, .01)); B.add('grossschot', 'leineW', draht([1.71, d * .5, 1.0], [bx1 + .4 + i * .2, d * .3, baumZ - .12], .005)); }); B.add('grossschot', 'schwarz', kasten(1.67, 1.75, -.07, .07, .98, 1.08, .01));
  B.add('baum', 'draht', draht([M(top) - .15, .01, top - .08], [bx1 + .03, 0, baumZ + .13], .0025));  // Dirk
}

// ---------- Sprayhood ----------
function sprayhood(B) {
  const yF = x => F.schulterY(x), fuss = a => { const c = Math.max(0, Math.cos(a)), x = 3.02 + 1.0 * c ** .62, y = 1.09 * Math.sin(a); return [x, y, (x > 3.15 ? F.dachZ(x, Math.min(Math.abs(y), yF(x))) : F.schulterZ(x)) + .006 + .1 * Math.exp(-((y / .46) ** 6)) * (x < 5 ? 1 : 0) * .6]; };
  const bogen = (x0, x1, w, h) => a => { const s = Math.sin(a), c = Math.max(0, Math.cos(a)), z0 = F.schulterZ(x0) + .01; return [lerp(x0, x1, c ** .5), w * Math.sign(s) * Math.abs(s) ** .62, z0 + (h - z0) * c ** .58]; };
  const b1 = bogen(3.0, 3.2, 1.08, 2.2), b2 = bogen(2.72, 2.16, 1.1, 2.23), mix = (p, q, t, w = 0) => [0, 1, 2].map(i => lerp(p[i], q[i], t) + (i === 2 ? w * Math.sin(PI * t) : 0));
  const A = u => (u - .5) * PI * .998, n = 120, m = 20, vor = (u, t) => mix(fuss(A(u)), b1(A(u)), t, 0), hin = (u, t) => mix(b1(A(u)), b2(A(u)), t, .035 * Math.max(0, Math.cos(A(u))));
  const felder = [[.13, .37], [.395, .605], [.63, .87]], tg = .16, th = .88;
  const stueck = (mat, f, u0, u1, t0, t1, nn = 14, mm = 10) => B.add('sprayhood', mat, flaeche(nn, mm, (u, t) => f(lerp(u0, u1, u), lerp(t0, t1, t)), (u, t, q) => [q[0] * 3, q[1] * 3]));
  stueck('tuch', vor, 0, 1, 0, tg, n, 3); stueck('tuch', vor, 0, 1, th, 1, n, 2); let k = 0; for (const [a, b] of felder) { stueck('tuch', vor, k, a, tg, th); stueck('klar', vor, a, b, tg, th, 18, 10); k = b; } stueck('tuch', vor, k, 1, tg, th);
  stueck('tuch', hin, 0, 1, 0, 1, n, 12);
  [b1, b2].forEach(b => B.add('sprayhood', 'niro', rohr([...Array(40)].map((_, i) => { const p = b(A(i / 39)); return [p[0], p[1] * .99, p[2] - .012]; }), .0115, { seg: 100 })));
  for (let i = 0; i <= 14; i++) { const p = vor(i / 14, .06); B.add('sprayhood', 'niro', kugel(.009, ...p)); }
}

export function baueObrigado() {
  const B = new Bau(); rumpf(B); anhaenge(B); deck(B); rigg(B); sprayhood(B);
  return B.fertig();
}
