/** Die Obrigado als Anzeige: dreht Baum, Ruder und Rad, setzt Segel an Mast und Vorstag. */
import * as THREE from "three";
import type { Look } from "../scene";
import { mastX, rumpfY } from "./form.js";
import { baueObrigado } from "./modell.js";

/** Bezugspunkt der Physik, m ab Heck: Mitte der Wasserlinie im Riss. Mast und Ruder passen damit auf 8 cm zum Rechenmodell */
const ORIGIN = 5.9;
/** Tiefgang des Rumpfs: gerechnet 53,7 cm, gezeichnet 52 cm */
const DEEPER = 0.017;
/** Umdrehungen des Rads je Umdrehung des Ruders, angenommen */
const WHEEL = 6;

export function obrigado(): Look {
  const { wurzel, gruppen } = baueObrigado();
  const body = new THREE.Group();
  body.rotation.x = -Math.PI / 2;
  body.position.set(-ORIGIN, 0, DEEPER);
  body.add(wurzel);
  const pivot = (g: THREE.Group, x: number, y: number) => {
    g.position.set(x, y, 0);
    for (const c of g.children) c.position.set(-x, -y, 0);
  };
  const goose = mastX(2.5) - 0.06;
  pivot(gruppen.ruder, 0.78, 0);
  pivot(gruppen.rad, 1.27, 1.11);
  pivot(gruppen.baum, goose, 2.5);

  // Laufende Leinen: Großschot, Dirk, Fockschot nach Lee
  const ropes = new THREE.BufferGeometry();
  const points = ropes.setAttribute("position", new THREE.BufferAttribute(new Float32Array(30), 3)).attributes.position;
  const lines = new THREE.LineSegments(ropes, new THREE.LineBasicMaterial({ color: "#d9dde0" }));
  lines.frustumCulled = false;
  body.add(lines);
  const stay = (z: number) => 11.02 + ((mastX(14.3) + 0.1 - 11.02) * (z - 1.42)) / 12.88;

  return {
    body,
    probes: [4.0, 3.5, 2.9, 2.2, 1.4].flatMap((x) =>
      [-1, 1].map((side) => ({ at: new THREE.Vector3(x, side * (rumpfY(x + ORIGIN, 0.2) + 0.03), -0.2 + DEEPER), side })),
    ),
    bow: 4.1,
    stern: -4.7,
    lwl: 9,
    beam: 1.0,
    eye: new THREE.Vector3(-5.3, 0.95, -2.75),
    luff: [(z) => mastX(z) - 0.11 - ORIGIN, (z) => stay(z) - 0.03 - ORIGIN, (z) => 11.95 + ((mastX(16.2) + 0.2 - 11.95) * (z - 1.75)) / 14.45 - ORIGIN],
    move(rudder, boom, clews) {
      gruppen.ruder.rotation.y = rudder;
      gruppen.rad.rotation.x = WHEEL * rudder;
      gruppen.baum.rotation.y = boom;
      const end = (r: number, z: number) => [goose - r * Math.cos(boom), z, r * Math.sin(boom)] as const;
      // Weggenommene Segel: Leine auf einen Punkt zusammengezogen
      const sheet = (clew: THREE.Vector3 | undefined, x: number, y: number, z: number) => {
        const lead = [x, y, clew ? z * (Math.sign(clew.y) || 1) : 0] as const;
        return [clew ? ([clew.x + ORIGIN, DEEPER - clew.z, clew.y] as const) : lead, lead];
      };
      [[1.71, 1.05, 0], end(4.65, 2.42), [1.71, 1.05, 0], end(4.35, 2.42), [mastX(16.5) - 0.15, 16.57, 0], end(5.1, 2.63), ...sheet(clews[0], 6.62, 1.65, 0.66), ...sheet(clews[1], 1.3, 1.1, 1.38)]
        .forEach((p, i) => points.setXYZ(i, p[0], p[1], p[2]));
      points.needsUpdate = true;
    },
  };
}
