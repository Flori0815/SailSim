#!/usr/bin/env python3
"""Rechnet 2D-Polaren mit XFOIL (offline) und schreibt foils/*.csv.

    apt-get install xfoil
    python tools/make_polars.py

Umschlag bei 5 % Sehne erzwungen: die Referenz rechnet Anhänge voll turbulent.

Das Debian/Ubuntu-Paket ist mit Gleitkomma-Fallen übersetzt und bricht bei
harmlosen Zwischenwerten ab. Eine kleine Vorlade-Bibliothek schaltet sie aus.
"""
import math
import os
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOILS = ["0010", "0020"]
REYNOLDS = [2.5e5, 5e5, 1e6, 2e6, 4e6, 8e6]
# Segel: Wölbungslinie der vierstelligen NACA-Reihe, größte Tiefe bei 40 %
# (Setzung, übliche Lage), dazu die Dickenverteilung 00xx mit 5 %. Ein echtes
# Segel ist eine Haut, aber mit 3 % konvergiert XFOIL kaum über den Startpunkt hinaus.
CAMBERS = [0.04, 0.08, 0.12, 0.16]
SAIL_REYNOLDS = [5e5, 1e6, 2e6, 4e6, 8e6]
DRAFT_AT, THICKNESS = 0.4, 0.05
STEP, LAST = 0.5, 20.0


def sail_contour(m, n=100):
    """Kontur von der Hinterkante oben über die Nase nach unten (NACA Rep. 460)."""
    p, t = DRAFT_AT, THICKNESS
    up, low = [], []
    for i in range(n + 1):
        x = 0.5 * (1 - math.cos(math.pi * i / n))
        # letzter Beiwert -0,1036 statt -0,1015: geschlossene Hinterkante
        yt = 5 * t * (0.2969 * x**0.5 - 0.1260 * x - 0.3516 * x**2 + 0.2843 * x**3 - 0.1036 * x**4)
        k = m / p**2 if x < p else m / (1 - p) ** 2
        yc = k * (2 * p * x - x * x) + (0 if x < p else k * (1 - 2 * p))
        th = math.atan(2 * k * (p - x))
        up.append((x - yt * math.sin(th), yc + yt * math.cos(th)))
        low.append((x + yt * math.sin(th), yc - yt * math.cos(th)))
    return up[::-1] + low[1:]


def xfoil(load, re, start, end, step, shim, points=None):
    """Eine Alpha-Reihe; Punkte (alpha, cl, cd, cm) in Rechenreihenfolge."""
    with tempfile.TemporaryDirectory() as d:
        if points:
            (Path(d) / "s.dat").write_text("SEGEL\n" + "\n".join(f"{x:.6f} {y:.6f}" for x, y in points) + "\n")
        cmd = (f"PLOP\nG F\n\n{load}\nOPER\nVISC {re:.0f}\nVPAR\nXTR 0.05 0.05\n\n"
               f"ITER 200\nPACC\np.txt\n\nASEQ {start} {end} {step}\nPACC\n\nQUIT\n")
        # Hinter dem Auftriebsmaximum kann XFOIL in NaN endlos laufen (NACA 0010).
        # Bis dahin geschriebene Punkte sind gültig; dahinter übernimmt Viterna.
        try:
            subprocess.run(["xfoil"], input=cmd, text=True, cwd=d, timeout=8,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           env={**os.environ, "LD_PRELOAD": shim})
        except subprocess.TimeoutExpired:
            pass
        rows = [line.split() for line in (Path(d) / "p.txt").read_text().splitlines()[12:]]
    return [tuple(float(r[k]) for k in (0, 1, 2, 4)) for r in rows if len(r) == 9 and "NaN" not in r]


def until_jump(rows):
    """Gültiger Anfang: hinter einer Lücke über 1° oder einem Sprung im Auftrieb
    liegt eine falsche Lösung (z. B. cl 1,83 -> 1,01 in 0,5°)."""
    for i in range(len(rows) - 1):
        if abs(rows[i + 1][0] - rows[i][0]) > 1.0 or abs(rows[i + 1][1] - rows[i][1]) > 0.15:
            return rows[: i + 1]
    return rows


def polar(job, shim):
    """Punkte (alpha, cl, cd, cm) ab 0°. Profil: NACA-Ziffern oder Segelwölbung."""
    foil, re = job
    if isinstance(foil, str):
        return foil, re, xfoil(f"NACA {foil}", re, 0, LAST, STEP, shim)
    # Aus der Mitte beginnen, nahe 0° konvergiert ein gewölbtes Profil schlecht.
    # Nach oben zählt die Variante, die am weitesten kommt.
    pts = sail_contour(foil)
    down = until_jump(xfoil("LOAD s.dat", re, 6, 0, -STEP, shim, pts))
    ups = [until_jump(xfoil(load, re, 6, LAST, step, shim, pts))
           for load, step in [("LOAD s.dat", STEP), ("LOAD s.dat", STEP / 2),
                              ("LOAD s.dat\nPPAR\nN 200\n\n", STEP)]]
    up = max(ups, key=lambda r: r[-1][0] if r else 0)
    rows = {r[0]: r for r in up + down if r[0] % STEP == 0}
    return foil, re, [rows[a] for a in sorted(rows)]


def main():
    jobs = [(f, r) for f in FOILS for r in REYNOLDS] + [(m, r) for m in CAMBERS for r in SAIL_REYNOLDS]
    with tempfile.TemporaryDirectory() as d, ThreadPoolExecutor(4) as pool:
        shim = f"{d}/nofpe.so"
        subprocess.run(["cc", "-shared", "-fPIC", "-x", "c", "-", "-o", shim], check=True, text=True,
                       input="void _gfortran_set_fpe(int x) { (void)x; }")
        res = list(pool.map(lambda j: polar(j, shim), jobs))
    head = "# XFOIL 6.99, {}, Ncrit 9, Umschlag bei 5 % erzwungen; tools/make_polars.py"
    sail = [head.format("Segelprofil: NACA-Wölbung bei 40 %, Dicke 5 %"), "camber,re,alpha_deg,cl,cd,cm"]
    out = {f: [head.format("NACA " + f), "re,alpha_deg,cl,cd"] for f in FOILS}
    for foil, re, rows in res:
        missing = int(LAST / STEP) + 1 - len(rows)
        top = max(rows, key=lambda r: r[1])
        print(f"{foil} Re {re:.1e}: {rows[0][0]}..{rows[-1][0]}°, {missing} nicht konvergiert, "
              f"clmax {top[1]:.2f} bei {top[0]}°, cd min {min(r[2] for r in rows):.5f}")
        if foil in out:
            out[foil] += [f"{re:.0f},{a:g},{cl:g},{cd:g}" for a, cl, cd, _ in rows]
        else:
            sail += [f"{foil},{re:.0f},{a:g},{cl:g},{cd:g},{cm:g}" for a, cl, cd, cm in rows]
    for f in FOILS:
        (ROOT / "foils" / f"naca{f}.csv").write_text("\n".join(out[f]) + "\n")
    (ROOT / "foils" / "sail.csv").write_text("\n".join(sail) + "\n")


if __name__ == "__main__":
    main()
