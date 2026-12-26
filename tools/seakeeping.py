#!/usr/bin/env python3
"""Strahlung und Beugung des Rumpfs mit Capytaine (linear, ohne Fahrt, tiefes Wasser),
angenähert durch ein Zustandsraummodell mit gemeinsamen Polen. Schreibt boats/<name>_seakeeping.csv.

    pip install capytaine
    cargo build --release -p sim-cli
    python tools/seakeeping.py obrigado
    python tools/seakeeping.py --high obrigado    (nur Dämpfung je Abschnitt bei 5 bis 10 1/s)

Achsen der Ausgabe wie im Kern: x vorn, y Steuerbord, z unten, Bezug O.
Zeitgesetz exp(-iωt). Kraft der Strahlung: -(A·a + B·v).
"""
import logging
import subprocess
import sys
from pathlib import Path

import capytaine as cpt
import numpy as np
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
    info["c35"] = RHO * G * m_x(b)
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
    """∫ x dA der Wasserlinie = Kopplung Tauchen-Stampfen (z unten, Bug hoch positiv)"""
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


if __name__ == "__main__":
    if sys.argv[1:2] == ["--high"]:
        high(sys.argv[2])
        sys.exit()
    for n in sys.argv[1:] or ["yd41", "obrigado"]:
        main(n)
