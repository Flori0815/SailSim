"""Stehendes Wellensystem des Boots in glattem Wasser. Schreibt web/src/obrigado/own_wave.json und nennt die
Wasserhöhe am Ruder für boats/*.toml ([dynamics] stern_wave).

Form der Wellen: lineare Theorie des schlanken Schiffs (Michell 1898, Quellen 2 U ∂y/∂x auf der Mittelebene,
tiefes Wasser), gelöst im Wellenzahlraum: η̂ = i k_x U q̂ e^{-kd} / (g k - U² k_x²).
Höhe der Wellen: Die Theorie gilt für schmale Rümpfe, für die Obrigado gibt sie zu viel Wellenwiderstand. Der
Wellenwiderstand wächst mit dem Quadrat der Höhe, deshalb wird die Höhe mit √(Restwiderstand / Michell) verkleinert
(Restwiderstand aus dem Kern, `sailsim residuary`), nie vergrößert.

Aufruf: python tools/own_wave.py obrigado | dehler37_18 | check   (braucht target/release/sailsim)
"""
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target/release/sailsim"
G, RHO = 9.81, 1025.0
# Länge des Rechengebiets in Rumpflängen, Zellen, Abklinglänge gegen Wellen, die am Rand wieder eintreten
CELL, CELLS, DECAY = 1 / 180, (4096, 2048), 12.0
# Bild für die Anzeige: m vor O (von hinten nach vorn) und m zur Seite
X = np.arange(-30.0, 8.01, 0.5)
Y = np.arange(-18.0, 18.01, 0.5)
# Krängungen der Tabelle, Grad
HEELS = (0, 15, 30, 45)
# Sehne des Ruders an der Wasserlinie, m vor O (RISS)
RUDDER = (-5.54, -4.87)

# Gemessene Wasserhöhe am Rumpf, Wigley, B/L 0,1, T/L 0,0625: (x/L, 1000 η/L), x/L = -0,5 am Bug. Kajitani u. a. 1983,
# abgelesen aus den Vektorbildern von arXiv:2610.14027, Bild 2
WIGLEY = {
    0.25: [(-0.45, 11.5), (-0.40, 3.2), (-0.30, -5.1), (-0.20, -1.1), (0.0, -1.8), (0.20, -2.8), (0.40, 0.5), (0.5, 7.0)],
    0.267: [(-0.45, 11.7), (-0.40, 4.7), (-0.30, -6.1), (-0.20, -4.1), (0.0, -0.3), (0.20, -2.6), (0.40, 0.2), (0.5, 5.5)],
    0.289: [(-0.45, 13.5), (-0.40, 8.0), (-0.30, -5.5), (-0.20, -6.0), (0.0, -0.5), (0.20, -3.0), (0.40, -1.8), (0.5, 6.7)],
    0.316: [(-0.45, 16.4), (-0.40, 10.2), (-0.30, -3.8), (-0.20, -7.8), (0.0, -1.5), (0.20, -0.8), (0.40, -3.0), (0.5, -3.8)],
}


def steps(x, y):
    """Breitensprünge Δy zwischen den Spanten und ihre Orte"""
    dx = x[1] - x[0]
    e = np.vstack([0 * y[:1], y, 0 * y[:1]])
    return np.r_[x[0] - dx / 2, (x[1:] + x[:-1]) / 2, x[-1] + dx / 2], e[1:] - e[:-1]


def michell(x, z, y, u):
    """Wellenwiderstand nach Michell, N"""
    k0, dz = G / u**2, z[1] - z[0]
    at, q = steps(x, y)
    theta = np.linspace(0, np.pi / 2, 2001)[:-1]
    sec = 1 / np.cos(theta)
    i = np.array([np.sum(np.exp(-k0 * l * l * z) * dz * (np.exp(1j * k0 * l * at) @ q)) for l in sec])
    return 4 * RHO * G * G / (np.pi * u * u) * np.trapezoid(abs(i) ** 2 * sec**3, theta)


def sources(x, z, y, length, centre=None):
    """Spektrum der Quellen je m/s Fahrt. `centre`: seitliche Lage der Spantmitte, bei Krängung nicht null"""
    d = CELL * length
    kx, ky = (2 * np.pi * np.fft.fftfreq(n, d) for n in CELLS)
    k = np.hypot(kx[:, None], ky[None, :])
    at, q = steps(x, y)
    c = np.zeros_like(y) if centre is None else centre
    c = np.vstack([c[:1], (c[1:] + c[:-1]) / 2, c[-1:]])
    along = np.exp(1j * np.outer(kx, at))
    out = np.zeros(CELLS, complex)
    for j, zz in enumerate(z):
        part = (along * (-2 * q[:, j])) @ np.exp(-1j * np.outer(c[:, j], ky)) if c.any() else (along @ (-2 * q[:, j]))[:, None]
        out += part * np.exp(-k * zz)
    return kx, k, out * (z[1] - z[0])


def field(source, u, length):
    """Wasserhöhe als Funktion (m vor der Mitte, m zur Seite)"""
    d = CELL * length
    kx, k, q = source
    damped = kx[:, None] - 1j / (DECAY * length)
    den = G * k - u * u * damped**2
    den[0, 0] = 1
    h = 1j * damped * u * u * q / den * np.exp(-((0.8 * k * d) ** 2))
    h[0, 0] = 0
    eta = np.fft.ifft2(h).real / d**2

    def height(fwd, side):
        s, t = np.broadcast_arrays(-np.asarray(fwd, float) / d, np.asarray(side, float) / d)
        i, j = np.floor(s).astype(int), np.floor(t).astype(int)
        f, g = s - i, t - j
        return (1 - f) * ((1 - g) * eta[i, j] + g * eta[i, j + 1]) + f * ((1 - g) * eta[i + 1, j] + g * eta[i + 1, j + 1])

    return height


def frames(name, n=61):
    """Schnitte durch das Netz des Kerns: Orte x über die Wasserlinie und je Ort die Strecken (Anfang, Ende) in y, z, z nach unten"""
    text = subprocess.run([CLI, "mesh", name], capture_output=True, text=True, check=True).stdout
    rows = [l.split() for l in text.splitlines()]
    v = np.array([[float(a) for a in r[1:]] for r in rows if r[0] == "v"])
    tri = v[np.array([[int(a) for a in r[1:]] for r in rows if r[0] == "t"])]
    line = v[abs(v[:, 2]) < 1e-9][:, 0]
    out = []
    for a in np.linspace(line.min(), line.max(), n):
        # knapp neben den Knoten, damit kein Eck genau auf dem Schnitt liegt
        side = tri[:, :, 0] - (a * (1 - 1e-6) + 1e-7)
        ends = []
        for i, j in ((0, 1), (1, 2), (2, 0)):
            cut = side[:, i] * side[:, j] < 0
            t = np.where(cut, side[:, i] / np.where(cut, side[:, i] - side[:, j], 1), np.nan)
            ends.append(tri[:, i, 1:] + t[:, None] * (tri[:, j, 1:] - tri[:, i, 1:]))
        ends = np.array(ends).transpose(1, 0, 2)
        ends = ends[(~np.isnan(ends[:, :, 0])).sum(1) == 2]
        out.append((a, ends[~np.isnan(ends[:, :, 0])].reshape(-1, 2, 2)))
    return out


def slices(shape, heel, down, z):
    """Linker und rechter Rand des um `heel` nach +y gekrängten, um `down` getauchten Spants in den Tiefen z"""
    c, s = np.cos(heel), np.sin(heel)
    a, b = (np.c_[c * p[:, 0] - s * p[:, 1], s * p[:, 0] + c * p[:, 1] + down] for p in (shape[:, 0], shape[:, 1]))
    edges = np.zeros((len(z), 2))
    for n, depth in enumerate(z):
        cut = (a[:, 1] - depth) * (b[:, 1] - depth) < 0
        if cut.any():
            t = (depth - a[cut, 1]) / (b[cut, 1] - a[cut, 1])
            at = a[cut, 0] + t * (b[cut, 0] - a[cut, 0])
            edges[n] = at.min(), at.max()
    return edges


def hull(shapes, heel, nx=180, nz=16):
    """Halbe Breite und Mitte je Ort und Tiefe, bei Krängung mit demselben Volumen wie aufrecht"""
    xs = np.array([a for a, _ in shapes])

    def at(heel, down):
        depth = max((np.sin(heel) * p[..., 0] + np.cos(heel) * p[..., 1]).max(initial=0) for _, p in shapes) + down
        z = (np.arange(nz) + 0.5) / nz * depth
        e = np.array([slices(p, heel, down, z) for _, p in shapes])
        return z, e, np.trapezoid((e[:, :, 1] - e[:, :, 0]).sum(1), xs) * (z[1] - z[0])

    want = at(0.0, 0.0)[2]
    low, high = -0.4, 0.3
    for _ in range(25):
        mid = (low + high) / 2
        low, high = (mid, high) if at(heel, mid)[2] < want else (low, mid)
    z, e, volume = at(heel, high if heel else 0.0)
    length = xs[-1] - xs[0]
    x = xs[0] + (np.arange(nx) + 0.5) / nx * length
    fit = lambda t: np.array([np.interp(x, xs, t[:, j]) for j in range(nz)]).T
    # An den spitzen Enden fehlt der Spant, seine Mitte liegt auf der Achse
    return x, z, fit((e[:, :, 1] - e[:, :, 0]) / 2), fit((e[:, :, 1] + e[:, :, 0]) / 2), volume


def boat(name):
    shapes = frames(name)
    length = shapes[-1][0] - shapes[0][0]
    rows = subprocess.run([CLI, "residuary", name], capture_output=True, text=True, check=True).stdout.split("\n")
    speeds = [tuple(map(float, r.split())) for r in rows if r]
    out = []
    for heel in HEELS:
        x, z, y, centre, volume = hull(shapes, np.radians(heel))
        if not heel:
            scale = [min(1.0, np.sqrt(rr / michell(x, z, y, f * np.sqrt(G * length)))) for f, rr in speeds]
            print(f"{name}: {length:.2f} m, {volume:.2f} m³, Faktor je Froude-Zahl", *(f"{s:.2f}" for s in scale))
        source = sources(x, z, y, length, centre if heel else None)

        def one(i):
            h = field(source, speeds[i][0] * np.sqrt(G * length), length)
            return scale[i] * h(np.linspace(*RUDDER, 9), 0).mean(), scale[i] * h(X[:, None], Y[None, :])

        with ThreadPoolExecutor(2) as pool:
            out.append(list(pool.map(one, range(len(speeds)))))
        print(f"  {heel:2}° am Ruder cm:", *(f"{100 * r:5.1f}" for r, _ in out[-1]), flush=True)
    print("stern_wave = [")
    for i, (f, _) in enumerate(speeds):
        print(f"  [{f:.2f}, " + ", ".join(f"{o[i][0]:.3f}" for o in out) + "],")
    print("]")
    return [f for f, _ in speeds], out


def check():
    """Wasserhöhe am Wigley-Rumpf gegen die Messung"""
    length = 10.0
    x = ((np.arange(200) + 0.5) / 200 - 0.5) * length
    z = (np.arange(20) + 0.5) / 20 * 0.0625 * length
    y = 0.05 * length * (1 - (2 * x[:, None] / length) ** 2) * (1 - (z / 0.0625 / length) ** 2)
    source = sources(x, z, y, length)
    print("| Fn | x/L | gemessen ‰ | gerechnet ‰ |\n|--:|--:|--:|--:|")
    for froude, points in WIGLEY.items():
        h = field(source, froude * np.sqrt(G * length), length)
        for a, m in points:
            print(f"| {froude} | {a} | {m} | {1000 * h(-a * length, 0.05 * (1 - 4 * a * a) * length) / length:.1f} |")


if __name__ == "__main__":
    if sys.argv[1:] == ["check"]:
        check()
    else:
        froude, out = boat(sys.argv[1])
        if sys.argv[1] == "obrigado":
            data = {
                "x": [X[0], X[1] - X[0], len(X)],
                "y": [Y[0], Y[1] - Y[0], len(Y)],
                "heel": HEELS,
                "froude": froude,
                "cm": [[np.rint(100 * h).astype(int).ravel().tolist() for _, h in o] for o in out],
            }
            (ROOT / "web/src/obrigado/own_wave.json").write_text(json.dumps(data, separators=(",", ":")) + "\n")
