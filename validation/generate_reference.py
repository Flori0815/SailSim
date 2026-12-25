#!/usr/bin/env python3
"""Erzeugt die Referenzwerte der YD-41 mit Python-VPP (fester Commit).

    scripts/fetch_orc.sh
    pip install -r validation/requirements.txt
    python validation/generate_reference.py            # schreibt die CSV-Dateien
    python validation/generate_reference.py --check    # prüft nur gegen PLAN 6.2

Jeder Lauf wird mit der Tabelle aus PLAN 6.2 verglichen; Abweichung -> Exit 1.
"""
import argparse
import csv
import subprocess
import sys
import warnings
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VPP = ROOT / "third_party" / "Python-VPP"
COMMIT = "9b9fe8f3f63d902a1df207691109e42932d0a9bb"
sys.path.insert(0, str(VPP / "src"))

import numpy as np  # noqa: E402
from python_vpp.AeroMod import AeroMod  # noqa: E402
from python_vpp.HydroMod import HydroMod  # noqa: E402
from python_vpp.SailMod import Jib, Main  # noqa: E402
from python_vpp.VPPMod import VPP as Solver  # noqa: E402
from python_vpp.YachtMod import Keel, Rudder, Yacht  # noqa: E402

KN = 0.5144  # Umrechnung der Referenz (UtilsMod.KNOTS_TO_MPS)
TWS = [6.0, 10.0, 14.0, 20.0]
TWA = [40.0, 52.0, 75.0, 90.0, 110.0, 135.0]
SPEEDS = [2, 4, 5, 6, 7, 8, 9, 10]

# PLAN 6.2: Fahrt kn / Krängung ° / Abdrift °
PLAN_POLAR = """
5.15/7.0/3.0 6.24/8.6/2.3 6.83/7.0/1.6 6.70/5.5/1.3 5.97/3.4/0.9 4.21/0.8/0.4
7.32/22.1/2.8 7.87/21.5/2.4 8.16/16.6/1.9 8.11/11.5/1.6 7.73/5.7/1.0 6.42/2.2/0.5
7.84/27.9/2.8 8.30/30.0/2.5 8.89/28.0/2.0 9.01/19.9/1.7 8.55/8.8/1.2 7.74/4.0/0.6
8.13/30.0/3.0 8.70/30.0/2.5 9.55/30.0/1.9 10.12/30.0/1.6 10.12/18.2/1.2 9.01/7.4/0.9
"""
# PLAN 6.2: Restwiderstand N, Reibung N
PLAN_RES = [(3, 55), (24, 197), (83, 298), (161, 418), (347, 556), (975, 712), (2190, 886), (3261, 1077)]
# halbe letzte Stelle der Plantabelle plus Reserve für den Optimierer
TOL_POLAR = (0.0075, 0.075, 0.075)


def yd41():
    # Eingaben: runVPP.py des Repos, aber nur Groß + J1
    return Yacht(
        Name="YD41", Lwl=11.90, Vol=6.05, Bwl=3.18, Tc=0.4, WSA=28.20, Tmax=2.30,
        Amax=1.051, Mass=6500, Ff=1.5, Fa=1.5, Boa=4.2, Loa=12.5,
        App=[Keel(Cu=1.00, Cl=0.78, Span=1.90), Rudder(Cu=0.48, Cl=0.22, Span=1.15)],
        Sails=[Main("MN1", P=16.60, E=5.60, Roach=0.1, BAD=1.0),
               Jib("J1", I=16.20, J=5.10, LPG=5.40, HBI=1.8)],
    )


def solve_row(tws):
    vpp = Solver(yd41())
    vpp.set_analysis(np.array([tws]), np.array(TWA))
    vpp.run()
    return vpp.store[0, :, 0, :]


def resistance():
    y = yd41()
    h = HydroMod(y)
    rows = []
    for kn in SPEEDS:
        # wie HydroMod.show_resistance: aufrecht, ohne Seitenkraft
        h.vb, h.phi, h.leeway, h.span_mult = kn * KN, 0.0, 0.0, 1.0
        h.lsm, h.lvr, h.btr = y.measureLSM()
        h.fn = h.vb / np.sqrt(h.g * h.lsm)
        h._get_Ri()
        rows.append([kn, h.fn, float(h._get_Rr()), float(h._get_Rv())])
    return rows


FORCE_COLS = ["tws_kn", "twa_deg", "v_kn", "heel_deg", "leeway_deg", "flat", "red",
              "residuary", "viscous", "induced", "keel_side", "rm_gz", "rm_speed", "rm_crew",
              "hydro_fx", "hydro_fy", "hydro_mx", "awa_deg", "aws", "aero_fx", "aero_fy", "aero_mx"]


def forces(states):
    y = yd41()
    h, a = HydroMod(y), AeroMod(y)
    rows = []
    for s in states:
        tws, twa, v, phi, lee, flat, red = map(float, s)
        hx, hy, hm = h.update(v * KN, phi, lee, twa, tws * KN)
        rr, rv = h._get_Rr(), h._get_Rv()
        ax, ay, am = a.update(v * KN, phi, tws * KN, twa, flat, red)
        rows.append([float(q) for q in [
            tws, twa, v, phi, lee, flat, red, rr, rv, hx - rr - rv, h.Ksf,
            y._get_RmH(phi), h._get_RmV(v * KN), y._get_RmC(phi),
            hx, hy, hm, a.awa, a.aws, ax, ay, am]])
    return rows


def write(path, header, rows):
    with open(path, "w", newline="") as f:
        f.write(f"# Python-VPP {COMMIT}, erzeugt mit validation/generate_reference.py\n")
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        w.writerows([[repr(float(q)) for q in r] for r in rows])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="nur prüfen, nichts schreiben")
    args = ap.parse_args()
    head = subprocess.check_output(["git", "-C", str(VPP), "rev-parse", "HEAD"], text=True).strip()
    if head != COMMIT:
        sys.exit(f"Falscher Python-VPP-Commit: {head}")

    with ProcessPoolExecutor() as pool:
        store = np.array(list(pool.map(solve_row, TWS)))
    res = resistance()

    bad = 0
    plan = [[tuple(map(float, c.split("/"))) for c in line.split()] for line in PLAN_POLAR.strip().splitlines()]
    for i, tws in enumerate(TWS):
        for j, twa in enumerate(TWA):
            for k, name in enumerate(["Fahrt", "Krängung", "Abdrift"]):
                if abs(store[i, j, k] - plan[i][j][k]) > TOL_POLAR[k]:
                    print(f"ABWEICHUNG TWS {tws} TWA {twa} {name}: {store[i, j, k]:.4f} statt {plan[i][j][k]}")
                    bad += 1
    for (kn, _, rr, rv), (prr, prv) in zip(res, PLAN_RES):
        if abs(rr - prr) > 0.51 or abs(rv - prv) > 0.51:
            print(f"ABWEICHUNG Widerstand {kn} kn: {rr:.2f}/{rv:.2f} statt {prr}/{prv}")
            bad += 1
    print(f"{len(TWS) * len(TWA)} Polarpunkte und {len(res)} Widerstandspunkte geprüft, {bad} Abweichungen")

    if not args.check:
        out = ROOT / "validation" / "reference"
        out.mkdir(exist_ok=True)
        polar = [[tws, twa, *store[i, j]] for i, tws in enumerate(TWS) for j, twa in enumerate(TWA)]
        write(out / "yd41_polar.csv", ["tws_kn", "twa_deg", "v_kn", "heel_deg", "leeway_deg", "flat", "red"], polar)
        write(out / "yd41_resistance.csv", ["v_kn", "fn", "residuary_n", "viscous_n"], res)
        # Kraftbilanz an den Gleichgewichtspunkten und an 40 Zufallszuständen daneben
        rng = np.random.default_rng(41)
        rand = rng.uniform([4, 30, 0.5, 0, -1, 0.53, 0.5], [22, 170, 11, 38, 6, 1, 2], (40, 7)).round(3)
        write(out / "yd41_forces.csv", FORCE_COLS, forces([*polar, *rand]))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    warnings.simplefilter("ignore")
    main()
