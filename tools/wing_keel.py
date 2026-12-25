#!/usr/bin/env python3
"""Wie viel tiefer wirkt ein Kiel mit Flügeln? Kleinster induzierter Widerstand der
T-förmigen Wirbelspur in der Trefftz-Ebene (Munk: Abwind auf jedem Stück
proportional zum Anteil seiner Normalen in Kraftrichtung), gespiegelt am Rumpf.

Ausgabe: k = effektive / geometrische Spannweite. Das ist die Obergrenze bei
optimaler Lastverteilung ohne Reibung, Anstellung und Ablösung der Flügel.
"""
import math
import sys

import numpy as np


def factor(w: float, n: int = 160) -> float:
    """w = halbe Flügelspannweite / Kielspannweite"""

    def segments(a, b, m):
        # Kosinusteilung: dicht an den Enden
        s = 0.5 * (1 - np.cos(np.linspace(0, math.pi, m + 1)))
        p = np.array(a) + np.outer(s, np.array(b) - np.array(a))
        return list(zip(p[:-1], p[1:]))

    seg = segments((0, -1), (0, 1), n)
    if w > 0:
        m = max(16, int(n * w))
        for z in (-1, 1):
            seg += segments((-w, z), (0, z), m) + segments((0, z), (w, z), m)
    a = np.array([s[0] for s in seg])
    b = np.array([s[1] for s in seg])
    mid, d = 0.5 * (a + b), b - a
    length = np.hypot(d[:, 0], d[:, 1])
    normal = np.stack([d[:, 1], -d[:, 0]], 1) / length[:, None]

    def wash(p):
        # Geschwindigkeit in den Mitten durch freie Wirbel der Stärke 1 in p
        r = mid[:, None, :] - p[None, :, :]
        q = (r**2).sum(2)
        u = np.stack([-r[..., 1], r[..., 0]], 2) / (2 * math.pi * q[..., None])
        return (u * normal[:, None, :]).sum(2)

    m = wash(a) - wash(b)
    gamma = np.linalg.solve(m, normal[:, 0])
    # Kraft² / Widerstand; für die ebene Spur ist das ∝ Spannweite²
    return float((gamma * length * normal[:, 0]).sum())


def main():
    flat = factor(0)
    assert abs(abs(flat) / math.pi - 1) < 0.01, flat  # ebene Spur: elliptisch, exakt π
    for w in [float(x) for x in sys.argv[1:]] or [0.0, 0.2, 0.3, 0.4, 0.5, 0.6]:
        print(f"halbe Flügelspannweite {w:.2f} der Kieltiefe: k = {math.sqrt(factor(w) / flat):.3f}")


if __name__ == "__main__":
    main()
