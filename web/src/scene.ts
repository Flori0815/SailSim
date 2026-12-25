/** 3D-Ansicht. Alles hängt in einer Gruppe mit den Achsen der Physik (x Nord, y Ost, z unten). */
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { DEG, KNOT, type Hull } from "./protocol";

const WATER = new THREE.Color("#a9cbd6");
const SKY = new THREE.Color("#e3eef1");
const INK = "#14304a";
const WIND = "#b0227d";
const STRIPS = 15;
/** Punkte je Segelschnitt */
const ACROSS = 10;
const ROWS = STRIPS + 2;
const TRACK = 1500;
const STREAKS = 90;
const AREA = 45;
const WAVES = 32;
/** Wellen laufen in der Ferne aus: dort ist das Netz zu grob */
const FADE = [70, 240];

/** Wasserfläche 1000 m × 1000 m, am Boot alle 0,5 m ein Punkt, außen gröber */
function sea() {
  const g = new THREE.PlaneGeometry(2, 2, 160, 160);
  const a = g.attributes.position as THREE.BufferAttribute;
  const wide = (u: number) => 40 * u + 460 * u ** 5;
  for (let i = 0; i < a.count; i++) a.setXY(i, wide(a.getX(i)), wide(a.getY(i)));
  return g;
}

export class Scene {
  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private camera = new THREE.PerspectiveCamera(42, 1, 0.5, 900);
  private orbit: OrbitControls;
  private world = new THREE.Group();
  private boat = new THREE.Group();
  private rudder = new THREE.Group();
  private boom = new THREE.Mesh();
  private sails: THREE.BufferGeometry[] = [];
  private water: THREE.Mesh<THREE.PlaneGeometry, THREE.ShaderMaterial>;
  /** kx, ky, Amplitude, Phase am Boot */
  private waves = Array.from({ length: WAVES }, () => new THREE.Vector4());
  private track = new THREE.BufferGeometry();
  private trackPoints: number[] = [];
  private streaks: THREE.LineSegments;
  private seeds: Float32Array;
  private lastPos = new THREE.Vector3();
  private lastTime = 0;
  private calm = matchMedia("(prefers-reduced-motion: reduce)").matches;

  constructor(private canvas: HTMLCanvasElement) {
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.scene.background = SKY;
    this.scene.fog = new THREE.Fog(SKY, 90, 420);
    this.scene.add(new THREE.HemisphereLight("#ffffff", "#7fa3b0", 2.4));
    const sun = new THREE.DirectionalLight("#fff6e2", 2.2);
    sun.position.set(30, 60, -25);
    this.scene.add(sun, this.world);
    this.world.rotation.x = Math.PI / 2;

    this.water = new THREE.Mesh(
      sea(),
      new THREE.ShaderMaterial({
        transparent: true,
        side: THREE.DoubleSide,
        uniforms: { origin: { value: new THREE.Vector2() }, waves: { value: this.waves }, water: { value: WATER }, sky: { value: SKY } },
        vertexShader: `varying vec2 p; varying vec3 eye; varying vec2 slope; uniform vec2 origin; uniform vec4 waves[${WAVES}];
          void main() { float eta = 0.0; slope = vec2(0.0);
          for (int i = 0; i < ${WAVES}; i++) { vec4 w = waves[i]; float a = dot(w.xy, position.xy) + w.w;
            eta += w.z * cos(a); slope -= w.z * w.xy * sin(a); }
          float fade = 1.0 - smoothstep(${FADE[0].toFixed(1)}, ${FADE[1].toFixed(1)}, length(position.xy)); slope *= fade;
          p = position.xy + origin; vec4 v = modelViewMatrix * vec4(position.xy, -eta * fade, 1.0);
          eye = v.xyz; gl_Position = projectionMatrix * v; }`,
        // Kartengitter: 10 m fein, 50 m kräftig
        fragmentShader: `varying vec2 p; varying vec3 eye; varying vec2 slope; uniform vec3 water; uniform vec3 sky;
          float grid(float s) { vec2 q = p / s; vec2 d = abs(fract(q - 0.5) - 0.5) / fwidth(q);
            return 1.0 - min(min(d.x, d.y), 1.0); }
          void main() { float far = length(eye); float g = 0.22 * grid(10.0) + 0.4 * grid(50.0);
            vec3 c = mix(water, vec3(0.08, 0.19, 0.29), g * (1.0 - smoothstep(60.0, 260.0, far)));
            // Licht aus fester Richtung macht die Wellenflanken sichtbar
            c *= 1.0 + clamp(1.6 * dot(slope, vec2(0.8, -0.6)), -0.45, 0.35);
            float fog = smoothstep(90.0, 420.0, far);
            gl_FragColor = vec4(mix(c, sky, fog), mix(0.62, 1.0, fog));
            #include <colorspace_fragment>
          }`,
      }),
    );
    this.water.frustumCulled = false;
    this.world.add(this.water, this.boat);

    this.track.setAttribute("position", new THREE.BufferAttribute(new Float32Array(TRACK * 3), 3));
    const trail = new THREE.Line(this.track, new THREE.LineBasicMaterial({ color: "#ffffff" }));
    trail.frustumCulled = false;
    this.world.add(trail);

    this.seeds = Float32Array.from({ length: STREAKS * 3 }, () => Math.random());
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(STREAKS * 6), 3));
    this.streaks = new THREE.LineSegments(
      g,
      new THREE.LineBasicMaterial({ color: WIND, transparent: true, opacity: 0.5 }),
    );
    this.streaks.frustumCulled = false;
    this.world.add(this.streaks);

    this.orbit = new OrbitControls(this.camera, canvas);
    this.orbit.enableDamping = !this.calm;
    this.orbit.minDistance = 12;
    this.orbit.maxDistance = 160;
    this.orbit.enablePan = false;
    this.orbit.target.set(0, 8, 0);
    this.view(200);
    new ResizeObserver(() => this.resize()).observe(canvas.parentElement!);
    this.resize();
  }

  /** Kamera in Himmelsrichtung `from` (Grad) neben das Boot stellen */
  view(from: number) {
    const a = from * DEG;
    const wide = this.canvas.clientWidth > 1.2 * this.canvas.clientHeight;
    const d = wide ? 40 : 50;
    this.camera.position.copy(this.orbit.target).add(new THREE.Vector3(d * Math.cos(a), 0.32 * d, d * Math.sin(a)));
  }

  private resize() {
    const { clientWidth: w, clientHeight: h } = this.canvas.parentElement!;
    if (!w || !h) return;
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
  }

  build(hull: Hull, rig: Float64Array) {
    const [mast, low, top, foot, j, jibLow, jibTop, rudderX] = rig;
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
      return new THREE.Mesh(flat, new THREE.MeshStandardMaterial({ color, roughness: 0.6, side: THREE.DoubleSide }));
    };
    const end = hull.vertices.length / 3;
    this.boat.add(part(0, keelAt, "#f7f9f9"), part(keelAt, rudderAt, "#3c5a70"));
    const blade = part(rudderAt, end, "#c9641b");
    blade.position.x = -rudderX;
    this.rudder.position.x = rudderX;
    this.rudder.add(blade);
    this.boat.add(this.rudder);

    const spar = new THREE.MeshStandardMaterial({ color: "#5b6b76", roughness: 0.4 });
    const pole = (r: number, len: number) => new THREE.Mesh(new THREE.CylinderGeometry(r, r, len, 10), spar);
    const m = pole(0.09, top - 1);
    m.rotation.x = Math.PI / 2;
    m.position.set(mast, 0, -(top + 1) / 2);
    this.boom = pole(0.06, foot);
    this.boom.geometry.rotateZ(Math.PI / 2).translate(-foot / 2, 0, 0);
    this.boom.position.set(mast, 0, -(low - 0.12));
    const stays = new THREE.BufferGeometry().setFromPoints([
      new THREE.Vector3(mast + j, 0, -jibLow),
      new THREE.Vector3(mast, 0, -jibTop),
      new THREE.Vector3(mast, 0, -top),
      new THREE.Vector3(-6, 0, -1.5),
    ]);
    this.boat.add(m, this.boom, new THREE.Line(stays, new THREE.LineBasicMaterial({ color: INK })));

    for (const color of ["#fffdf6", "#fbf3df"]) {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(ROWS * ACROSS * 3), 3));
      const index = [];
      for (let r = 0; r < ROWS - 1; r++)
        for (let c = 0; c < ACROSS - 1; c++) {
          const a = r * ACROSS + c;
          index.push(a, a + 1, a + ACROSS, a + 1, a + ACROSS + 1, a + ACROSS);
        }
      g.setIndex(index);
      this.sails.push(g);
      const mat = new THREE.MeshStandardMaterial({
        color,
        side: THREE.DoubleSide,
        roughness: 0.9,
        transparent: true,
        opacity: 0.93,
      });
      const mesh = new THREE.Mesh(g, mat);
      mesh.frustumCulled = false;
      this.boat.add(mesh);
    }
  }

  /** `sails`: je Streifen Vorliek, Höhe, Sehne, Winkel, Zirkulation; `camber` in Prozent */
  update(s: Float64Array, sails: Float64Array, waves: Float64Array, camber: [number, number], rudder: number, boom: number) {
    const pos = new THREE.Vector3(s[1], s[2], s[3]);
    // Neustart: Spur verwerfen
    if (s[0] < this.lastTime) this.trackPoints = [];
    // Das Boot bleibt in der Mitte, die Welt zieht vorbei: genau genug auch nach Stunden
    this.boat.position.set(0, 0, pos.z);
    this.boat.quaternion.set(s[5], s[6], s[7], s[4]);
    // positiv = dreht nach Steuerbord: Hinterkante nach Steuerbord
    this.rudder.rotation.z = -rudder;
    this.boom.rotation.z = -boom;
    this.water.material.uniforms.origin.value.set(pos.x, pos.y);
    // Phase am Boot in doppelter Genauigkeit, sonst zittern die Wellen fern vom Start
    this.waves.forEach((w, i) => {
      const [kx, ky, a, omega, phase] = waves.subarray(5 * i, 5 * i + 5);
      if (a) w.set(kx, ky, a, (kx * pos.x + ky * pos.y - omega * s[0] + phase) % (2 * Math.PI));
      else w.set(0, 0, 0, 0);
    });
    this.drawTrack(pos);
    sails.length && this.sails.forEach((g, k) => this.drawSail(g, sails.subarray(k * STRIPS * 5), camber[k] / 100));
  }

  /** Wasserhöhe relativ zum Boot, wie im Shader */
  private surface(x: number, y: number) {
    const fade = 1 - THREE.MathUtils.smoothstep(Math.hypot(x, y), FADE[0], FADE[1]);
    if (!fade || !this.waves[0].z) return 0;
    return fade * this.waves.reduce((e, w) => e + w.z * Math.cos(w.x * x + w.y * y + w.w), 0);
  }

  private drawTrack(p: THREE.Vector3) {
    const t = this.trackPoints;
    const n = t.length;
    if (!n || Math.hypot(p.x - t[n - 2], p.y - t[n - 1]) > 0.7) t.push(p.x, p.y);
    if (t.length > 2 * TRACK - 2) t.splice(0, 2);
    const a = this.track.attributes.position as THREE.BufferAttribute;
    const point = (i: number, x: number, y: number) => a.setXYZ(i, x, y, -0.03 - this.surface(x, y));
    for (let i = 0; i < t.length / 2; i++) point(i, t[2 * i] - p.x, t[2 * i + 1] - p.y);
    point(t.length / 2, 0, 0);
    a.needsUpdate = true;
    this.track.setDrawRange(0, t.length / 2 + 1);
  }

  private drawSail(g: THREE.BufferGeometry, v: Float64Array, camber: number) {
    const at = (r: number, k: number) => v[5 * r + k];
    const a = g.attributes.position as THREE.BufferAttribute;
    for (let r = 0; r < ROWS; r++) {
      // Unterliek und Kopf liegen einen halben Streifen außerhalb
      const [i, o] = r === 0 ? [0, 1] : r === ROWS - 1 ? [STRIPS - 1, STRIPS - 2] : [r - 1, r - 1];
      const val = (k: number) => at(i, k) + 0.75 * (at(i, k) - at(o, k));
      const [luff, height, chord, angle] = [val(0), val(1), Math.max(0, val(2)), val(3)];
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

  render(s: Float64Array | undefined, tws: number, twd: number) {
    if (s) {
      this.lastPos.set(s[1], s[2], s[3]);
      this.lastTime = s[0];
      this.drawWind(tws, twd, this.calm ? 0 : s[0], this.lastPos);
    }
    this.orbit.update();
    this.renderer.render(this.scene, this.camera);
  }
}
