/** Himmel als Formel: dieselbe Funktion malt die Kuppel und spiegelt sich im Wasser. */
import * as THREE from "three";

/** Richtung zur Sonne (x Nord, y oben, z Ost) */
export const SUN = new THREE.Vector3(-0.55, 0.42, -0.62).normalize();

export const SKY_GLSL = /* glsl */ `
  const vec3 SUN = vec3(${SUN.toArray().map((x) => x.toFixed(5)).join(", ")});
  float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
  float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
  vec3 clearSky(vec3 d) {
    float up = max(d.y, 0.0), s = max(dot(d, SUN), 0.0);
    vec3 c = mix(vec3(0.62, 0.76, 0.86), vec3(0.10, 0.29, 0.60), 1.0 - exp(-3.2 * up));
    return c + vec3(1.0, 0.72, 0.42) * (0.20 * pow(s, 8.0) + 0.35 * pow(s, 90.0));
  }
  vec3 sky(vec3 d) {
    vec3 c = clearSky(d);
    if (d.y < 0.015) return c;
    vec2 q = d.xz / (d.y + 0.12) * 1.3;
    float n = 0.0, a = 0.55;
    for (int i = 0; i < 5; i++) { n += a * noise(q); q = q * 2.07 + 3.1; a *= 0.5; }
    float cloud = smoothstep(0.52, 0.86, n) * smoothstep(0.015, 0.22, d.y);
    vec3 lit = mix(vec3(0.62, 0.69, 0.78), vec3(1.25, 1.2, 1.12), smoothstep(0.95, 0.55, n));
    return mix(c, lit, 0.85 * cloud);
  }`;

export function skyDome() {
  const mesh = new THREE.Mesh(
    new THREE.SphereGeometry(4000, 48, 24),
    new THREE.ShaderMaterial({
      side: THREE.BackSide,
      depthWrite: false,
      vertexShader: `varying vec3 dir; void main() { dir = position;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`,
      fragmentShader: `varying vec3 dir; ${SKY_GLSL}
        void main() { vec3 d = normalize(dir); vec3 c = sky(d);
          c += vec3(9.0, 7.6, 5.6) * smoothstep(0.99985, 0.99995, dot(d, SUN));
          gl_FragColor = vec4(c, 1.0);
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    }),
  );
  mesh.renderOrder = -10;
  mesh.frustumCulled = false;
  return mesh;
}
