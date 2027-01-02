# Physik, Stand M7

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
Widerstände greifen vereinfacht in O an. Die Stabilität in Fahrt und der
Crewhebel nach Luv bleiben wie in Stufe A. Dazu kommen die Lage in Fahrt aus dem Schleppversuch (`hull/running.rs`)
und das Gewicht der Crew im Cockpit, siehe [Lage in Fahrt](validierung.md#lage-in-fahrt-bug-und-heck).

## Kiel und Ruder als Streifen (M3)

`foil/strips.rs`: je zehn Streifen mit Hufeisenwirbeln, gespiegelt an der Wurzelebene.

    dΓ_i/dt = (½ V c cl(α_i) − Γ_i) / τ      τ = max(c/V, 4·dt)

α_i enthält Bootsgeschwindigkeit, Drehung (ω×r), Wasserbewegung und den Abwind aller
Wirbel. Damit kommen induzierter Widerstand, Rolldämpfung und Kielabwind am
Ruder ohne eigene Beiwerte heraus. Der Nachlauf liegt gerade in Längsrichtung.
Am Ruder zählt zur Wasserhöhe die eigene Heckwelle (`tools/own_wave.py`, siehe validierung.md).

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
- **Reff und Rolle:** siehe unten, „Reffen, Rollen und Code 0“.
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

## Trimm und Zeit

Die Beiwerte der ORC gelten für den jeweils besten Trimm. In jedem Augenblick angewandt hieße das: Die Crew trimmt jede
Welle und jede Bö im Sekundentakt aus. Das tut niemand.

- **Feste Schot** (`aero/sheet.rs`): `sheet.csv` sagt, was von Auftrieb und Widerstand bleibt, wenn der scheinbare Wind
  vom Winkel abweicht, für den die Schoten stehen. Gerechnet mit den Segelstreifen (`sailsim sheet`), für Groß mit Fock und
  Groß mit Code 0.
- **Nachtrimmen:** Dieser Winkel folgt dem Wind mit einer Zeitkonstante, `Controls::trim_time`. Null heißt sofort, so
  bleiben alle Vergleiche mit der Referenz, wie sie waren. Im Seegang gelten 60 s.
- **Stampfen und Rollen** gehen in den Wind am Segel ein, bei Beiwerten und bei Streifen.
- **Großschot in der Hand** (`control::mainsheet`, `Controls::main_in_hand`): die eine Ausnahme. Verlangt der Steuermann
  mehr als 20° Ruder zum Abfallen und steht das Boot trotzdem zu hoch, fliegt die Schot auf (60°/s, bis 60°). Erst wenn das
  Ruder wieder unter 10° liegt, kommt sie mit 5°/s dicht.
- **Lose Schot in den Streifen:** Der Baum folgt dann dem Druck im Segel, nicht der freien Anströmung. So killt das Groß
  auch hinter der Fock, statt back zu stehen.
- **Polaren:** Sie sind stationär. Dort zählt der Mittelwert der Kräfte über die Schwankung des Winds am Segel
  (Gauß-Hermite, 3 × 3 Punkte): Bootsbewegung aus `boats/obrigado_sail_flutter.csv`, dazu die Böigkeit nach dem
  Frøya-Spektrum (ISO 19901-1), soweit sie schneller ist als das Nachtrimmen. Schwankung macht dabei nie schneller
  und nie aufrechter.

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

## Seegang (M7)

`waves.rs`: Summe von Airy-Wellen, η = Σ a cos(k·x − ωt + φ), ω² = g k tanh(k h). Wheeler-Streckung: Die Höhe über
Grund wird auf die Ruhewassertiefe gestaucht. JONSWAP mit γ = 3,3, 32 Wellen gleicher Energie, Richtungen nach cos².

`seakeeping.rs`, Daten aus `tools/seakeeping.py` (Capytaine, linear, aufrecht, tiefes Wasser, nur Rumpf):

- **Froude-Krylov** kommt aus der Druckintegration bis zur Wellenoberfläche, auch auf Kiel- und Rudervolumen.
- **Strahlung:** Zusatzmasse bei unendlicher Frequenz, dazu das Gedächtnis als Zustandsraum mit vier komplexen
  Polpaaren für alle sechs Freiheitsgrade (Fehler der Anpassung unter 1 % des Höchstwerts).
- **Beugung:** Tabelle über Frequenz, Einfallswinkel und Fahrt, gerechnet bei der Begegnungsfrequenz. Über 4,2 rad/s (Wellen unter 3,5 m) ausgeblendet.
- **Kiel und Ruder:** Die Streifen fragen die Orbitalgeschwindigkeit ab; dazu Zusatzmasse mal Wasserbeschleunigung.
- **Fahrtkorrektur:** Geschwindigkeiten im Körpersystem, dazu das Munk-Moment des schwankenden Anstellwinkels
  und das Moment aus Fahrt mal Impuls des mitbewegten Wassers.
  Die Begegnungsfrequenz ergibt sich im Zeitbereich von selbst.
- **Eintauchen** (`hull/immersion.rs`): Impuls je Abschnitt an der wirklichen Wasserlinie, mit Wasseraufwurf.
- **Brecher** (`breaking.rs`): Walze auf der Vorderseite des Kamms, Stoß auf den Rumpf.
- **Restwiderstand** mit der über 5 s gefilterten Fahrt (Plan 5.2).

Das Wellenfeld wird je Zeitschritt einmal ausgewertet, in Zeitmitte an der vorausgerechneten Lage. Die Hydrostatik
folgt der Lage in jeder RK4-Stufe.

## Strömung

`current.rs`: Der Strom ist überall gleich. Gerechnet wird im mitbewegten Wasser, sonst ändert sich nichts:

- Wind übers Wasser = Wind über Grund − Strom
- Fahrt über Grund = Fahrt durchs Wasser + Strom
- Wellen: ω = σ + k·U. Über Grund bleibt die Periode gleich, im Wasser ändert sie sich. Gegen starken Strom
  hat die Gleichung keine Lösung: Die Wellen brechen vorher.

Nicht enthalten: Scherung, Wirbel und die Änderung der Wellenhöhe durch den Strom.

## Polaren für Routing

`polars.rs`: Kräfte der Stufe A mit ORC-Beiwerten, `flat` je Punkt auf höchste Fahrt optimiert. Je Segel, Wind und
Winkel entsteht die Fahrt V(D) über einem zusätzlichen Widerstand D. Jeder Seegang ist dann die höchste Lösung von
v = V(Hs² · R(v)).

**R** nach Gerritsma und Beukelman. Je Welle geht die abgestrahlte Leistung ½ b' V² in die Kraft
R = k cos μ / (2 ω_e) · ∫ b' V² dx. b' = b − U da/dx kommt je Rumpfabschnitt aus Capytaine, V ist die Geschwindigkeit
des Abschnitts gegen das Wasser aus dem Schleppversuch der Simulation. Das wird über JONSWAP (γ = 3,3) und cos²-Streuung
gemittelt. Für Wellen ab 90° vom Bug ist R null.

**Code 0** nach ORC VPP Documentation 2025, Abschnitt 5.2.5 („Headsail set flying“), Tab. 5.10, zwischen HHW/HLP 0,572 und
0,675 interpoliert. Die effektive Höhe liegt bei 0,625 in der Mitte zwischen Fock und Spinnaker (Gl. 5.44).

## Propeller, Welle, Bugstrahltunnel

`boat.rs`: D = ½ ρ V² (0,81 · PIPA + 0,07 · π/4 · d²). PIPA nach ORC VPP Documentation 2025, Gl. 6.17 bis 6.23, aus Maßen von
Welle, Bock und Nabe. Festpropeller rechnen mit dem Durchmesser. Ohne Angabe in der Bootsdatei null.

## Reffen, Rollen und Code 0

Groß, Fock und Code 0 haben je einen eigenen Anteil (`SailSet`), unabhängig von RED:

- **Groß, Bindereff:** Das Vorliek wird kürzer, das Unterliek bleibt am Baum. Das restliche
  Segel ist dem vollen ähnlich, die Fläche geht mit dem Quadrat. Beide Boote haben zwei Reffs
  zu je 12 % des Vorlieks.
- **Fock, Rollreff:** Rollen nimmt einen Streifen parallel zum Vorliek weg. Vom Dreieck bleibt
  ein ähnliches Dreieck mit dem Hals an der alten Stelle.
- **Code 0 (nur Obrigado):** dritte Traglinie am Bugspriet mit derselben Polare. 72 m², Breite
  auf halber Höhe 62,5 % des Unterlieks (UK Sailmakers, Cruising Code Zero: 60 bis 65 %).

Zwischen Code 0 und den anderen Segeln ist die Zirkulation über die Sehne verteilt (dünne
Platte nach Glauert, zwei Punkte). Er steht so dicht vor der Fock, dass ein einzelner Wirbel
je Sehne viel zu stark wirkt. Groß und Fock untereinander rechnen unverändert wie in M4.
