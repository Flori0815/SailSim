/**
 * Gischt, reine Zierde. Auslöser ist die Simulation: Wo der Vorsteven schnell eintaucht,
 * spritzt es, umso mehr, je schneller das Wasser am Rumpf steigt.
 */
import * as THREE from "three";
import type { Water } from "./water";

const MAX = 7000;
const GRAVITY = 9.81;

export interface Probe {
  /** Punkt am Rumpf im Körpersystem (x vorn, y Steuerbord, z unten) */
  at: THREE.Vector3;
  side: number;
  wet?: number;
}

export class Spray {
  readonly points: THREE.Points;
  private pos = new Float32Array(3 * MAX);
  /** Größe m, Deckkraft */
  private look = new Float32Array(2 * MAX);
  private vel = new Float32Array(3 * MAX);
  /** Restzeit, Anfangszeit, Anfangsgröße, Dunst 0..1 */
  private data = new Float32Array(4 * MAX);
  private next = 0;
  private alive = 0;

  constructor() {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(this.pos, 3));
    g.setAttribute("look", new THREE.BufferAttribute(this.look, 2));
    this.points = new THREE.Points(
      g,
      new THREE.ShaderMaterial({
        transparent: true,
        depthWrite: false,
        uniforms: { scale: { value: 500 } },
        vertexShader: `attribute vec2 look; uniform float scale; varying float a; varying float soft;
          void main() { vec4 v = viewMatrix * vec4(position, 1.0); gl_Position = projectionMatrix * v;
          float px = look.x * scale / max(-v.z, 0.3); gl_PointSize = clamp(px, 1.5, 160.0); soft = look.x;
          a = look.y * min(1.0, px / 1.5) * smoothstep(0.3, 1.2, -v.z); if (a <= 0.0) gl_Position = vec4(2.0, 2.0, 2.0, 1.0); }`,
        fragmentShader: `varying float a; varying float soft;
          void main() { float r = length(gl_PointCoord - 0.5) * 2.0;
          float d = soft > 0.3 ? exp(-4.0 * r * r) - 0.018 : smoothstep(1.0, 0.45, r);
          if (d <= 0.0) discard; gl_FragColor = vec4(vec3(0.86, 0.92, 0.95), a * d);
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
          }`,
      }),
    );
    this.points.frustumCulled = false;
    this.points.renderOrder = 5;
  }

  private emit(p: THREE.Vector3, vx: number, vy: number, vz: number, size: number, life: number, mist: number) {
    const i = this.next;
    this.next = (i + 1) % MAX;
    this.pos.set([p.x, p.y, p.z], 3 * i);
    this.vel.set([vx, vy, vz], 3 * i);
    this.data.set([life, life, size, mist], 4 * i);
  }

  clear() {
    this.data.fill(0);
    this.look.fill(0);
  }

  /** `boat`: Lage im Bild; `move`: Fahrt über Grund m/s; `wind` m/s, beides (Nord, 0, Ost) */
  step(dt: number, probes: Probe[], boat: THREE.Object3D, move: THREE.Vector3, wind: THREE.Vector3, water: Water) {
    const p = new THREE.Vector3();
    const out = new THREE.Vector3();
    const speed = move.length();
    for (const probe of probes) {
      p.copy(probe.at);
      boat.localToWorld(p);
      const level = water.height(p.x, p.z);
      const wet = level - p.y;
      const rate = probe.wet === undefined || dt <= 0 ? 0 : (wet - probe.wet) / dt;
      probe.wet = wet;
      if (dt <= 0 || dt > 0.3 || wet < -0.45 || wet > 1.1) continue;
      // Am Vorsteven steigt das Wasser relativ zum Rumpf mit 0,3 bis 1 m/s. Für das Bild kräftig überhöht
      const slam = 2.4 * Math.max(0, rate - 0.15) * Math.min(1, 0.3 + speed / 4);
      const steady = Math.max(0, speed - 2.4) * 0.16 * (wet > -0.35 ? 1 : 0);
      const want = (620 * slam ** 1.4 + 160 * steady) * dt;
      const n = Math.min(220, Math.floor(want + Math.random()));
      out.set(0, probe.side, 0).transformDirection(boat.matrixWorld).setY(0).normalize();
      const energy = Math.min(slam, 3.2) + steady;
      for (let k = 0; k < n; k++) {
        const burst = (0.35 + 0.9 * Math.random()) * (1 + 1.15 * energy);
        const mist = Math.random() < 0.10 && slam > 0.2 ? 1 : 0;
        const along = 0.35 + 0.5 * Math.random();
        const j = () => (Math.random() - 0.5) * (0.5 + 0.7 * energy);
        const start = p.clone().addScaledVector(out, 0.12 + 0.2 * Math.random()).addScaledVector(move, -Math.random() * dt);
        start.y = level + 0.05;
        this.emit(
          start,
          move.x * along + out.x * burst * 1.15 + j(),
          burst * (1.35 + 0.55 * Math.random()) * (mist ? 0.8 : 1),
          move.z * along + out.z * burst * 1.15 + j(),
          mist ? 0.5 + 0.9 * Math.random() : 0.03 + 0.09 * Math.random() ** 2,
          mist ? 0.8 + Math.random() : 1.1 + 1.3 * Math.random(),
          mist,
        );
      }
      // Schaum dort, wo der Rumpf das Wasser schneidet: nach Lee weiter außen
      const off = 0.12 + 0.5 * Math.max(0, wet);
      const steps = Math.min(8, Math.ceil((speed * dt) / 0.25));
      for (let k = 0; k < steps; k++) {
        const back = ((k + Math.random()) / steps) * dt;
        const o = off + 0.35 * Math.random();
        const amount = ((0.9 * Math.min(1.2, speed / 3.2) ** 2 + 1.6 * slam) * speed * dt) / steps;
        water.foam.add(p.x + out.x * o - move.x * back, p.z + out.z * o - move.z * back, 0.6 + 0.6 * Math.random() + 0.5 * slam, amount);
      }
    }

    const top = water.top;
    this.alive = 0;
    // Das Boot bleibt in der Bildmitte: alles andere zieht mit der Fahrt nach achtern
    for (let i = 0; i < MAX; i++) {
      const d = 4 * i;
      if (this.data[d] <= 0) continue;
      this.data[d] -= dt;
      const [life, full, size, mist] = this.data.subarray(d, d + 4);
      const [x, y, z] = [3 * i, 3 * i + 1, 3 * i + 2];
      const drag = Math.min(1, dt * (mist ? 2.6 : 0.55));
      this.vel[x] += (wind.x * 0.6 - this.vel[x]) * drag;
      this.vel[z] += (wind.z * 0.6 - this.vel[z]) * drag;
      this.vel[y] += -this.vel[y] * drag * 0.6 - GRAVITY * (mist ? 0.32 : 1) * dt;
      this.pos[x] += (this.vel[x] - move.x) * dt;
      this.pos[y] += this.vel[y] * dt;
      this.pos[z] += (this.vel[z] - move.z) * dt;
      const low = this.vel[y] < 0 && this.pos[y] < top && this.pos[y] < water.height(this.pos[x], this.pos[z]);
      if (low || life <= 0) {
        if (low && !mist && Math.random() < 0.3) water.foam.add(this.pos[x], this.pos[z], 0.5, 0.1);
        this.data[d] = 0;
        this.look[2 * i + 1] = 0;
        continue;
      }
      this.alive++;
      const age = 1 - life / full;
      this.look[2 * i] = mist ? size * (1 + 1.8 * age) : size;
      this.look[2 * i + 1] = mist ? 0.10 * (1 - age) * Math.min(1, age * 8) : 0.85 * Math.min(1, 3 * (1 - age));
    }
    this.points.geometry.attributes.position.needsUpdate = true;
    this.points.geometry.attributes.look.needsUpdate = true;
  }

  get count() {
    return this.alive;
  }
  set scale(px: number) {
    (this.points.material as THREE.ShaderMaterial).uniforms.scale.value = px;
  }
}
