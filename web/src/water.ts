/**
 * Wasser: Die Wellen kommen aus der Simulation und tragen das Boot. Kräuselung,
 * Spiegelung und Schaum sind nur Zierde. Die eigenen Wellen des Boots sind gerechnet.
 */
import * as THREE from "three";
import OWN from "./obrigado/own_wave.json";
import { SKY_GLSL } from "./sky";

/** Wasserlinie der Obrigado, m: dafür gilt own_wave.json */
const LWL = 9;
export const N_WAVES = 32;
/** Wellen laufen in der Ferne aus: dort ist das Netz zu grob */
const FADE = [90, 320];
/** Kantenlänge des Schaumfelds, m */
const FIELD = 110;
const FIELD_PX = 1024;
const STAMPS = 900;
/** So lange bleibt Schaum liegen, s */
const FOAM_LIFE = 7;

/** Wasserfläche 6 km × 6 km, am Boot alle 0,45 m ein Punkt, außen gröber */
function grid() {
  const g = new THREE.PlaneGeometry(2, 2, 200, 200).rotateX(-Math.PI / 2);
  const a = g.attributes.position;
  const wide = (u: number) => 45 * u + 455 * u ** 5 + 2500 * u ** 13;
  for (let i = 0; i < a.count; i++) a.setXYZ(i, wide(a.getX(i)), 0, wide(a.getZ(i)));
  return g;
}

/** Kachelbare Kräuselung: Steigungen und Höhe aus zufälligen Sinuswellen */
function ripples(n = 256) {
  const waves = Array.from({ length: 48 }, () => {
    const k = 2 + 22 * Math.random() ** 1.5;
    const a = (Math.random() - 0.5) * 2.6;
    return [Math.round(k * Math.cos(a)), Math.round(k * Math.sin(a)), Math.random() * 6.283, 1 / k];
  });
  const data = new Uint8Array(4 * n * n);
  for (let y = 0; y < n; y++)
    for (let x = 0; x < n; x++) {
      let [dx, dy, h] = [0, 0, 0];
      for (const [kx, ky, p, a] of waves) {
        const f = (6.28318 * (kx * x + ky * y)) / n + p;
        dx -= a * kx * Math.sin(f);
        dy -= a * ky * Math.sin(f);
        h += a * Math.cos(f);
      }
      data.set([128 + 11 * dx, 128 + 11 * dy, 128 + 75 * h, 255].map((v) => Math.min(255, Math.max(0, v))), 4 * (y * n + x));
    }
  const t = new THREE.DataTexture(data, n, n);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.minFilter = THREE.LinearMipmapLinearFilter;
  t.magFilter = THREE.LinearFilter;
  t.generateMipmaps = true;
  t.anisotropy = 4;
  t.needsUpdate = true;
  return t;
}

/** Schaum als mitgeführtes Bild: verblasst, wandert unter dem Boot weg, bekommt Tupfer */
class Foam {
  private targets: THREE.WebGLRenderTarget[];
  private camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  private fade: THREE.ShaderMaterial;
  private fadeScene = new THREE.Scene();
  private stampScene = new THREE.Scene();
  private stamps = new Float32Array(4 * STAMPS);
  private count = 0;
  private geometry = new THREE.BufferGeometry();
  private last = new THREE.Vector2();

  constructor() {
    const make = () =>
      new THREE.WebGLRenderTarget(FIELD_PX, FIELD_PX, { type: THREE.HalfFloatType, depthBuffer: false });
    this.targets = [make(), make()];
    this.fade = new THREE.ShaderMaterial({
      depthTest: false,
      depthWrite: false,
      uniforms: { old: { value: null }, shift: { value: new THREE.Vector2() }, keep: { value: 1 } },
      vertexShader: "varying vec2 v; void main() { v = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }",
      fragmentShader: `varying vec2 v; uniform sampler2D old; uniform vec2 shift; uniform float keep;
        void main() { vec2 q = v + shift; float e = 0.7 / ${FIELD_PX}.0;
          float f = 0.92 * texture2D(old, q).r + 0.02 * (texture2D(old, q + vec2(e, 0)).r + texture2D(old, q - vec2(e, 0)).r
            + texture2D(old, q + vec2(0, e)).r + texture2D(old, q - vec2(0, e)).r);
          vec2 m = min(q, 1.0 - q);
          gl_FragColor = vec4(m.x < 0.0 || m.y < 0.0 ? 0.0 : max(0.0, f * keep - 0.0004), 0.0, 0.0, 1.0); }`,
    });
    const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), this.fade);
    quad.frustumCulled = false;
    this.fadeScene.add(quad);
    this.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(3 * STAMPS), 3));
    this.geometry.setAttribute("stamp", new THREE.BufferAttribute(this.stamps, 4));
    const points = new THREE.Points(
      this.geometry,
      new THREE.ShaderMaterial({
        depthTest: false,
        depthWrite: false,
        transparent: true,
        blending: THREE.CustomBlending,
        blendSrc: THREE.OneFactor,
        blendDst: THREE.OneFactor,
        vertexShader: `attribute vec4 stamp; varying float a; void main() { a = stamp.w;
          gl_Position = vec4(stamp.x * 2.0 / ${FIELD}.0, stamp.y * 2.0 / ${FIELD}.0, 0.0, 1.0);
          gl_PointSize = stamp.z * ${(FIELD_PX / FIELD).toFixed(3)}; }`,
        fragmentShader: `varying float a; void main() { float r = length(gl_PointCoord - 0.5) * 2.0;
          gl_FragColor = vec4(a * smoothstep(1.0, 0.0, r), 0.0, 0.0, 1.0); }`,
      }),
    );
    points.frustumCulled = false;
    this.stampScene.add(points);
  }

  /** Tupfer relativ zum Boot (Nord, Ost), Durchmesser m, Stärke */
  add(x: number, z: number, size: number, amount: number) {
    if (this.count < STAMPS) this.stamps.set([x, z, size, amount], 4 * this.count++);
  }

  step(renderer: THREE.WebGLRenderer, x: number, z: number, dt: number) {
    const [a, b] = this.targets;
    const { old, shift, keep } = this.fade.uniforms;
    old.value = a.texture;
    shift.value.set((x - this.last.x) / FIELD, (z - this.last.y) / FIELD);
    this.last.set(x, z);
    keep.value = dt < 0 ? 0 : Math.exp(-dt / FOAM_LIFE);
    this.geometry.setDrawRange(0, this.count);
    this.geometry.attributes.stamp.needsUpdate = true;
    this.count = 0;
    renderer.setRenderTarget(b);
    renderer.autoClear = false;
    renderer.render(this.fadeScene, this.camera);
    renderer.render(this.stampScene, this.camera);
    renderer.autoClear = true;
    renderer.setRenderTarget(null);
    this.targets = [b, a];
    return b.texture;
  }
}

/**
 * Eigene Wellen des Boots in Fahrt, gerechnet für den Rumpf der Obrigado (tools/own_wave.py). Am Ruder rechnet die
 * Physik mit derselben Höhe. Andere Boote: im Maßstab der Wasserlinie bei gleicher Froude-Zahl
 */
class OwnWave {
  private data = new Uint16Array(OWN.x[2] * OWN.y[2]);
  readonly texture = new THREE.DataTexture(this.data, OWN.y[2], OWN.x[2], THREE.RedFormat, THREE.HalfFloatType);
  private shown = [0, 0];

  constructor() {
    this.texture.minFilter = this.texture.magFilter = THREE.LinearFilter;
    this.texture.needsUpdate = true;
  }

  /** Dazwischen linear, unter der ersten Fahrt gegen null, über den letzten Werten konstant. Krängung in Grad */
  set(froude: number, heel: number) {
    if (Math.abs(froude - this.shown[0]) < 0.002 && Math.abs(heel - this.shown[1]) < 0.3) return;
    this.shown = [froude, heel];
    const v = Math.min(froude, OWN.froude.at(-1)!);
    const i = Math.max(0, OWN.froude.findIndex((f) => v <= f));
    const from = i ? OWN.froude[i - 1] : 0;
    const t = (v - from) / (OWN.froude[i] - from);
    const k = Math.min(OWN.heel.length - 1, Math.max(1, OWN.heel.filter((h) => h < heel).length)) - 1;
    const u = Math.min(1, (heel - OWN.heel[k]) / (OWN.heel[k + 1] - OWN.heel[k]));
    const parts = [[k, 1 - u], [k + 1, u]].flatMap(([h, a]) => [
      { cm: OWN.cm[h][i], share: a * t },
      ...(i ? [{ cm: OWN.cm[h][i - 1], share: a * (1 - t) }] : []),
    ]);
    for (let n = 0; n < this.data.length; n++) {
      let z = 0;
      for (const p of parts) z += p.share * p.cm[n];
      this.data[n] = THREE.DataUtils.toHalfFloat(z / 100);
    }
    this.texture.needsUpdate = true;
  }
}

export class Water {
  readonly mesh: THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial>;
  readonly foam = new Foam();
  private own = new OwnWave();
  /** kx, ky, Amplitude, Phase am Boot */
  private waves = Array.from({ length: N_WAVES }, () => new THREE.Vector4());
  private u: Record<string, THREE.IUniform>;

  constructor() {
    this.u = {
      waves: { value: this.waves },
      origin: { value: new THREE.Vector2() },
      ripple: { value: ripples() },
      foam: { value: null },
      time: { value: 0 },
      wind: { value: new THREE.Vector2(0, 1) },
      gust: { value: 0 },
      crest: { value: 0 },
      boat: { value: new THREE.Vector4(1, 0, 1, 0) },
      own: { value: this.own.texture },
      plain: { value: 0 },
    };
    this.mesh = new THREE.Mesh(
      grid(),
      new THREE.ShaderMaterial({
        transparent: true,
        side: THREE.DoubleSide,
        uniforms: this.u,
        vertexShader: /* glsl */ `
          uniform vec4 waves[${N_WAVES}]; uniform vec2 origin; uniform vec4 boat; uniform sampler2D own; uniform float plain;
          varying vec2 p; varying vec3 at; varying vec2 slope; varying float height;
          // Wellensystem des Boots: boat = Bugrichtung, Maßstab, Seite in Lee (0 = aus)
          float ship(vec2 q) {
            vec2 b = vec2(dot(q, boat.xy), boat.w * dot(q, vec2(-boat.y, boat.x))) / boat.z;
            vec2 g = (b - vec2(${OWN.x[0]}.0, ${OWN.y[0]}.0)) / vec2(${OWN.x[1]}, ${OWN.y[1]});
            vec2 n = vec2(${OWN.x[2]}.0, ${OWN.y[2]}.0);
            if (min(g.x, g.y) < 0.0 || g.x > n.x - 1.0 || g.y > n.y - 1.0) return 0.0;
            float edge = smoothstep(0.0, 20.0, g.x) * smoothstep(0.0, 4.0, n.x - 1.0 - g.x) * smoothstep(0.0, 8.0, min(g.y, n.y - 1.0 - g.y));
            return boat.z * edge * texture2D(own, (g.yx + 0.5) / n.yx).r;
          }
          void main() {
            vec2 q = position.xz; float eta = 0.0; slope = vec2(0.0);
            for (int i = 0; i < ${N_WAVES}; i++) { vec4 w = waves[i]; float a = dot(w.xy, q) + w.w;
              eta += w.z * cos(a); slope -= w.z * w.xy * sin(a); }
            float fade = 1.0 - smoothstep(${FADE[0]}.0, ${FADE[1]}.0, length(q));
            eta *= fade; slope *= fade; height = eta;
            if (boat.w != 0.0 && dot(q, q) < 4900.0) {
              float s = ship(q); eta += s;
              slope += vec2(ship(q + vec2(0.3, 0.0)) - s, ship(q + vec2(0.0, 0.3)) - s) / 0.3;
            }
            p = q + origin; at = vec3(q.x, eta, q.y);
            gl_Position = projectionMatrix * viewMatrix * vec4(at, 1.0);
          }`,
        fragmentShader: /* glsl */ `
          uniform sampler2D ripple; uniform sampler2D foam; uniform float time; uniform vec2 wind; uniform float gust;
          uniform float crest; uniform float plain;
          varying vec2 p; varying vec3 at; varying vec2 slope; varying float height;
          ${SKY_GLSL}
          float lines(float s) { vec2 q = p / s; vec2 d = abs(fract(q - 0.5) - 0.5) / fwidth(q); return 1.0 - min(min(d.x, d.y), 1.0); }
          void main() {
            vec3 view = cameraPosition - at; float far = length(view); view /= far;
            // Kräuselung in Windrichtung, drei Maßstäbe
            vec2 e = vec2(dot(p, wind), dot(p, vec2(-wind.y, wind.x)));
            vec3 a = texture2D(ripple, e / 3.1 - vec2(time * 0.17, 0.0)).xyz - 0.5;
            vec3 b = texture2D(ripple, e.yx / 9.7 + vec2(0.3, -time * 0.10)).xyz - 0.5;
            vec3 c = texture2D(ripple, (e + 0.35 * e.yx) / 31.0 - vec2(time * 0.055, time * 0.02)).xyz - 0.5;
            vec2 r = (a.xy * 0.45 + vec2(b.y, b.x) * 0.55 + c.xy * 0.5) * (0.10 + 0.55 * gust);
            vec2 s = slope + mat2(wind.x, wind.y, -wind.y, wind.x) * r;
            vec3 n = normalize(vec3(-s.x, 1.0, -s.y));
            if (dot(view, vec3(0.0, 1.0, 0.0)) < 0.0 && !gl_FrontFacing) n = -n;
            float facing = max(dot(n, view), 0.02);
            float fresnel = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
            fresnel = min(fresnel, 0.75);
            vec3 mirror = reflect(-view, n); mirror.y = abs(mirror.y) + 0.02;
            vec3 sheen = sky(normalize(mirror));
            // Licht, das durch Wellenkämme scheint
            float through = pow(max(dot(view, -normalize(vec3(SUN.x, 0.0, SUN.z))), 0.0), 2.0);
            float lift = clamp(0.5 + height / (crest + 0.35), 0.0, 1.3);
            vec3 deep = mix(vec3(0.006, 0.060, 0.095), vec3(0.015, 0.155, 0.175), lift);
            deep += vec3(0.02, 0.20, 0.17) * through * lift * smoothstep(0.02, 0.4, length(slope));
            deep *= 0.75 + 0.5 * max(dot(n, SUN), 0.0);
            vec3 color = mix(deep, sheen, fresnel);
            float glint = pow(max(dot(normalize(mirror), SUN), 0.0), 420.0);
            color += vec3(1.0, 0.86, 0.66) * 5.0 * glint;
            // Schaum: Kielwasser und Gischt aus dem Schaumfeld, dazu Schaumkronen
            vec2 q = at.xz / ${FIELD}.0 + 0.5; float laid = 0.0;
            if (min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)) > 0.0) laid = texture2D(foam, q).r;
            float cells = 0.5 + 0.9 * (texture2D(ripple, p / 2.3).z - 0.5) + 0.8 * (texture2D(ripple, p.yx / 0.83 + 0.4).z - 0.5);
            float patchy = smoothstep(0.45, 0.8, noise(p / 5.0 + time * 0.05));
            float cap = crest > 0.05 ? smoothstep(0.62, 1.15, height / crest) * patchy * smoothstep(0.35, 0.9, gust) : 0.0;
            float f = clamp(laid + 0.9 * cap, 0.0, 1.25);
            float white = smoothstep(0.92 - f, 1.25 - 0.8 * f, cells) * smoothstep(0.02, 0.2, f);
            white = max(white, 0.45 * smoothstep(0.08, 0.9, f));
            vec3 froth = vec3(0.80, 0.88, 0.92) * (0.62 + 0.5 * max(dot(n, SUN), 0.0));
            color = mix(color, froth, white * 0.94);
            float alpha = mix(0.90, 1.0, max(max(fresnel, white), smoothstep(15.0, 60.0, far)));
            if (plain > 0.5) {
              float g = 0.22 * lines(10.0) + 0.4 * lines(50.0);
              color = mix(vec3(0.34, 0.58, 0.67) * (1.0 + clamp(1.6 * dot(slope, vec2(0.8, -0.6)), -0.45, 0.35)),
                vec3(0.01, 0.03, 0.07), g * (1.0 - smoothstep(60.0, 260.0, far)));
              alpha = 0.6;
            }
            float haze = 1.0 - exp(-pow(far / 1500.0, 1.5));
            color = mix(color, clearSky(vec3(-view.x, 0.0, -view.z)), haze);
            gl_FragColor = vec4(color, max(alpha, haze));
            #include <tonemapping_fragment>
            #include <colorspace_fragment>
          }`,
      }),
    );
    this.mesh.frustumCulled = false;
  }

  /** Zustand der Simulation. Phase am Boot in doppelter Genauigkeit, sonst zittern die Wellen fern vom Start */
  update(waves: Float64Array, x: number, y: number, time: number, tws: number, windTo: number) {
    let energy = 0;
    this.waves.forEach((w, i) => {
      const [kx, ky, a, omega, phase] = waves.subarray(5 * i, 5 * i + 5);
      if (a) w.set(kx, ky, a, (kx * x + ky * y - omega * time + phase) % (2 * Math.PI));
      else w.set(0, 0, 0, 0);
      energy += (a || 0) ** 2 / 2;
    });
    this.u.origin.value.set(x, y);
    this.u.time.value = time % 10000;
    this.u.wind.value.set(Math.cos(windTo), Math.sin(windTo));
    this.u.gust.value = Math.min(1, tws / 11);
    // typische Kammhöhe: signifikante Höhe / 2
    this.u.crest.value = 2 * Math.sqrt(energy);
  }

  /** Höhe über Ruhewasser relativ zum Boot (Nord, Ost), ohne Zierwellen */
  height(x: number, z: number) {
    if (!this.waves[0].z) return 0;
    const fade = 1 - THREE.MathUtils.smoothstep(Math.hypot(x, z), FADE[0], FADE[1]);
    let e = 0;
    for (const w of this.waves) e += w.z * Math.cos(w.x * x + w.y * z + w.w);
    return fade * e;
  }

  get top() {
    return this.waves.reduce((s, w) => s + w.z, 0);
  }

  draw(renderer: THREE.WebGLRenderer, x: number, y: number, dt: number, heading: number, speed: number, lwl: number, heel: number) {
    this.u.boat.value.set(Math.cos(heading), Math.sin(heading), lwl / LWL, heel < 0 ? -1 : 1);
    this.own.set(Math.max(speed, 0) / Math.sqrt(9.81 * lwl), Math.abs(heel));
    this.u.foam.value = this.foam.step(renderer, x, y, dt);
  }

  set plain(on: boolean) {
    this.u.plain.value = on ? 1 : 0;
  }
}
