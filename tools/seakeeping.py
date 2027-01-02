#!/usr/bin/env python3
"""Strahlung und Beugung des Rumpfs mit Capytaine (linear, tiefes Wasser),
angenähert durch ein Zustandsraummodell mit gemeinsamen Polen. Schreibt boats/<name>_seakeeping.csv.

    pip install capytaine
    cargo build --release -p sim-cli
    python tools/seakeeping.py obrigado
    python tools/seakeeping.py --high obrigado    (nur Dämpfung je Abschnitt bei 5 bis 10 1/s)
    python tools/seakeeping.py --waterline obrigado    (Höhe der eigenen Wellen am Rumpf, ergänzt die Datei)
    python tools/seakeeping.py --speed obrigado    (Beugungskraft mit Fahrt, ersetzt die Zeilen `diffraction`)
    python tools/seakeeping.py --drift obrigado   (mittlere Kraft ohne Fahrt aus dem Fernfeld, zur Probe)

Achsen der Ausgabe wie im Kern: x vorn, y Steuerbord, z unten, Bezug O.
Zeitgesetz exp(-iωt). Kraft der Strahlung: -(A·a + B·v).
"""
import logging
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import capytaine as cpt
import numpy as np
from capytaine.bem.problems_and_results import LinearPotentialFlowProblem
from scipy.optimize import least_squares

ROOT = Path(__file__).resolve().parent.parent
RHO, G = 1025.0, 9.81  # wie units.rs
DOFS = ["Surge", "Sway", "Heave", "Roll", "Pitch", "Yaw"]
FLIP = np.array([1, -1, -1, 1, -1, -1.0])  # Capytaine: y Backbord, z oben
# Bis 4,2 1/s: darüber stören irreguläre Frequenzen und die Netzfeinheit
OMEGA = np.concatenate([np.arange(0.4, 4.0, 0.2), [4.0, 4.2]])
# Für die Beugung reicht der Bereich, in dem Wellen Energie haben (λ > 3,5 m)
WAVES = np.concatenate([np.arange(0.4, 3.0, 0.2), np.arange(3.0, 4.3, 0.24)])
BETA = np.radians(np.arange(0, 181, 15))
PAIRS = 4  # komplexe Polpaare


def load(name):
    text = subprocess.run([ROOT / "target/release/sailsim", "mesh", name], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    v, t, a, info = [], [], [], {}
    for line in text.splitlines():
        w = line.split()
        if w[0] == "v":
            v.append([float(x) for x in w[1:]])
        elif w[0] == "t":
            t.append([int(x) for x in w[1:]])
        elif w[0] == "a":
            a.append(np.array(w[1:], float).reshape(3, 3))
        elif w[0] == "mass":
            info["mass"], info["cog"], info["k"] = float(w[1]), np.array(w[3:6], float), np.array(w[7:10], float)
        else:
            info["stiffness"] = np.array(w[1:], float)
    info["foils"] = np.array(a)
    v = np.array(v) * [1, -1, -1]  # Drehung um x um 180°, Umlaufsinn bleibt
    faces = [[a, b, c, c] for a, b, c in t]
    return cpt.Mesh(vertices=v, faces=faces, name=name), info


def body(mesh, lid=0.3):
    m = mesh.immersed_part()
    # Deckel gegen irreguläre Frequenzen
    lid = m.generate_lid(z=-0.02, faces_max_radius=lid)
    dofs = cpt.rigid_body_dofs(rotation_center=(0, 0, 0))
    b = cpt.FloatingBody(mesh=m, dofs=dofs, lid_mesh=lid, center_of_mass=np.zeros(3), name=mesh.name)
    return b


def radiation(b, omegas):
    s = cpt.BEMSolver()
    A, B = np.zeros((len(omegas), 6, 6)), np.zeros((len(omegas), 6, 6))
    res = s.solve_all([cpt.RadiationProblem(body=b, omega=w, radiating_dof=d, rho=RHO, g=G) for w in omegas for d in DOFS], progress_bar=False)
    for r in res:
        i, j = list(omegas).index(r.omega), DOFS.index(r.radiating_dof)
        A[i, :, j] = [r.added_mass[d] * FLIP[k] * FLIP[j] for k, d in enumerate(DOFS)]
        B[i, :, j] = [r.radiation_damping[d] * FLIP[k] * FLIP[j] for k, d in enumerate(DOFS)]
    sym = lambda m: 0.5 * (m + m.transpose(0, 2, 1))
    return sym(A), sym(B), res


def excitation(b, omegas, betas):
    s = cpt.BEMSolver()
    res = s.solve_all([cpt.DiffractionProblem(body=b, omega=w, wave_direction=-x, rho=RHO, g=G) for w in omegas for x in betas], progress_bar=False)
    out = {}
    for n, r in enumerate(res):
        fk = cpt.bem.airy_waves.froude_krylov_force(r.problem)
        out[n // len(betas), n % len(betas)] = [np.array([f[d] * FLIP[k] for k, d in enumerate(DOFS)]) for f in (r.forces, fk)]
    pick = lambda i: np.array([[out[a, c][i] for c in range(len(betas))] for a in range(len(omegas))])
    return pick(0), pick(1)


def foil_pressure(tris, omegas, betas):
    """Froude-Krylov-Last auf Kiel und Ruder, Achsen des Kerns, tiefes Wasser"""
    n = 0.5 * np.cross(tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0])
    # Mittelpunkte der Kanten: integriert quadratische Verläufe exakt
    mid = 0.5 * (tris + np.roll(tris, 1, axis=1))
    out = np.zeros((len(omegas), len(betas), 6), complex)
    for i, w in enumerate(omegas):
        k = w * w / G
        for j, b in enumerate(betas):
            q = mid @ [np.cos(b), np.sin(b), 0]
            p = RHO * G * np.exp(-k * mid[..., 2] + 1j * k * q)
            f = -p[..., None] * n[:, None, :] / 3
            out[i, j] = np.concatenate([f.sum((0, 1)), np.cross(mid, f).sum((0, 1))])
    return out


def basis(s, poles):
    """Spalten 1/(s-p) + 1/(s-p*) und i/(s-p) - i/(s-p*) je Polpaar"""
    a, b = 1 / (s[:, None] - poles), 1 / (s[:, None] - poles.conj())
    return np.concatenate([a + b, 1j * (a - b)], 1)


def fit(omegas, H, pairs):
    """H: Frequenz × Eintrag. Gemeinsame Pole durch Ausgleichsrechnung, die Koeffizienten
    folgen je Polsatz linear. H(0) = 0 gilt streng: gleichförmige Fahrt strahlt nicht."""
    s = -1j * omegas
    scale = np.abs(H).max(0)
    split = lambda m: np.concatenate([m.real, m.imag])
    y = split(H / scale)

    def solve(v):
        poles = -np.exp(v[:pairs]) + 1j * np.exp(v[pairs:])
        zero = basis(np.array([0j]), poles).real[0]
        null = np.linalg.svd(zero[None])[2][1:].T
        P = split(basis(s, poles) @ null)
        c = np.linalg.lstsq(P, y, rcond=1e-9)[0]
        return poles, null @ c * scale, P @ c

    best = None
    for spread in (3, 5, 8):
        start = np.log(np.concatenate([0.5 * np.linspace(1, spread, pairs), np.linspace(0.8, spread, pairs)]))
        q = least_squares(lambda v: (solve(v)[2] - y).ravel(), start, bounds=(np.log(0.1), np.log(12)))
        best = q if best is None or q.cost < best.cost else best
    poles, x, _ = solve(best.x)
    return poles, x, basis(s, poles) @ x


def rao(info, A, B, X, omegas, betas):
    """Längsbewegung, Tauchen, Stampfen ohne Fahrt im Frequenzbereich; Tauchen und Stampfen
    je Meter Amplitude"""
    m, c, k = info["mass"], info["cog"], info["k"]
    q = [0, 2, 4]
    M = np.array([[m, 0, m * c[2]], [0, m, -m * c[0]], [m * c[2], -m * c[0], m * (k[1] ** 2 + c[0] ** 2 + c[2] ** 2)]])
    C = np.diag([0, *info["stiffness"]])
    C[1, 2] = C[2, 1] = info["c35"]
    # Die Steifigkeit beim Stampfen kommt um den Schwerpunkt, alles andere gilt um O
    C[2, 2] -= c[0] * info["c35"]
    out = []
    for i, w in enumerate(omegas):
        Z = -w * w * (M + A[i][np.ix_(q, q)]) - 1j * w * B[i][np.ix_(q, q)] + C
        out.append([np.abs(np.linalg.solve(Z, X[i, j][q]))[1:] for j in range(len(betas))])
    return np.array(out)


def main(name):
    logging.getLogger("capytaine").setLevel(logging.ERROR)
    mesh, info = load(name)
    b = body(mesh)
    print(f"{b.mesh.nb_faces} Paneele, Volumen {b.mesh.volume:.3f} m³, kleinste Wellenlänge {b.minimal_computable_wavelength:.2f} m")
    A, B, _ = radiation(b, OMEGA)
    Ainf = radiation(b, np.array([np.inf]))[0][0]
    s = -1j * OMEGA
    H = B + s[:, None, None] * (A - Ainf)
    modes = range(6)
    pairs = [(i, j) for a, i in enumerate(modes) for j in modes[a:] if i % 2 == j % 2]
    # Kopplungen, die wegen der fast symmetrischen Form unter 0,5 % liegen, entfallen
    big = lambda i, j: np.abs(H[:, i, j]).max() > 5e-3 * np.sqrt(np.abs(H[:, i, i]).max() * np.abs(H[:, j, j]).max())
    pairs = [q for q in pairs if big(*q)]
    poles, x, approx = fit(OMEGA, np.array([H[:, i, j] for i, j in pairs]).T, PAIRS)
    for n, (i, j) in enumerate(pairs):
        err = np.abs(approx[:, n] - H[:, i, j]).max() / np.abs(H[:, i, j]).max()
        print(f"{DOFS[i]:6}{DOFS[j]:6} größter Fehler {100 * err:.1f} %")
    # Passivität: der gedämpfte Teil darf keine Energie liefern
    w = np.linspace(0.05, 15, 300)
    R = np.zeros((len(w), 6, 6))
    full = basis(-1j * w, poles) @ x
    for n, (i, j) in enumerate(pairs):
        R[:, i, j] = R[:, j, i] = full[:, n].real
    d = np.sqrt([max(R[:, i, i].max(), 1e-9) for i in range(6)])
    low = np.linalg.eigvalsh(R / d[:, None] / d).min()
    print(f"kleinster Eigenwert der normierten Dämpfung {low:.4f}")
    print("Pole", np.round(poles, 3))
    D, FK = excitation(b, WAVES, BETA)
    # Hydrostatische Kopplung Tauchen-Stampfen aus der Wasserlinie
    info["c35"] = -RHO * G * m_x(b)
    response = rao(info, *(np.array([np.interp(WAVES, OMEGA, M[:, i, j]) for i in range(6) for j in range(6)]).T.reshape(-1, 6, 6) for M in (A, B)), D + FK + foil_pressure(info["foils"], WAVES, BETA), WAVES, BETA)
    edges = np.linspace(b.mesh.vertices[:, 0].min(), b.mesh.vertices[:, 0].max(), 13)
    # Dämpfung und Zusatzmasse je Abschnitt, für den Zusatzwiderstand aus der Energiebilanz
    sections = heave_sections(b, edges)

    f = lambda v: ",".join(f"{y:.6g}" for y in np.ravel(v))
    o = [
        f"# Erzeugt mit tools/seakeeping.py {name}, Capytaine {cpt.__version__}, {b.mesh.nb_faces} Paneele. Nicht von Hand ändern.",
        "# Achsen x vorn, y Steuerbord, z unten, Bezug O; Zeitgesetz exp(-iωt); nur Rumpf ohne Kiel und Ruder.",
        "# mass: Zusatzmasse bei unendlicher Frequenz, zeilenweise 6x6",
        "mass," + f(Ainf),
    ]
    o.append("# pole: Re, Im in 1/s; danach je Paar (i,j) der Freiheitsgrade zwei Koeffizienten")
    o.append("pairs," + ",".join(f"{i}{j}" for i, j in pairs))
    for p in range(PAIRS):
        o.append(f"pole,{poles[p].real:.6g},{poles[p].imag:.6g}," + f(np.stack([x[p], x[PAIRS + p]], 1)))
    o.append("# diffraction: Laufrichtung gegen den Bug (0 = von achtern, 90 = nach Steuerbord) je Spalte;")
    o.append("# Zeile ω, dann je Richtung 6 x (Re, Im) in N/m, N·m/m")
    o.append("beta," + f(np.degrees(BETA)))
    for i, w in enumerate(WAVES):
        o.append(f"diffraction,{w:.6g}," + f(np.stack([D[i].real, D[i].imag], -1)))
    (ROOT / f"boats/{name}_seakeeping.csv").write_text("\n".join(o) + "\n")

    o = [
        f"# Erzeugt mit tools/seakeeping.py {name}. Tauchen (m/m) und Stampfen (rad/m) ohne Fahrt,",
        "# dazu Froude-Krylov-Kraft beim Tauchen und -Moment beim Stampfen je Meter Wellenhöhe (Betrag, Phase rad).",
        "omega,beta_deg,heave,pitch,fk3,phase3,fk5,phase5",
    ]
    for i, w in enumerate(WAVES):
        for j, a in enumerate(BETA):
            z = FK[i, j][[2, 4]]
            o.append(f"{w:.6g},{np.degrees(a):.6g}," + f([*response[i, j], abs(z[0]), np.angle(z[0]), abs(z[1]), np.angle(z[1])]))
    (ROOT / f"validation/reference/{name}_rao.csv").write_text("\n".join(o) + "\n")
    o = [
        f"# Erzeugt mit tools/seakeeping.py {name}. Tauchen je Rumpfabschnitt: Zusatzmasse kg/m und Dämpfung kg/(m·s).",
        "omega,x_m," + "a33,b33",
    ]
    for w, x, a, bb in sections:
        o.append(f"{w:.6g},{x:.6g},{a:.6g},{bb:.6g}")
    (ROOT / f"validation/reference/{name}_sections.csv").write_text("\n".join(o) + "\n")


def m_x(b):
    """∫ x dA der Wasserlinie. Liegt ihr Schwerpunkt achtern, hebt Eintauchen das Heck: Kopplung Tauchen-Stampfen = −ρg ∫ x dA (z unten, Bug hoch positiv)"""
    m = b.mesh
    # ∮ über die Vertikalkomponente der Normalen: Projektion der benetzten Fläche
    return float((m.faces_areas * -m.faces_normals[:, 2] * m.faces_centers[:, 0]).sum())


def heave_sections(b, edges, omegas=OMEGA):
    s = cpt.BEMSolver()
    out = []
    c = b.mesh.faces_centers[:, 0]
    for w in omegas:
        r = s.solve(cpt.RadiationProblem(body=b, omega=w, radiating_dof="Heave", rho=RHO, g=G))
        p = r.pressure[: b.mesh.nb_faces]
        # Kraft nach oben je Paneel bei Bewegung mit 1 m Ausschlag: F = ω²A + iωB
        dF = -p * b.mesh.faces_normals[:, 2] * b.mesh.faces_areas
        assert np.isclose(dF.sum(), w * w * r.added_mass["Heave"] + 1j * w * r.radiation_damping["Heave"], rtol=1e-6)
        for lo, hi in zip(edges[:-1], edges[1:]):
            k = (c >= lo) & (c < hi)
            out.append((w, 0.5 * (lo + hi), dF[k].sum().real / w**2 / (hi - lo), dF[k].sum().imag / w / (hi - lo)))
    return out


def split(mesh):
    """Jedes Dreieck in vier"""
    p = mesh.vertices[mesh.faces[:, :3]]
    a, b, c = p[:, 0], p[:, 1], p[:, 2]
    ab, bc, ca = (a + b) / 2, (b + c) / 2, (c + a) / 2
    v = np.stack([a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca], 1).reshape(-1, 3)
    i = np.arange(len(v)).reshape(-1, 3)
    return cpt.Mesh(vertices=v, faces=i[:, [0, 1, 2, 2]], name=mesh.name)


def high(name):
    """Kurze Wellen gegenan: Begegnungsfrequenzen über OMEGA. Mit dem groben Deckel stören dort
    irreguläre Frequenzen; mit feinem Deckel ändert ein viermal feineres Netz die Summe um < 2 %."""
    b = body(split(load(name)[0]), 0.12)
    edges = np.linspace(b.mesh.vertices[:, 0].min(), b.mesh.vertices[:, 0].max(), 13)
    o = [f"# Erzeugt mit tools/seakeeping.py --high {name}, {b.mesh.nb_faces} Paneele. Wie {name}_sections.csv, höhere Frequenzen.",
         "omega,x_m,a33,b33"]
    o += [",".join(f"{v:.6g}" for v in r) for r in heave_sections(b, edges, [5.0, 6.0, 7.0, 8.0, 9.0, 10.0])]
    (ROOT / f"validation/reference/{name}_sections_high.csv").write_text("\n".join(o) + "\n")


# Abschnitte der Wasserlinie je Seite
STATIONS = 10
# Abstand der Auswertepunkte vom Rumpf: näher stört die Netzfeinheit
OFFSET = 0.05
# Stützstellen der gebeugten Welle am Rumpf: ω und Richtung der Welle, Fahrt des Boots
LINE_WAVES = np.arange(0.6, 4.3, 0.4)
LINE_BETA = np.radians(np.arange(0, 181, 30))
LINE_SPEED = np.array([0, 1.5, 3.0, 4.5])


def line(b):
    """Kanten der Wasserlinie: Mitte, Länge, Normale mit waagerechter Länge eins"""
    m, v, e = b.mesh, b.mesh.vertices, []
    for f, n in zip(m.faces, m.faces_normals):
        f = list(dict.fromkeys(f))
        for p, q in zip(f, f[1:] + f[:1]):
            p, q = v[p], v[q]
            if abs(p[2]) < 1e-6 and abs(q[2]) < 1e-6 and abs(n[2]) < 0.999 and np.hypot(*(p - q)[:2]) > 1e-9:
                # je Meter Höhe zählt die schräge Fläche
                e.append([*(0.5 * (p + q)), np.hypot(*(p - q)[:2]), *(n / np.hypot(*n[:2]))])
    e = np.array(e)
    return e[:, :3], e[:, 3], e[:, 4:]


_job = {}


def _init(name):
    logging.getLogger("capytaine").setLevel(logging.ERROR)
    b = body(load(name)[0])
    r, _, n = line(b)
    _job.update(b=b, points=r + OFFSET * n * [1, 1, 0], s=cpt.BEMSolver())


def _radiated(w):
    """φ/g·iω und ∂φ/∂x/g am Rumpf je Geschwindigkeit in jedem Freiheitsgrad"""
    b, s, x = _job["b"], _job["s"], _job["points"]
    out = []
    for d, f in zip(DOFS, FLIP):
        q = s.solve(cpt.RadiationProblem(body=b, omega=w, radiating_dof=d, rho=RHO, g=G))
        v = f / (-1j * w * G)
        out.append([1j * w * v * s.compute_potential(x, q), v * s._compute_potential_gradient(x, q)[:, 0]])
    return np.array(out)


def _diffracted(job):
    """Höhe der gebeugten Welle am fahrenden Boot, Randbedingung der Welle bei der
    Begegnungsfrequenz; das Feld selbst wie ohne Fahrt (Salvesen, Tuck und Faltinsen 1970)"""
    w, beta, speed = job
    b, s, x = _job["b"], _job["s"], _job["points"]
    k = w * w / G
    meet = w - k * speed * np.cos(beta)
    c, n = b.mesh.faces_centers, b.mesh.faces_normals
    d = np.array([np.cos(beta), -np.sin(beta)])
    flow = G / (1j * w) * k * np.exp(k * c[:, 2] + 1j * k * (c[:, :2] @ d)) * (1j * (n[:, :2] @ d) + n[:, 2])
    # Überholt das Boot die Welle, dreht das Zeitgesetz um: konjugiert rechnen
    turn = np.conj if meet < 0 else (lambda z: z)
    edge = np.zeros(b.mesh_including_lid.nb_faces, complex)
    edge[b.hull_mask] = -turn(flow)
    # sehr langsame Begegnung: Feld wie bei 0,4 1/s
    q = s.solve(LinearPotentialFlowProblem(body=b, omega=max(abs(meet), 0.4), rho=RHO, g=G, boundary_condition=edge))
    return (1j * meet * turn(s.compute_potential(x, q)) + speed * turn(s._compute_potential_gradient(x, q)[:, 0])) / G


def waterline(name):
    """Wasserhöhe am Rumpf durch Strahlung (Zustandsraum mit den Polen der Kräfte) und Beugung,
    beide mit Fahrt. Braucht die Datei aus main() und ergänzt sie um die Zeilen `station`."""
    mesh, _ = load(name)
    r, dl, n = line(body(mesh))
    path = ROOT / f"boats/{name}_seakeeping.csv"
    lines = [l for l in path.read_text().splitlines() if not l.startswith(("station", "# station", "line", "# line"))]
    poles = np.array([complex(*map(float, l.split(",")[1:3])) for l in lines if l.startswith("pole,")])
    with ProcessPoolExecutor(4, initializer=_init, initargs=(name,)) as ex:
        H = np.array(list(ex.map(_radiated, OMEGA)))  # ω, Freiheitsgrad, 2, Kante
        jobs = [(w, x, u) for w in LINE_WAVES for x in LINE_BETA for u in LINE_SPEED]
        D = np.array(list(ex.map(_diffracted, jobs))).reshape(len(LINE_WAVES), len(LINE_BETA), len(LINE_SPEED), -1)
    grid = np.linspace(r[:, 0].min(), r[:, 0].max(), STATIONS + 1)
    slot = np.clip(np.searchsorted(grid, r[:, 0], side="right") - 1, 0, STATIONS - 1)
    P = basis(-1j * OMEGA, poles)
    # Wie in fit(): gleichförmige Fahrt hebt nichts, die stehende Welle steckt im Restwiderstand
    null = np.linalg.svd(basis(np.array([0j]), poles).real[0][None])[2][1:].T
    split_ = lambda z: np.concatenate([z.real, z.imag])
    o, worst = [], np.zeros(2)
    f = lambda v, d: ",".join(f"{y:.{d}g}" for y in np.ravel(v))
    for side in (1, -1):  # Steuerbord ist y < 0 bei Capytaine
        for i in range(STATIONS):
            k = (slot == i) & (r[:, 1] * side <= 0)
            w = dl[k] / dl[k].sum()
            c, area = w @ r[k], dl[k] @ n[k]
            h = H[..., k] @ w
            fit_ = []
            for j in range(2):
                x = null @ np.linalg.lstsq(split_(P @ null), split_(h[:, :, j]), rcond=1e-9)[0]
                worst[j] = max(worst[j], np.abs(P @ x - h[:, :, j])[OMEGA > 1][:, [2, 4]].max() / np.abs(h[:, [2, 4], j]).max())
                fit_.append(x.reshape(2, len(poles), 6).transpose(1, 2, 0))
            near = mesh.vertices[np.abs(mesh.vertices[:, 0] - c[0]) < 0.6]
            # Phase gegen die ankommende Welle am selben Ort: ändert sich langsam, lässt sich interpolieren
            wave = np.exp(-1j * (LINE_WAVES**2 / G)[:, None] * (np.cos(LINE_BETA) * c[0] - np.sin(LINE_BETA) * c[1]))
            d = D[..., k] @ w * wave[:, :, None]
            head = [c[0], -c[1], area[0], -area[1], -area[2], near[:, 2].max(), -near[:, 2].min()]
            o.append("station," + f(head, 4) + "," + f(fit_, 4) + "," + f(np.stack([d.real, d.imag], -1), 3))
    print(f"{len(o)} Abschnitte, größter Fehler bei Tauchen und Stampfen über 1 1/s {np.round(100 * worst, 1)} %")
    lines += [
        f"# line (tools/seakeeping.py --waterline {name}): Stützstellen der Beugung am Rumpf: ω, Richtung in Grad, Fahrt in m/s",
        "lineomega," + f(LINE_WAVES, 4),
        "linebeta," + f(np.degrees(LINE_BETA), 4),
        "linespeed," + f(LINE_SPEED, 4),
        "# station: Abschnitte der Wasserlinie, erst Steuerbord, dann Backbord. x, y; Normale mal Länge (x, y, z); Freibord; Tiefe;",
        "# Wasserhöhe je Geschwindigkeit und dasselbe je m/s Fahrt: Pol x Freiheitsgrad x 2; gebeugte Welle, Phase gegen die",
        "# ankommende am selben Ort: ω x Richtung x Fahrt x (Re, Im)",
    ]
    path.write_text("\n".join(lines + o) + "\n")


def _potentials(w):
    """Potential am Rumpf je Freiheitsgrad bei Geschwindigkeit eins, Achsen des Kerns"""
    b, s = _job["b"], _job["s"]
    out = []
    for d, f in zip(DOFS, FLIP):
        q = s.solve(cpt.RadiationProblem(body=b, omega=w, radiating_dof=d, rho=RHO, g=G))
        # Bewegung mit Ausschlag 1 hat die Geschwindigkeit -iω; bei unendlicher Frequenz führt Capytaine ω als Faktor
        v = q.potential.value / -1j if np.isinf(w) else q.potential / (-1j * w)
        out.append(f * v[: b.mesh.nb_faces])
    return np.array(out)


def speed(name):
    """Beugungskraft am fahrenden Boot nach Salvesen, Tuck und Faltinsen (1970), Form wie bei Bordogna
    (TU Delft 2013, Anhang A.1): Die Welle trifft mit der Begegnungsfrequenz ω_e auf den Rumpf, das Feld ist
    sonst wie ohne Fahrt. Kraft = -(∂/∂t - U ∂/∂x) des Impulses P. Über die Länge integriert bleibt
    iω_e P, dazu das Moment U P_z beim Stampfen und -U P_y beim Gieren. P folgt nach Haskind aus den
    Potentialen der Strahlung, darum reicht je Frequenz ein Satz davon."""
    b = body(load(name)[0])
    with ProcessPoolExecutor(4, initializer=_init, initargs=(name,)) as ex:
        phi = np.array(list(ex.map(_potentials, [*OMEGA, np.inf])))
    top = OMEGA[-1]
    # Probe: Impuls des Tauchens = Zusatzmasse bei unendlicher Frequenz
    heave = -RHO * (phi[-1, 2] * -b.mesh.faces_normals[:, 2]) @ b.mesh.faces_areas
    print(f"Zusatzmasse beim Tauchen, unendliche Frequenz: {heave:.6g}")

    def at(w):
        if w > top:  # das Netz löst kürzere Wellen nicht auf: zwischen dort und unendlich mit 1/ω²
            f = (top / w) ** 2
            return f * phi[-2] + (1 - f) * phi[-1]
        i = np.clip(np.searchsorted(OMEGA, w), 1, len(OMEGA) - 1)
        f = np.clip((w - OMEGA[i - 1]) / (OMEGA[i] - OMEGA[i - 1]), 0, 1)
        return (1 - f) * phi[i - 1] + f * phi[i]

    c, n, area = b.mesh.faces_centers, b.mesh.faces_normals, b.mesh.faces_areas
    D = np.zeros((len(WAVES), len(BETA), len(LINE_SPEED), 6), complex)
    for i, w in enumerate(WAVES):
        k = w * w / G
        for j, beta in enumerate(BETA):
            d = np.array([np.cos(beta), -np.sin(beta)])
            flow = G / (1j * w) * k * np.exp(k * c[:, 2] + 1j * k * (c[:, :2] @ d)) * (1j * (n[:, :2] @ d) + n[:, 2])
            for m, u in enumerate(LINE_SPEED):
                meet = w - k * u * np.cos(beta)
                # Überholt das Boot die Welle, dreht das Zeitgesetz um
                turn = np.conj if meet < 0 else (lambda z: z)
                # ∫ φ_D n_j = -∫ φ_j v_n; Kraft auf den Rumpf = -∫ p n mit p = ρ (iω_e + U ∂/∂x) φ_D
                P = RHO * ((turn(at(abs(meet))) * flow) @ area)
                D[i, j, m] = 1j * meet * P
                D[i, j, m, 4] += u * P[2]
                D[i, j, m, 5] -= u * P[1]
    path = ROOT / f"boats/{name}_seakeeping.csv"
    lines = path.read_text().splitlines()
    old = np.array([list(map(float, l.split(",")[2:])) for l in lines if l.startswith("diffraction,")])
    if old.shape == (len(WAVES), len(BETA) * 12):
        old = old.reshape(len(WAVES), len(BETA), 6, 2) @ [1, 1j]
        print("Fahrt null gegen die bisherige Tabelle, größter Fehler je Freiheitsgrad:",
              np.round(np.abs(D[:, :, 0] - old).max((0, 1)) / np.abs(old).max((0, 1)), 4))
    for m, u in enumerate(LINE_SPEED):
        print(f"{u} m/s, Welle 13,1 m von vorn: Tauchen {np.abs(np.array([np.interp(2.17, WAVES, abs(D[:, -1, m, q])) for q in (2, 4)])).round()}")
    f = lambda v: ",".join(f"{y:.5g}" for y in np.ravel(v))
    new = ["# diffraction: Fahrten in m/s (speed), Laufrichtung gegen den Bug in Grad (beta; 0 = von achtern, 90 = nach Steuerbord).",
           "# Zeile ω der Welle, dann je Richtung und Fahrt 6 x (Re, Im) in N/m, N·m/m (tools/seakeeping.py --speed)",
           "speed," + f(LINE_SPEED), "beta," + f(np.degrees(BETA))]
    new += [f"diffraction,{w:.6g}," + f(np.stack([D[i].real, D[i].imag], -1)) for i, w in enumerate(WAVES)]
    skip = ("diffraction,", "# diffraction:", "# Zeile ω", "beta,", "speed,")
    first = next(i for i, l in enumerate(lines) if l.startswith(skip))
    kept = [l for l in lines[first:] if not l.startswith(skip)]
    path.write_text("\n".join(lines[:first] + new + kept) + "\n")


def drift(name):
    """Mittlere Kraft gegen Wellen von vorn ohne Fahrt aus der Energie im Fernfeld (Maruo 1960):
    was das Boot streut, fehlt der ankommenden Welle. Unabhängige Probe für den Kern."""
    mesh, info = load(name)
    b = body(mesh)
    m, c, k, q = info["mass"], info["cog"], info["k"], ["Heave", "Pitch"]
    M = np.array([[m, -m * c[0]], [-m * c[0], m * (k[1] ** 2 + c[0] ** 2 + c[2] ** 2)]])
    C = np.diag(info["stiffness"]).astype(float)
    C[0, 1] = C[1, 0] = -RHO * G * m_x(b)
    C[1, 1] -= c[0] * C[0, 1]  # vom Schwerpunkt auf O
    s, a = cpt.BEMSolver(), np.linspace(0, 2 * np.pi, 73)[:-1]
    o = [f"# Erzeugt mit tools/seakeeping.py --drift {name}. Wellen von vorn, ohne Fahrt; Kraft gegen das Boot je Amplitude², N/m².", "length_m,force"]
    for length in (5.4, 8.0, 10.53, 13.14, 18.45):
        w = np.sqrt(2 * np.pi * G / length)
        d = s.solve(cpt.DiffractionProblem(body=b, omega=w, wave_direction=np.pi, rho=RHO, g=G))
        r = [s.solve(cpt.RadiationProblem(body=b, omega=w, radiating_dof=j, rho=RHO, g=G)) for j in q]
        fk = cpt.bem.airy_waves.froude_krylov_force(d.problem)
        A, B = (np.array([[getattr(y, z)[i] for y in r] for i in q]) for z in ("added_mass", "radiation_damping"))
        xi = np.linalg.solve(-w * w * (M + A) - 1j * w * B + C, [d.forces[i] + fk[i] for i in q])
        R = 40 * length
        x = np.c_[R * np.cos(a), R * np.sin(a), 0 * a - 1e-6]
        eta = w / G * (s.compute_potential(x, d) + sum(v * s.compute_potential(x, y) for v, y in zip(xi, r)))
        o.append(f"{length},{RHO * G / 4 * (np.abs(eta) ** 2 * R * (1 + np.cos(a))).sum() * (a[1] - a[0]):.5g}")
    (ROOT / f"validation/reference/{name}_drift.csv").write_text("\n".join(o) + "\n")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--drift"]:
        drift(sys.argv[2])
        sys.exit()
    if sys.argv[1:2] == ["--speed"]:
        speed(sys.argv[2])
        sys.exit()
    if sys.argv[1:2] == ["--waterline"]:
        waterline(sys.argv[2])
        sys.exit()
    if sys.argv[1:2] == ["--high"]:
        high(sys.argv[2])
        sys.exit()
    for n in sys.argv[1:] or ["yd41", "obrigado"]:
        main(n)
