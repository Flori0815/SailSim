# Physik, Stand M4

## Koordinaten

Welt NED, Körper x vorn, y Steuerbord, z unten, Ursprung O in Mitte LWL auf der
Ruhewasserlinie. Intern SI und Radiant. TWA positiv = Wind von Steuerbord.
Krängung und Abdrift werden positiv nach Lee ausgegeben.

## Bewegungsgleichung

    (M + A) ν̇ + C(ν) ν = Σ τ_i + Gᵀλ      G ν̇ = Vorgabe

C(ν)ν folgt für M und A gemeinsam aus Kirchhoffs Gleichungen (`body::kirchhoff`).
Mit GZ-Kurve (M1) sind Tauchen, Stampfen und Gieren über G gesperrt, mit
Rumpfnetz (M2) nur das Gieren, mit Streifen (M3) nichts. Die Sperren beziehen
sich auf den **Horizont**, nicht auf den gekrängten Körper. λ sind die
Reaktionen, also das, was Auftrieb und Ruder ab M2/M3 leisten müssen.

Bis M2 ist das Gieren vorgegeben: ein idealer Rudergänger hält die *Bahn* (Kiel + Abdrift)
auf Sollkurs, weil die Referenz TWA gegen die Bahn misst.

## Kräfte (Stufe A)

Alle Formeln wie Python-VPP; Funktionsnamen stehen im Quelltext.

| Komponente | Modell |
|---|---|
| Segel | ORC-Beiwerte mit `flat`, `RED`; scheinbarer Wind in Höhe des Flächenschwerpunkts |
| Windwiderstand | Rumpffläche, Wind in halber Freibordhöhe |
| Reibung Rumpf | Hughes-Linie, Formfaktor 1,05 |
| Reibung Anhänge | fünf Streifen, ORC-Reibungslinie |
| Restwiderstand | ORC-Tabelle über Fn, LVR, BTR; Kiel getrennt |
| Induziert | je Träger aus Seitenkraft und effektiver Spannweite |
| Seitenkraft | linear in der Abdrift: Rumpf, Kiel, Ruder |
| Momente | GZ-Kurve, Fahrtanteil, Crew, Hebel der Seitenkraft |

## Rumpfnetz (M2)

`hull/form.rs` erzeugt den Rumpf aus Hauptmaßen, `hull/mesh.rs` schneidet das Netz
an `WaterSurface::elevation` und integriert hydrostatischen plus dynamischen Druck.
Froude-Krylov-Kräfte kommen damit in M7 ohne Änderung am Rumpf dazu. Kiel und
Ruder sind als Volumenkörper im selben Netz.

Der Schwerpunkt folgt aus GM und trimmfreier Schwimmlage. Tauchen und Stampfen
sind konstant linear gedämpft. Die Segelkräfte erzeugen nun ein Stampfmoment, die
Widerstände greifen vereinfacht in O an. Die Stabilität in Fahrt und die Crew
bleiben wie in Stufe A.

## Kiel und Ruder als Streifen (M3)

`foil/strips.rs`: je zehn Streifen mit Hufeisenwirbeln, gespiegelt an der Wurzelebene.

    dΓ_i/dt = (½ V c cl(α_i) − Γ_i) / τ      τ = max(c/V, 4·dt)

α_i enthält Bootsgeschwindigkeit, Drehung (ω×r), Wasserbewegung und den Abwind aller
Wirbel. Damit kommen induzierter Widerstand, Rolldämpfung und Kielabwind am
Ruder ohne eigene Beiwerte heraus. Der Nachlauf liegt gerade in Längsrichtung.

`foil/polar.rs`: XFOIL (`tools/make_polars.py`, `foils/*.csv`), hinter dem letzten
Punkt Viterna, jenseits 90° gespiegelt.

Gegen Doppelzählung: Reibung und Seitenkraft der Anhänge im Rumpfmodell sind null, der
Restwiderstand des Kiels bleibt. Das Munk-Moment nutzt nur die Zusatzmasse des Rumpfs.

Ruderwinkel positiv = dreht nach Steuerbord. Der Autopilot (PID) hält die Bahn.

## Segel als Streifen (M4)

`aero/strips.rs`: je Segel 15 Streifen mit verzögerter Zirkulation wie beim Kiel. Der
Nachlauf zeigt in Richtung des mittleren scheinbaren Winds, die Wasserfläche spiegelt. Fock
und Groß beeinflussen sich über vollständige Hufeisenwirbel: Anstellwinkel aus der Störung
bei ¾ Sehne, Kraft mit der Strömung bei ¼ Sehne.

- **Trimm:** Schot (größter Baumwinkel), Twist, Wölbung je Segel; RED refft wie die Referenz.
- **Baum:** eigener Zustand. Der Wind drückt ihn nach Lee, bis die Schot steht. Damit gibt es
  bei Wende und Halse keine Umschaltung.
- **Wölbung** schlägt mit dem Vorzeichen des Anstellwinkels um, dazwischen killt das Segel.
- **Polaren:** `foils/sail.csv`, dahinter Viterna. Der Druckpunkt wandert nach XFOIL
  und liegt bei 90° in der Mitte.
- **Hinter dem Abriss** verhindert eine künstliche Viskosität, dass Nachbarstreifen
  abwechselnd abkippen. Bei anliegender Strömung ist sie null.

Wirbeleinfluss und Rigg werden einmal je Zeitschritt berechnet.

`trim.rs`: stationärer Löser (Fahrt, Krängung, Abdrift) und Optimierer (Nelder-Mead) auf
höchste Fahrt, mit der Hydrodynamik von M1.

## Was die Referenz nicht hat (nur transient wirksam)

- **Trägheit und Zusatzmassen** (`sim::added_mass`): Potentialtheorie ohne freie
  Oberfläche, Trägheitsradien nach Faustwerten.
- **Rolldämpfung**: Rollgeschwindigkeit verändert die Anströmung von Segel und Kiel.
  Kein eigener Beiwert.
- **Abreißen jenseits 15° Abdrift**: Seitenkraft wird bis 30° aus- und ein
  Querwiderstand eingeblendet. Ohne das trieb das Boot beim Anfahren rückwärts.
- **Bahn oder Kiel als Bezug**: unter 1 m/s zählt zunehmend der Kiel.
- **Munk-Moment**: bis M2 abgeschaltet, ab M3 an.

## Flügelkiel (M6)

Der Faktor `k = span_factor` verlängert die wirksame Kielspannweite. In der Polarrechnung steigen damit
Seitenverhältnis (·k²) und `span_eff` (·k). In den Streifen sinkt der selbst induzierte Abwind des Kiels
mit 1/k². Die Flügel kosten Reibung auf Ober- und Unterseite (`2·Spannweite·Sehne·cf·Formfaktor`).
Ihr eigener Auftrieb beim Krängen und Stampfen ist nicht modelliert.
