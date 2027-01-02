/** 3D-Ansicht. Alles hängt in einer Gruppe mit den Achsen der Physik (x Nord, y Ost, z unten). */
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { DEG, KNOT, type Flow, type Hull, type Rig, type Triple } from "./protocol";
import { SUN, skyDome } from "./sky";
import { Spray, type Probe } from "./spray";
import { Water } from "./water";

const INK = "#14304a";
const WIND = "#b0227d";
const STRIPS = 15;
/** Punkte je Segelschnitt */
const ACROSS = 10;
const ROWS = STRIPS + 2;
const TRACK = 1500;
const STREAKS = 90;
const AREA = 45;

/** Aussehen eines Boots. Achsen der Physik: x vorn, y Steuerbord, z unten, Ursprung am Bezugspunkt */
export interface Look {
  body: THREE.Object3D;
  /** Stellen am Vorschiff, an denen es spritzt */
  probes: Probe[];
  /** Wasserlinie: Bug, Heck, halbe Breite am Heck */
  bow: number;
  stern: number;
  /** Länge der Wasserlinie, m */
  lwl: number;
  beam: number;
  /** Auge an Bord auf der Steuerbordseite, wechselt nach Luv */
  eye: THREE.Vector3;
  /** Lage der Vorlieken von Groß, Fock und Code 0 über der Höhe */
  luff?: ((z: number) => number)[];
  /** `clews`: Schothörner von Fock und Code 0, soweit sie stehen */
  move(rudder: number, boom: number, clews: (THREE.Vector3 | undefined)[]): void;
}

export type View = "outside" | "bow" | "aboard";

/** Tuch mit Bahnen, beim Groß mit fünf Latten und Reffreihen */
function cloth(reefs?: number[]) {
  const c = document.createElement("canvas");
  c.width = 64;
  c.height = 1024;
  const g = c.getContext("2d")!;
  g.fillStyle = reefs ? "#fbfaf4" : "#f7f8f8";
  g.fillRect(0, 0, 64, 1024);
  g.fillStyle = "rgb(110 120 130 / 0.28)";
  for (let y = 40; y < 1024; y += 68) g.fillRect(0, y, 64, 2);
  g.fillStyle = "rgb(70 80 92 / 0.75)";
  if (reefs) {
    for (const t of [0.18, 0.33, 0.47, 0.63, 0.79]) g.fillRect(0, 1024 * (1 - t), 64, 4);
    // Reffbändsel, Verstärkung an Vor- und Achterliek
    for (const r of reefs) {
      const y = 1024 * r;
      for (let x = 6; x < 64; x += 9) g.fillRect(x, y - 3, 1.5, 6);
      g.fillRect(0, y - 7, 3, 14);
      g.fillRect(61, y - 7, 3, 14);
    }
  }
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  return t;
}

export class Scene {
  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private camera = new THREE.PerspectiveCamera(42, 1, 0.5, 5000);
  private orbit: OrbitControls;
  private world = new THREE.Group();
  private boat = new THREE.Group();
  private look?: Look;
  /** Rechennetz und Boot in schön */
  private mesh?: Look;
  private fancy?: Look;
  private sails: THREE.Mesh<THREE.BufferGeometry>[] = [];
  /** aufgerolltes Tuch an Vorstag und Code-0-Vorliek */
  private rolls: THREE.Mesh<THREE.BufferGeometry>[] = [];
  /** gerefftes Tuch auf dem Baum */
  private bundle = new THREE.Mesh();
  private rig?: Rig;
  private uvReef = -1;
  private jibFoot = 4;
  private halyard = new THREE.Line();
  private water = new Water();
  private spray = new Spray();
  private sun = new THREE.DirectionalLight("#fff1dc", 3.2);
  private raw = false;
  private speed = new THREE.Vector3();
  private yaw = 0;
  private lastYaw = 0;
  private windward = 1;
  private buoys: THREE.Group[] = [];
  private mode: View = "outside";
  private track = new THREE.BufferGeometry();
  private trackPoints: number[] = [];
  private streaks: THREE.LineSegments;
  private seeds: Float32Array;
  private lastPos = new THREE.Vector3();
  private lastTime = 0;
  private drawn = 0;
  private lastFrame = 0;
  private frameTime = 16;
  /** Der Start ist immer zäh */
  private nextRelief = performance.now() + 8000;
  private foamAt = new THREE.Vector3();
  private heel = 0;
  private calm = matchMedia("(prefers-reduced-motion: reduce)").matches;

  constructor(private canvas: HTMLCanvasElement) {
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.0;
    this.renderer.shadowMap.enabled = true;
    const dome = new THREE.Scene();
    dome.add(skyDome());
    const pmrem = new THREE.PMREMGenerator(this.renderer);
    this.scene.environment = pmrem.fromScene(dome, 0.02, 1, 6000).texture;
    pmrem.dispose();
    this.scene.environmentIntensity = 0.75;
    this.sun.position.copy(SUN).multiplyScalar(40);
    this.sun.castShadow = true;
    this.sun.shadow.mapSize.set(2048, 2048);
    Object.assign(this.sun.shadow.camera, { left: -13, right: 13, top: 13, bottom: -13, near: 5, far: 80 });
    this.sun.shadow.bias = -0.0006;
    this.sun.shadow.normalBias = 0.03;
    this.sun.target.position.set(0, 7, 0);
    this.sun.position.add(this.sun.target.position);
    this.scene.add(skyDome(), new THREE.HemisphereLight("#dcecf6", "#456d78", 0.7), this.sun, this.sun.target, this.world);
    this.scene.add(this.water.mesh, this.spray.points);
    this.world.rotation.x = Math.PI / 2;

    this.world.add(this.boat);

    this.track.setAttribute("position", new THREE.BufferAttribute(new Float32Array(TRACK * 3), 3));
    const trail = new THREE.Line(this.track, new THREE.LineBasicMaterial({ color: "#ffffff", transparent: true, opacity: 0.45 }));
    trail.frustumCulled = false;
    this.world.add(trail);

    this.seeds = Float32Array.from({ length: STREAKS * 3 }, () => Math.random());
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(STREAKS * 6), 3));
    this.streaks = new THREE.LineSegments(
      g,
      new THREE.LineBasicMaterial({ color: WIND, transparent: true, opacity: 0.4 }),
    );
    this.streaks.frustumCulled = false;
    this.world.add(this.streaks);

    // Tonnen vor Anker, im Raster über Grund; nur bei Strom
    const paint = (color: string) => new THREE.MeshStandardMaterial({ color, roughness: 0.5 });
    for (let i = 0; i < 9; i++) {
      const paintwork = paint(i % 2 ? "#1c8a4b" : "#c8281e");
      const body = new THREE.Mesh(new THREE.CylinderGeometry(0.75, 0.85, 1.3, 20), paintwork);
      const tower = new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.45, 2, 12), paintwork);
      const mark = new THREE.Mesh(i % 2 ? new THREE.ConeGeometry(0.4, 0.8, 16) : new THREE.CylinderGeometry(0.35, 0.35, 0.7, 16), paintwork);
      tower.position.y = 1.6;
      mark.position.y = 3;
      const buoy = new THREE.Group();
      buoy.add(body, tower, mark);
      buoy.visible = false;
      this.buoys.push(buoy);
      this.scene.add(buoy);
    }

    this.orbit = new OrbitControls(this.camera, canvas);
    this.orbit.enableDamping = !this.calm;
    this.orbit.enablePan = false;
    this.view(200);
    new ResizeObserver(() => this.resize()).observe(canvas.parentElement!);
    this.resize();
  }

  /** Kamera in Himmelsrichtung `from` (Grad) neben das Boot, dicht an den Bug oder an Bord stellen */
  view(from: number, mode: View = "outside") {
    this.mode = mode;
    const a = from * DEG;
    const wide = this.canvas.clientWidth > 1.2 * this.canvas.clientHeight;
    const aboard = mode === "aboard";
    const d = aboard ? 0.2 : mode === "bow" ? (wide ? 12 : 16) : wide ? 33 : 44;
    this.orbit.minDistance = aboard ? 0.2 : 5;
    this.orbit.maxDistance = aboard ? 0.2 : 160;
    this.camera.near = aboard ? 0.15 : 0.5;
    this.camera.fov = aboard ? 62 : 42;
    this.camera.updateProjectionMatrix();
    this.orbit.target.copy(this.anchor());
    const up = aboard ? 0.12 : mode === "bow" ? 0.2 : 0.24;
    this.camera.position.copy(this.orbit.target).add(new THREE.Vector3(d * Math.cos(a), up * d, d * Math.sin(a)));
  }

  /** Punkt, um den die Kamera kreist */
  private anchor() {
    if (this.mode === "outside" || !this.look) return new THREE.Vector3(0, 7.2, 0);
    if (this.mode === "bow") return new THREE.Vector3(0.75 * this.look.bow * Math.cos(this.yaw), 1.1, 0.75 * this.look.bow * Math.sin(this.yaw));
    this.boat.updateWorldMatrix(true, false);
    const eye = this.look.eye.clone();
    eye.y *= this.windward;
    return this.boat.localToWorld(eye);
  }

  /** Rechennetz und Wellen ohne Zierde zeigen */
  set calculation(on: boolean) {
    this.raw = on;
    this.water.plain = on;
    this.spray.points.visible = !on;
    this.show();
  }

  private show() {
    this.look = this.raw ? this.mesh : (this.fancy ?? this.mesh);
    for (const l of [this.mesh, this.fancy]) if (l) l.body.visible = l === this.look;
  }

  /** Schönes Boot nachreichen, sobald es geladen ist */
  dress(look: Look) {
    this.fancy = look;
    this.boat.add(look.body);
    this.show();
  }

  private resize() {
    const { clientWidth: w, clientHeight: h } = this.canvas.parentElement!;
    if (!w || !h) return;
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
    this.spray.scale = (h * this.renderer.getPixelRatio()) / (2 * Math.tan((21 * Math.PI) / 180));
  }

  build(hull: Hull, rig: Rig) {
    this.rig = rig;
    const [mast, low, top, foot, j, jibLow, jibTop, rudderX] = rig.lines;
    const body = new THREE.Group();
    const [keelAt, rudderAt] = hull.parts;
    const part = (from: number, to: number, color: string) => {
      const tris = [];
      for (let i = 0; i < hull.triangles.length; i += 3) {
        const t = hull.triangles.subarray(i, i + 3);
        if (t[0] >= from && t[0] < to) tris.push(...t);
      }
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(Float32Array.from(hull.vertices), 3));
      g.setIndex(tris);
      // Kanten zeigen das Netz, über das der Druck integriert wird
      const flat = g.toNonIndexed();
      flat.computeVertexNormals();
      const mesh = new THREE.Mesh(flat, new THREE.MeshStandardMaterial({ color, roughness: 0.45, side: THREE.DoubleSide }));
      mesh.castShadow = mesh.receiveShadow = true;
      return mesh;
    };
    const end = hull.vertices.length / 3;
    body.add(part(0, keelAt, "#f7f9f9"), part(keelAt, rudderAt, "#3c5a70"));
    const blade = part(rudderAt, end, "#c9641b");
    blade.position.x = -rudderX;
    const rudder = new THREE.Group();
    rudder.position.x = rudderX;
    rudder.add(blade);
    body.add(rudder);

    const spar = new THREE.MeshStandardMaterial({ color: "#5b6b76", roughness: 0.4 });
    const pole = (r: number, len: number) => new THREE.Mesh(new THREE.CylinderGeometry(r, r, len, 10), spar);
    const m = pole(0.09, top - 1);
    m.rotation.x = Math.PI / 2;
    m.position.set(mast, 0, -(top + 1) / 2);
    const boom = pole(0.06, foot);
    boom.geometry.rotateZ(Math.PI / 2).translate(-foot / 2, 0, 0);
    boom.position.set(mast, 0, -(low - 0.12));
    const stays = new THREE.BufferGeometry().setFromPoints([
      new THREE.Vector3(mast + j, 0, -jibLow),
      new THREE.Vector3(mast, 0, -jibTop),
      new THREE.Vector3(mast, 0, -top),
      new THREE.Vector3(-6, 0, -1.5),
    ]);
    body.add(m, boom, new THREE.Line(stays, new THREE.LineBasicMaterial({ color: INK })));

    // Wasserlinie aus dem Netz: Punkte knapp über Wasser
    const halfBeam = (x: number) => {
      let y = 0;
      for (let i = 0; i < keelAt; i++) {
        const [a, b, c] = hull.vertices.subarray(3 * i, 3 * i + 3);
        if (Math.abs(a - x) < 0.35 && Math.abs(c + 0.1) < 0.3) y = Math.max(y, b);
      }
      return y;
    };
    let bow = 0;
    let stern = 0;
    for (let i = 0; i < keelAt; i++)
      if (Math.abs(hull.vertices[3 * i + 2]) < 0.15) {
        bow = Math.max(bow, hull.vertices[3 * i]);
        stern = Math.min(stern, hull.vertices[3 * i]);
      }
    this.mesh = {
      body,
      probes: [0.97, 0.84, 0.7, 0.53, 0.34].flatMap((f) =>
        [-1, 1].map((side) => ({ at: new THREE.Vector3(f * bow, side * (halfBeam(f * bow) + 0.03), -0.2), side })),
      ),
      bow,
      stern,
      lwl: bow - stern,
      beam: 0.8 * halfBeam(stern),
      eye: new THREE.Vector3(stern + 0.3, 0.95, -3),
      move(r, b) {
        // positiv = dreht nach Steuerbord: Hinterkante nach Steuerbord
        rudder.rotation.z = -r;
        boom.rotation.z = -b;
      },
    };
    this.boat.add(body);
    this.show();

    for (const kind of ["main", "jib", "code0"]) {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(ROWS * ACROSS * 3), 3));
      const index = [];
      for (let r = 0; r < ROWS - 1; r++)
        for (let c = 0; c < ACROSS - 1; c++) {
          const a = r * ACROSS + c;
          index.push(a, a + 1, a + ACROSS, a + 1, a + ACROSS + 1, a + ACROSS);
        }
      g.setIndex(index);
      const uv = Array.from({ length: ROWS * ACROSS }, (_, i) => [(i % ACROSS) / (ACROSS - 1), Math.floor(i / ACROSS) / (ROWS - 1)]);
      g.setAttribute("uv", new THREE.BufferAttribute(new Float32Array(uv.flat()), 2));
      const mat = new THREE.MeshStandardMaterial({
        map: cloth(kind === "main" ? rig.reefs : undefined),
        color: kind === "code0" ? "#dfe7ef" : "#ffffff",
        // etwas Licht scheint durch das Tuch
        emissive: "#f4efe2",
        emissiveIntensity: 0.12,
        side: THREE.DoubleSide,
        roughness: 0.85,
      });
      const mesh = new THREE.Mesh(g, mat);
      mesh.frustumCulled = false;
      mesh.castShadow = mesh.receiveShadow = true;
      this.sails.push(mesh);
      this.boat.add(mesh);
    }
    for (const color of ["#52637a", "#dfe7ef"]) {
      const g = new THREE.CylinderGeometry(1, 1, 1, 10, 40, true);
      const mesh = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ color, roughness: 0.9 }));
      mesh.frustumCulled = false;
      mesh.castShadow = true;
      this.rolls.push(mesh);
      this.boat.add(mesh);
    }
    // Wulst mit Bändseln: alle 0,7 m eingeschnürt
    const profile = Array.from({ length: 57 }, (_, i) => {
      const x = i / 56;
      return new THREE.Vector2(Math.min(1, 12 * x, 12 * (1 - x)) * (0.72 + 0.28 * Math.abs(Math.sin(7 * Math.PI * x))) + 1e-3, x);
    });
    this.bundle = new THREE.Mesh(
      new THREE.LatheGeometry(profile, 14).rotateZ(Math.PI / 2),
      new THREE.MeshStandardMaterial({ color: "#f1eee4", roughness: 0.9 }),
    );
    this.bundle.castShadow = true;
    this.halyard = new THREE.Line(new THREE.BufferGeometry().setFromPoints([new THREE.Vector3(), new THREE.Vector3()]), new THREE.LineBasicMaterial({ color: "#c9ced2" }));
    this.halyard.frustumCulled = false;
    this.boat.add(this.bundle, this.halyard);
  }

  /** `sails`: je Streifen Vorliek, Höhe, Sehne, Winkel, Zirkulation; `camber` in Prozent */
  update(s: Float64Array, sails: Float64Array, waves: Float64Array, camber: Triple, set: number[], rudder: number, boom: number, flow: Flow) {
    const { tws, twd } = flow;
    const pos = new THREE.Vector3(s[1], s[2], s[3]);
    // Neustart: Spur verwerfen
    if (s[0] < this.lastTime) this.trackPoints = [];
    // Das Boot bleibt in der Mitte, die Welt zieht vorbei: genau genug auch nach Stunden
    this.boat.position.set(0, 0, pos.z);
    this.boat.quaternion.set(s[5], s[6], s[7], s[4]);
    this.yaw = Math.atan2(2 * (s[4] * s[7] + s[5] * s[6]), 1 - 2 * (s[6] ** 2 + s[7] ** 2));
    this.water.update(waves, pos.x, pos.y, s[0], tws * KNOT, (twd + 180) * DEG);
    this.drawTrack(pos);
    this.drawBuoys(pos, flow);
    if (!sails.length || !this.sails.length) return;
    this.sails.forEach((m, k) => {
      const strips = sails.subarray(k * STRIPS * 5, (k + 1) * STRIPS * 5);
      m.visible = strips[2] > 0;
      // Unterliek der ganz ausgerollten Fock, für die Dicke der Rolle
      if (k === 1 && set[1] === 1) this.jibFoot = strips[2] / 0.95;
      if (m.visible) this.drawSail(m.geometry, strips, camber[k] / 100, k, set[k]);
    });
    // Schothorn: letzter Punkt der untersten Reihe
    const clew = (k: number) => new THREE.Vector3().fromBufferAttribute(this.sails[k].geometry.attributes.position, ACROSS - 1);
    this.look?.move(rudder, boom, [1, 2].map((k) => (this.sails[k].visible ? clew(k) : undefined)));
    const { y } = clew(0);
    if (Math.abs(y) > 0.3) this.windward = -Math.sign(y);
    this.drawStowed(set, boom);
  }

  /** Die nächsten neun Tonnen eines Rasters, das über Grund ruht */
  private drawBuoys(pos: THREE.Vector3, flow: Flow) {
    const [n, e] = flow.current;
    const speed = Math.hypot(n, e);
    const GRID = 90;
    const [x, y] = [pos.x + flow.moved[0], pos.y + flow.moved[1]];
    const [i0, j0] = [Math.round(x / GRID - 0.35), Math.round(y / GRID - 0.35)];
    for (let i = -1; i <= 1; i++)
      for (let j = -1; j <= 1; j++) {
        // Jede Rasterstelle behält ihre Tonne und damit ihre Farbe
        const slot = (((i0 + i) % 3) + 3) % 3 * 3 + (((j0 + j) % 3) + 3) % 3;
        const b = this.buoys[slot];
        const [bx, by] = [(i0 + i + 0.35) * GRID - x, (j0 + j + 0.35) * GRID - y];
        b.visible = speed > 0.02;
        b.position.set(bx, this.water.height(bx, by) + 0.1, by);
        // Der Strom legt sie an der Kette schräg
        const lean = Math.min(0.35, 0.18 * speed);
        b.rotation.set((lean * e) / (speed || 1), 0, (-lean * n) / (speed || 1));
      }
  }

  private drawTrack(p: THREE.Vector3) {
    const t = this.trackPoints;
    const n = t.length;
    if (!n || Math.hypot(p.x - t[n - 2], p.y - t[n - 1]) > 0.7) t.push(p.x, p.y);
    if (t.length > 2 * TRACK - 2) t.splice(0, 2);
    const a = this.track.attributes.position as THREE.BufferAttribute;
    const point = (i: number, x: number, y: number) => a.setXYZ(i, x, y, -0.03 - this.water.height(x, y));
    for (let i = 0; i < t.length / 2; i++) point(i, t[2 * i] - p.x, t[2 * i + 1] - p.y);
    point(t.length / 2, 0, 0);
    a.needsUpdate = true;
    this.track.setDrawRange(0, t.length / 2 + 1);
  }

  private drawSail(g: THREE.BufferGeometry, v: Float64Array, camber: number, sail: number, set: number) {
    const at = (r: number, k: number) => v[5 * r + k];
    const a = g.attributes.position as THREE.BufferAttribute;
    for (let r = 0; r < ROWS; r++) {
      // Unterliek und Kopf liegen einen halben Streifen außerhalb
      const [i, o] = r === 0 ? [0, 1] : r === ROWS - 1 ? [STRIPS - 1, STRIPS - 2] : [r - 1, r - 1];
      const val = (k: number) => at(i, k) + 0.75 * (at(i, k) - at(o, k));
      const [at0, height, chord, angle] = [val(0), val(1), Math.max(0, val(2)), val(3)];
      const luff = this.look?.luff?.[sail](height) ?? at0;
      // Der Bauch steht auf der Seite, zu der das Segel zieht; ohne Druck hängt es flach
      const belly = camber * Math.tanh(at(i, 4) / 2);
      const [c, s] = [Math.cos(angle), Math.sin(angle)];
      for (let k = 0; k < ACROSS; k++) {
        const x = k / (ACROSS - 1);
        // Wölbungslinie wie in tools/make_polars.py, größte Tiefe bei 40 %
        const y = belly * (x < 0.4 ? (0.8 * x - x * x) / 0.16 : (0.2 + 0.8 * x - x * x) / 0.36);
        a.setXYZ(r * ACROSS + k, luff + chord * (y * s - x * c), chord * (x * s + y * c), -height);
      }
    }
    a.needsUpdate = true;
    g.computeVertexNormals();
    // Reffen nimmt das Tuch unten weg, Latten und Reffreihen wandern mit
    if (sail > 0 || set === this.uvReef) return;
    this.uvReef = set;
    const uv = g.attributes.uv;
    for (let i = 0; i < uv.count; i++) uv.setY(i, 1 - set * (1 - Math.floor(i / ACROSS) / (ROWS - 1)));
    uv.needsUpdate = true;
  }

  /** Aufgerolltes Tuch am Vorliek und das gereffte Groß auf dem Baum */
  private drawStowed([main, ...furled]: number[], boom: number) {
    const [mast, low, top, foot, j, jibLow, jibTop] = this.rig!.lines;
    const [tackX, tack, head, zeroFoot] = this.rig!.code0;
    const luff = (k: number, z: number, line: () => number) => this.look?.luff?.[k](z) ?? line();
    const stays = [
      { low: jibLow + 0.25, top: jibTop, foot: this.jibFoot, x: (z: number) => luff(1, z, () => mast + (j * (jibTop - z)) / (jibTop - jibLow)) },
      { low: tack, top: head, foot: zeroFoot, x: (z: number) => luff(2, z, () => tackX + ((mast - tackX) * (z - tack)) / (head - tack)) },
    ];
    stays.forEach((stay, i) => {
      const [out, roll] = [furled[i], this.rolls[i]];
      // Der Code 0 kommt eingerollt an Deck, die Fock bleibt am Vorstag
      roll.visible = out < 0.995 && (i === 0 || out > 0);
      if (!roll.visible) return;
      const p = roll.geometry.attributes.position;
      const sides = 11;
      for (let n = 0; n < p.count; n++) {
        const s = 1 - Math.floor(n / sides) / 40;
        const z = stay.low + s * (stay.top - stay.low);
        // aufgerollte Breite in dieser Höhe; Lagen von 4 mm mit Luft dazwischen (Setzung)
        const width = stay.foot * Math.min(1 - out, 1 - s);
        const r = Math.sqrt(0.02 ** 2 + (width * 0.004) / Math.PI) * (1 + 0.05 * Math.sin(70 * s));
        const a = ((n % sides) / (sides - 1)) * 2 * Math.PI;
        p.setXYZ(n, stay.x(z) + r * Math.cos(a), r * Math.sin(a), -z);
      }
      p.needsUpdate = true;
      roll.geometry.computeVertexNormals();
    });
    const taken = 1 - main;
    this.bundle.visible = taken > 0.01;
    const goose = luff(0, low, () => mast);
    this.bundle.position.set(goose, 0, -low - 0.02);
    this.bundle.rotation.z = -boom;
    const thick = 0.32 * Math.sqrt(taken);
    this.bundle.scale.set(0.97 * foot, 0.8 * thick, thick);
    const height = low + main * (top - low);
    const line = this.halyard.geometry.attributes.position;
    line.setXYZ(0, luff(0, height, () => mast), 0, -height);
    line.setXYZ(1, luff(0, top, () => mast), 0, -top);
    line.needsUpdate = true;
  }

  /** Windfäden ziehen mit dem wahren Wind über das Wasser */
  private drawWind(tws: number, twd: number, time: number, pos: THREE.Vector3) {
    const a = this.streaks.geometry.attributes.position as THREE.BufferAttribute;
    const [dx, dy] = [-Math.cos(twd * DEG), -Math.sin(twd * DEG)];
    const v = tws * KNOT;
    const wrap = (x: number) => ((((x + AREA) % (2 * AREA)) + 2 * AREA) % (2 * AREA)) - AREA;
    for (let i = 0; i < STREAKS; i++) {
      const [sx, sy, sz] = this.seeds.subarray(3 * i, 3 * i + 3);
      const h = 1 + 17 * sz;
      // Höhenprofil der Physik (z0 = 5 mm, Bezug 10 m)
      const vh = (v * Math.log(h / 0.005)) / Math.log(10 / 0.005);
      const x = wrap(sx * 2 * AREA + dx * vh * time - pos.x);
      const y = wrap(sy * 2 * AREA + dy * vh * time - pos.y);
      const len = 0.35 * vh;
      a.setXYZ(2 * i, x, y, -h);
      a.setXYZ(2 * i + 1, x - dx * len, y - dy * len, -h);
    }
    a.needsUpdate = true;
  }

  /** Ruckelt das Bild, sinkt erst die Auflösung, dann entfallen die Schatten */
  private relieve() {
    const now = performance.now();
    const took = now - this.lastFrame;
    this.lastFrame = now;
    // Pausen im Hintergrund zählen nicht
    if (took > 1000) return;
    this.frameTime += 0.04 * (took - this.frameTime);
    if (this.frameTime < 36 || now < this.nextRelief) return;
    this.nextRelief = now + 3000;
    const ratio = this.renderer.getPixelRatio();
    if (ratio > 0.8) {
      this.renderer.setPixelRatio(Math.max(0.8, 0.75 * ratio));
      this.resize();
    } else this.sun.castShadow = false;
  }

  /** Kielwasser, Bugschaum und Gischt seit dem letzten Bild */
  private drawFoam(s: Float64Array, tws: number, twd: number) {
    const pos = new THREE.Vector3(s[1], 0, s[2]);
    const dt = s[0] - this.drawn;
    this.drawn = s[0];
    const look = this.look!;
    if (dt === 0) return;
    // Das eigene Wellensystem folgt der mittleren Krängung, nicht jedem Rollen
    const heel = Math.atan2(2 * (s[4] * s[5] + s[6] * s[7]), 1 - 2 * (s[5] ** 2 + s[6] ** 2)) / DEG;
    this.heel += (heel - this.heel) * (dt < 0 || dt > 2 ? 1 : Math.min(1, dt / 3));
    if (dt < 0 || dt > 2) {
      this.spray.clear();
      this.foamAt.copy(pos);
      this.water.draw(this.renderer, pos.x, pos.z, -1, this.yaw, 0, look.lwl, this.heel);
      return;
    }
    const way = pos.clone().sub(this.foamAt);
    this.foamAt.copy(pos);
    this.speed.lerp(way.clone().divideScalar(dt), Math.min(1, 4 * dt));
    const v = this.speed.length();
    const [c, n] = [Math.cos(this.yaw), Math.sin(this.yaw)];
    const power = Math.min(1.2, (v / 3.4) ** 2);
    const put = (x: number, y: number, size: number, amount: number, back: number) =>
      this.water.foam.add(x * c - y * n - way.x * back, x * n + y * c - way.z * back, size, amount);
    const steps = Math.min(12, Math.ceil(way.length() / 0.3));
    for (let i = 0; i < steps; i++) {
      const back = (i + Math.random()) / steps;
      const amount = (power * way.length()) / steps;
      for (let k = 0; k < 3; k++)
        put(look.stern - 0.3 * Math.random(), look.beam * (2 * Math.random() - 1), 0.7 + Math.random(), 0.6 * amount, back);
    }
    const to = (twd + 180) * DEG;
    const wind = new THREE.Vector3(Math.cos(to), 0, Math.sin(to)).multiplyScalar(tws * KNOT);
    if (!this.calm && !this.raw) this.spray.step(dt, look.probes, this.boat, this.speed, wind, this.water);
    this.water.draw(this.renderer, pos.x, pos.z, dt, this.yaw, v, look.lwl, this.heel);
  }

  render(s: Float64Array | undefined, tws: number, twd: number) {
    if (s) {
      const turned = this.yaw - this.lastYaw;
      this.lastYaw = this.yaw;
      this.lastPos.set(s[1], s[2], s[3]);
      this.lastTime = s[0];
      this.drawWind(tws, twd, this.calm ? 0 : s[0], this.lastPos);
      this.boat.updateWorldMatrix(true, false);
      if (this.look) this.drawFoam(s, tws, twd);
      // Die Kamera folgt ihrem Ankerpunkt, an Bord dreht sie mit
      const offset = this.camera.position.clone().sub(this.orbit.target);
      if (this.mode !== "outside") offset.applyAxisAngle(new THREE.Vector3(0, -1, 0), turned);
      if (this.mode === "aboard") this.orbit.target.lerp(this.anchor(), this.orbit.target.distanceTo(this.anchor()) > 1.2 ? 0.1 : 1);
      else this.orbit.target.copy(this.anchor());
      this.camera.position.copy(this.orbit.target).add(offset);
    }
    this.orbit.update();
    this.relieve();
    this.renderer.render(this.scene, this.camera);
  }
}
