#!/usr/bin/env python3
"""Polaren der Obrigado: aus polars/obrigado.json eine SQLite-Datenbank und Routing-CSVs.

  python3 tools/polar_db.py build [ziel.sqlite]        Datenbank und polars/csv/ schreiben
  python3 tools/polar_db.py export [--sail ID|best] [--hs M] [--tp S] [--wave GRAD|wind]
                                                        eine Polare im Format von qtVlm und OpenCPN

Nur Standardbibliothek. Segelwahl „best“ wie in polars/polar.js.
"""
import argparse
import itertools
import json
import math
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_HEEL, MAX_CODE0_AWS, CODE0_AWA = 25, 16, (45, 110)  # wie LIMITS in polars/polar.js


class Polar:
    def __init__(self):
        self.d = d = json.loads((ROOT / "polars/obrigado.json").read_text())
        self.axes = [d[k] for k in ("tws", "twa", "hs", "tp", "wave")]
        self.ids = [s["id"] for s in d["sails"]]

    def rows(self):
        """sail, tws, twa, hs, tp, wave, speed, heel, leeway, aws, awa"""
        d = self.d
        for n, ((k, _), tws, twa, hs, tp, wave) in enumerate(itertools.product(enumerate(self.ids), *self.axes)):
            v = d["speed"][n] / 100
            x, y = tws * math.cos(math.radians(twa)) + v, tws * math.sin(math.radians(twa))
            yield (self.ids[k], tws, twa, hs, tp, wave, v, d["heel"][n] / 10, d["leeway"][n] / 10,
                   math.hypot(x, y), math.degrees(math.atan2(y, x)))

    def at(self, sail, tws, twa, hs, tp, wave):
        """Speed und Heel; linear zwischen den Rasterpunkten"""
        corners = [(self.ids.index(sail), 1.0)]
        for axis, x in zip(self.axes, (tws, twa, hs, tp, wave)):
            i = 1
            while i < len(axis) - 1 and axis[i] < x:
                i += 1
            f = min(1, max(0, (x - axis[i - 1]) / (axis[i] - axis[i - 1])))
            corners = [(n * len(axis) + i - 1 + k, w * g) for n, w in corners for k, g in ((0, 1 - f), (1, f))]
        return [sum(w * self.d[key][n] for n, w in corners) / unit for key, unit in (("speed", 100), ("heel", 10))]

    def best(self, tws, twa, hs, tp, wave):
        found = []
        for s in self.d["sails"]:
            v, heel = self.at(s["id"], tws, twa, hs, tp, wave)
            x, y = tws * math.cos(math.radians(twa)) + v, tws * math.sin(math.radians(twa))
            awa = math.degrees(math.atan2(y, x))
            if not s["code0"] or (math.hypot(x, y) <= MAX_CODE0_AWS and CODE0_AWA[0] <= awa <= CODE0_AWA[1]):
                found.append((v, heel))
        fine = [f for f in found if f[1] <= MAX_HEEL]
        return max(fine)[0] if fine else min(found, key=lambda f: (f[1], -f[0]))[0]

    def table(self, sail, hs, tp, wave):
        """Semikolon-Tabelle, Zeilen TWA, Spalten TWS. wave="wind": Wellen aus der Windrichtung"""
        tws, twa = self.axes[:2]
        out = ["TWA\\TWS;" + ";".join(f"{w:g}" for w in tws), "0" + ";0" * len(tws)]
        for a in twa:
            chi = a if wave == "wind" else float(wave)
            v = [self.best(w, a, hs, tp, chi) if sail == "best" else self.at(sail, w, a, hs, tp, chi)[0] for w in tws]
            out.append(f"{a:g};" + ";".join(f"{x:.2f}" for x in v))
        return "\n".join(out) + "\n"


def build(polar, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    target.unlink(missing_ok=True)
    db = sqlite3.connect(target)
    db.executescript("""
        create table info (key text primary key, value text);
        create table sails (id text primary key, name text, main real, jib real, code0 real);
        create table polar (sail text, tws real, twa real, hs real, tp real, wave real,
            speed real, heel real, leeway real, aws real, awa real,
            primary key (sail, tws, twa, hs, tp, wave)) without rowid;
    """)
    db.executemany("insert into info values (?,?)", [
        ("boat", polar.d["boat"]), ("source", polar.d["source"]), ("note", polar.d["note"]),
        ("units", "kn, Grad, m, s; polar.speed ist Fahrt durchs Wasser, twa und wave zum Kurs durchs Wasser"),
        ("best", f"schnellstes Segel mit Krängung bis {MAX_HEEL} Grad, Code 0 bis {MAX_CODE0_AWS} kn AWS und bei {CODE0_AWA[0]} bis {CODE0_AWA[1]} Grad AWA; "
                 "schafft das keines (over = 1), das mit der geringsten Krängung")])
    db.executemany("insert into sails values (?,?,?,?,?)",
                   [tuple(s[k] for k in ("id", "name", "main", "jib", "code0")) for s in polar.d["sails"]])
    db.executemany("insert into polar values (?,?,?,?,?,?,?,?,?,?,?)", polar.rows())
    db.executescript(f"""
        create table best (tws real, twa real, hs real, tp real, wave real, sail text, speed real, heel real,
            leeway real, aws real, awa real, over integer, primary key (tws, twa, hs, tp, wave)) without rowid;
        insert into best
        select tws, twa, hs, tp, wave, sail, speed, heel, leeway, aws, awa, heel > {MAX_HEEL} from (
            select p.*, row_number() over (partition by tws, twa, hs, tp, wave order by
                p.heel > {MAX_HEEL}, case when p.heel > {MAX_HEEL} then p.heel else 0 end, -p.speed) as rang
            from polar p join sails s on s.id = p.sail where s.code0 = 0
                or (p.aws <= {MAX_CODE0_AWS} and p.awa between {CODE0_AWA[0]} and {CODE0_AWA[1]}))
        where rang = 1;
    """)
    db.commit()
    db.execute("vacuum")
    db.close()


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = a.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build")
    b.add_argument("target", nargs="?", default=str(ROOT / "polars/obrigado.sqlite"))
    e = sub.add_parser("export")
    e.add_argument("--sail", default="best")
    e.add_argument("--hs", type=float, default=0)
    e.add_argument("--tp", type=float, default=5)
    e.add_argument("--wave", default="wind")
    args = a.parse_args()
    polar = Polar()
    if args.cmd == "export":
        print(polar.table(args.sail, args.hs, args.tp, args.wave), end="")
        return
    build(polar, Path(args.target))
    folder = ROOT / "polars/csv"
    folder.mkdir(exist_ok=True)
    for sail in polar.ids:
        (folder / f"{sail}_glatt.csv").write_text(polar.table(sail, 0, 5, "wind"))
    # Windsee: Periode zur Steilheit 1/20, wie in der Oberfläche
    for hs in (0, 0.5, 1, 1.5, 2, 3):
        tp = max(3, math.sqrt(2 * math.pi * 20 * hs / 9.81))
        (folder / f"beste_windsee_{hs:g}m.csv").write_text(polar.table("best", hs, tp, "wind"))


if __name__ == "__main__":
    main()
