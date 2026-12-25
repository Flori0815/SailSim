#!/usr/bin/env python3
"""Rechnet 2D-Polaren mit XFOIL (offline) und schreibt foils/nacaXXXX.csv.

    apt-get install xfoil
    python tools/make_polars.py

Umschlag bei 5 % Sehne erzwungen: die Referenz rechnet Anhänge voll turbulent.

Das Debian/Ubuntu-Paket ist mit Gleitkomma-Fallen übersetzt und bricht bei
harmlosen Zwischenwerten ab. Eine kleine Vorlade-Bibliothek schaltet sie aus.
"""
import os
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOILS = ["0010", "0020"]
REYNOLDS = [2.5e5, 5e5, 1e6, 2e6, 4e6, 8e6]
STEP, LAST = 0.5, 20.0


def polar(job, shim):
    naca, re = job
    with tempfile.TemporaryDirectory() as d:
        cmd = (f"PLOP\nG F\n\nNACA {naca}\nOPER\nVISC {re:.0f}\nVPAR\nXTR 0.05 0.05\n\n"
               f"ITER 200\nPACC\np.txt\n\nASEQ 0 {LAST} {STEP}\nPACC\n\nQUIT\n")
        # Hinter dem Auftriebsmaximum kann XFOIL in NaN endlos laufen (NACA 0010).
        # Bis dahin geschriebene Punkte sind gültig; dahinter übernimmt Viterna.
        try:
            subprocess.run(["xfoil"], input=cmd, text=True, cwd=d, timeout=8,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           env={**os.environ, "LD_PRELOAD": shim})
        except subprocess.TimeoutExpired:
            pass
        rows = [line.split() for line in (Path(d) / "p.txt").read_text().splitlines()[12:]]
    return naca, re, [tuple(map(float, r[:3])) for r in rows if len(r) == 9 and "NaN" not in r]


def main():
    with tempfile.TemporaryDirectory() as d, ThreadPoolExecutor(4) as pool:
        shim = f"{d}/nofpe.so"
        subprocess.run(["cc", "-shared", "-fPIC", "-x", "c", "-", "-o", shim], check=True, text=True,
                       input="void _gfortran_set_fpe(int x) { (void)x; }")
        res = list(pool.map(lambda j: polar(j, shim), [(f, r) for f in FOILS for r in REYNOLDS]))
    for f in FOILS:
        out = ["# XFOIL 6.99, NACA " + f + ", Ncrit 9, Umschlag bei 5 % erzwungen; tools/make_polars.py",
               "re,alpha_deg,cl,cd"]
        for naca, re, rows in res:
            if naca != f:
                continue
            missing = int(LAST / STEP) + 1 - len(rows)
            top = max(rows, key=lambda r: r[1])
            print(f"NACA {f} Re {re:.1e}: {len(rows)} Punkte, {missing} nicht konvergiert, clmax {top[1]:.2f} bei {top[0]}°, cd0 {rows[0][2]:.5f}")
            out += [f"{re:.0f},{a:g},{cl:g},{cd:g}" for a, cl, cd in rows]
        (ROOT / "foils" / f"naca{f}.csv").write_text("\n".join(out) + "\n")


main()
