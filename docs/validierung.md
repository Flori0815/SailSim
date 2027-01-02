# Validierung

Zahlen: [m1_bericht.md](m1_bericht.md), [m2_bericht.md](m2_bericht.md),
[m3_bericht.md](m3_bericht.md) und [m4_bericht.md](m4_bericht.md). Ein VPP ist ein Modell,
keine Messung. M1 zeigt, dass Kern und Formeln richtig **umgesetzt** sind, nicht
dass sie die Wirklichkeit treffen.

## Kalibrierfaktoren

Keine. Die Schwerpunkthöhe folgt in M2 planmäßig aus dem Ziel-GM, 2,303 m =
GZ(10°)/sin 10°. Der 10°-Punkt ist dadurch kein unabhängiger Test, 20° und 30°
sind es.

Der Vergleich in M3 hebt außerdem GZ des Netzes auf die Vorgabe
(`Component::StabilityFit`). Das ist kein Kalibrieren am Ergebnis, sondern trennt
zwei Fragen: Die Abweichung der Rumpfform (M2) soll nicht die Streifen verfälschen.
Außerhalb dieses Vergleichs ist die Korrektur aus.

## Setzungen (ohne Quelle, nur transient wirksam)

| Größe | Wert | Ort |
|---|---|---|
| Beginn / Ende Abreißen | 15° / 30° | `sim.rs` |
| Beiwert Querwiderstand | 1,0 | `sim.rs` |
| Bahn als Bezug ab | 1 m/s | `sim.rs` |
| Zeitkonstante Rudergänger | 5 s | `control.rs` |
| Rückführung der Sperren | 5 1/s | `body.rs` |
| Nachtrimmen der Schoten im Seegang | 60 s | `m7.rs` |
| Ruder am Ende, Großschot fliegt | 20° | `control.rs` |
| Großschot los / dicht | 60°/s / 5°/s, bis 60° | `control.rs` |
| Trimmhilfe im Browser: dicht / fieren, Folgen | 5°/s / 15°/s, 8 s | `worker.ts` |

Trägheitsradien und Schwerpunkt in `boats/yd41.toml` sind geschätzt. Ein Test
belegt, dass sie das Gleichgewicht nicht verändern.

Dämpfungsgrad Tauchen und Stampfen (0,3) in `boats/yd41.toml`: ebenfalls Setzung,
nur transient wirksam.

## M2: GZ-Kriterium nicht erfüllt

Das Netz liefert bei 10° / 20° / 30° Krängung −5 % / −14 % / −19 % gegenüber der
Vorgabe, erlaubt sind 5 %.

**Die Integration ist nicht die Ursache.** Der Quader trifft Auftrieb und GZ auf
Rundungsfehler, GM und Rollperiode im Rahmen der Auswertung (1e-5 und 0,1 %). Ein
doppelt so feines Rumpfnetz ändert GZ um weniger als 0,5 %. In der Simulation
stimmen Punkte mit wenig Krängung auf 0,1 % Fahrt mit der Referenz überein.

**Die Ursache ist wahrscheinlich die Rumpfform.** Bekannt sind nur Hauptmaße. Was
GZ bei 20–30° bestimmt, steht nicht darin: wie weit der Spant direkt über der
Wasserlinie ausfällt und wie völlig die Wasserlinie ist. Die Grundannahme (gerade
Bordwand) ist die einfachste. Bauchigere Spanten und 4 % weniger benetzte Fläche
erfüllen das Kriterium. Das zeigt nur, dass die Vorgabe mit den Hauptmaßen
*verträglich* ist. Eine Variante auszuwählen, weil sie passt, wäre Kalibrieren.

**Auch die Vorgabe ist ungeprüft.** Sie steht im Repo ohne Herkunft als fünf runde
Werte. Eine kurze Suche nach veröffentlichten Stabilitätsdaten der YD-41 blieb
ohne Ergebnis.

Auflösen lässt sich das mit dem Linienriss der YD-41 oder mit der Entscheidung,
die Spantform ausdrücklich an GZ zu kalibrieren.

## M3: Kriterium nicht an allen Punkten erfüllt

Verlangt sind 3 % Fahrt und 2° Krängung. Erfüllt sind 19 von 24 Punkten mit freiem
Gieren und 23 von 24 mit gesperrtem. Die Referenz kennt kein Giergleichgewicht, nur
der gesperrte Fall vergleicht also dieselbe Aufgabe.

**Hart am Wind (6/40, 6/52, 10/40, 14/40): Ruderdruck.** Das Boot ist mit der
Annahme `sail_x` = 1,41 m leegierig. Das Ruder drückt nach Lee, der Kiel muss mehr
Seitenkraft liefern, Abdrift und Widerstand steigen. Bei 6/40 kostet das
rund 6 %; mit gesperrtem Gieren sind es 0,5 %. `sail_x` ist unbekannt. Kleinere Werte
verbessern diese Punkte (Tabelle im Bericht), sie deshalb zu wählen wäre Kalibrieren.

**10/40 verfehlt auch ohne Ruderdruck knapp** (−3,12 %). Die Abdrift ist dort 1° größer als
in der Referenz. Vermutung: Die Streifen sehen die
gekrängte Anströmung, die Referenz verkleinert die Seitenkraft anders. Nicht geprüft.

**20/90: Gleichgewicht vorhanden, aber instabil.** Mit gesperrtem Gieren und
festem Ruder verschwindet das Giermoment bei etwa −10,6°; dort liegen Fahrt
(rund −2 %) und Krängung (rund −1°) im Kriterium. Lässt man das Gieren frei, luvt das Boot bei
festem Ruder an. Der Autopilot fängt es ab, schwingt aber langsam auf, bis es in
die Sonne schießt. Seine Verstärkungen sind Setzungen und wurden nicht für diesen
Punkt nachgestellt. Mit bekannter GZ-Kurve jenseits 30° neu prüfen.

**Start nahe am Gleichgewicht.** Die Punkte starten mit der Fahrt der Referenz.
Aus 2 m/s Fahrt ergaben sich dieselben Gleichgewichte; 20/90 scheiterte auch dort.

### Annahmen in M3

| Größe | Wert | Wirkung |
|---|---|---|
| Segeldruckpunkt `sail_x` | 1,41 m vor O (Vorlage 10 % LWL) | **Gleichgewicht**, Ruderdruck |
| Lage Kiel / Ruder | 0 / −5,0 m | **Gleichgewicht**, Drehkreis |
| Seitenkraft Rumpf | halber Rumpftiefgang | gering, Rollmoment |
| Ruder: Anschlag, Stellrate, Verzug | 35°, 15 °/s, 0,2 s | nur Manöver |
| Autopilot KP, KD, KI | 1,0 / 1,5 s / 0,1 1/s | nur Manöver und Stabilität |
| Crew-Moment unter 20° Windwinkel | ausgeblendet | nur Wende |
| Profil rückwärts angeströmt | wie vorwärts | nur jenseits 90° |
| Wirbelkern Kielnachlauf am Ruder | halbe Streifenbreite | gering |

Kielprofil NACA 0020 und Ruder NACA 0010 folgen den Dickenverhältnissen der Referenz.

### Geprüft

- Elliptischer Flügel gegen Prandtl: Auftrieb und induzierter Widerstand auf 3 %.
- Rollen klingt ab und in Fahrt viel schneller als im Stand. Wellen- und
  Reibungsdämpfung des Rumpfs im Rollen fehlen, im Stand klingt es real also
  wahrscheinlich schneller ab. Messwerte gibt es nicht.
- Wende gelingt, beide Richtungen sind gespiegelt gleich. Der Autopilot überschießt
  dabei um rund 30°.
- Drehkreis gespiegelt gleich. Der Durchmesser bei 30° Ruder (1,3 LüA) ist klein;
  ohne Quelle für die YD-41 weder bestätigt noch widerlegt.

Die Manövertests fanden zwei Fehler aus M1: Segelbeiwerte bei negativem
scheinbarem Windwinkel und das Vorzeichen im Krängungsfaktor des induzierten
Widerstands. Gleichgewichte waren nicht betroffen.

## M4: Kriterium nicht an allen Punkten erfüllt

Verlangt sind 5 % Fahrt und 3° Krängung. Tauscht man nur die Segel gegen die
Referenz, sind es 9 von 24 Punkten, mit gesperrtem Gieren 10, mit allen Freiheitsgraden 4.

**Hart am Wind passen die Segel.** Bei TWA 40 und 52 weicht die Fahrt höchstens 2,5 %
ab, Auftrieb und Gleitzahl liegen nahe an ORC. 10/52 verfehlt nur die Krängung (3,4°).

**Raumer wird das Modell zu schnell (bis 26 %).** Die Streifen erreichen CL·A bis
182 m², ORC höchstens 139, ab TWA 110 bei zugleich kleinerem Widerstand. Der Optimierer geht dort an die Grenzen für
Wölbung und Twist, nutzt also den höchsten Auftrieb der 2D-Polare aus. Wahrscheinliche Gründe, nicht
einzeln nachgewiesen:

- XFOIL rechnet ein 5 % dickes Profil mit runder Nase. Eine Haut löst an der scharfen
  Vorderkante früher ab.
- Es fehlen Mast und Rigg vor und neben den Segeln.
- Die Abdeckung der Fock durch den abgelösten Nachlauf des Groß fehlt.
- ORC-Beiwerte beschreiben ganze Segel mit Rigg und enthalten solche Verluste.

Ein Abschlag auf den Höchstauftrieb brächte die Punkte in die Grenzen, wäre aber eine Kalibrierung.
Plan 9 lässt sie gegen ORC ausdrücklich zu. Sie ist hier **nicht** vorgenommen.

**Mit freiem Gieren steigt der Ruderdruck.** Bei 6/40 sind es 8,5°, bei 20/40 18°. Die Fock
trägt hart am Wind den größeren Teil, der Druckpunkt liegt also weiter vorn, als `sail_x` in M3 annahm.
Der Optimierer kennt das Giergleichgewicht nicht und flacht das Groß bei viel Wind ab, was
die Leegierigkeit verstärkt. Dazu kommt die unbekannte Lage von Mast und Kiel.

**20/110 bleibt nicht auf Kurs** (kein Gleichgewicht mit freiem Gieren), wie 20/90 in M3.

**Mehrere Gleichgewichte.** An der Abrisskante hängt das Ergebnis vom Weg ab: 6/135 läuft in der
Zeitsimulation auf +6 % statt +26 % ein. 14/135 ist stationär nur vom Nachbarfall aus erreichbar.

### Nachträgliche Entscheidung: Unterliek der Fock

Zuerst rechnete das Modell mit freiem Spalt zwischen Fock und Wasser und war hart am
Wind 4 bis 10 % zu langsam. Dort steht aber der Rumpf. Wie bei Flügel und Rumpf
läuft die Zirkulation jetzt bis zur Wasserfläche durch. Das ist
physikalisch begründet, die Entscheidung fiel aber **nach** dem ersten Vergleich.
Der Bericht zeigt beide Varianten, `Sails::sealed` schaltet um.

### Annahmen in M4

| Größe | Wert | Wirkung |
|---|---|---|
| Lage des Masts | aus `sail_x`: Flächenschwerpunkt der Segel dort | **Gleichgewicht**, Ruderdruck |
| Größte Wölbungstiefe | bei 40 % der Sehne | **Gleichgewicht** |
| Grenzen Trimm | Wölbung Groß 4–14 %, Fock 4–16 %, Twist bis 30°, Fock ab 8° | **Gleichgewicht**, raumschots |
| Killen | Auftrieb unter 4° Anstellwinkel ausgeblendet | Gleichgewicht, falls ein Streifen dort steht |
| Baum | folgt dem Wind in 0,3 s, ohne Trägheit | nur Manöver |
| Fock wechselt wie eine Selbstwendefock | | nur Manöver |

### Geprüft

- Optimierer: findet mit ORC-Beiwerten alle 24 Fahrten der Referenz auf 0,05 % und bei
  20/40 das bekannte bessere Optimum.
- Induzierter Widerstand beider Segel zusammen gegen die Trefftz-Ebene auf 5 %.
- Segelflächen gegen die Formeln der Referenz auf 1 %.
- Wende und Halse: kein Sprung in den Beschleunigungen (halber Zeitschritt
  verkleinert die Änderung je Schritt), gespiegelt gleich.

## M5: Oberfläche

Verlangt ist 10-fache Echtzeit im Desktop-Browser und 3-fache auf dem Handy.

- **Desktop:** rund 20-fach in Chromium ohne Bildschirm auf einem Cloud-Rechner.
- **Handy: nicht gemessen.** Der Knopf „Rechenleistung messen“ zeigt den Wert auf dem Gerät.

Die Seite rechnet mit 10 ms Schritt, die native Vorgabe ist 5 ms. Bei Wende und Halse
unterscheidet sich die kleinste Fahrt zwischen beiden um weniger als 0,5 %
(`sail_maneuvers.rs`). Mit 5 ms erreicht die Seite im selben Test knapp 10-fach.

`web/test/smoke.mjs` vergleicht Fahrt und Krängung der Seite mit der nativen Rechnung und
fährt Wende, Halse und Handruder.

**Trimmhilfe:** interpoliert `validation/m4_trim.csv`. Setzungen: über 135° öffnen die
Schoten linear bis 85° bei 165°, bei der Halse werden sie auf 10° dichtgeholt. Das Reffen bleibt Handarbeit.
Zwischen den Stützpunkten ist der Trimm nicht optimal.

**Darstellung:** Rumpf, Kiel und Ruder sind das Rechennetz, die Segel die gerechneten
Streifen mit Twist und Wölbung. Raumschots zeigt die Seite die zu hohen
Fahrten aus M4.

## M6: Obrigado

Zahlen in [m6_bericht.md](m6_bericht.md), Quellen je Zahl in `boats/dehler37_18.toml` und
`boats/obrigado.toml`. **Nichts ist an die Vergleichswerte angepasst.**

**Zwei unabhängige Vergleiche am selben Rumpf:**

- Gemessene Polare der Dehler 37 CWS mit 1,80 m Kiel (Yachting World 1/1995, 6 bis 7 kn Wind):
  13 von 14 Punkten liegen höchstens 10 % neben dem Band aus 6 und 7 kn (Fehlstelle 150° mit −10,3 %).
  Gegen die Bandmitte allein wären es 9 von 14. Hoch am Wind rechnet das Modell zu schnell, tief raumschots zu langsam.
  Offen: Der Wind wurde vermutlich am Masttopp gemessen, das Modell bezieht ihn auf 10 m Höhe.
- ORC-Zertifikat einer Dehler 36 CWS: 25 von 35 Punkten innerhalb 5 %, 33 innerhalb 10 %.
  Die zwei Ausreißer sind der Kreuzkurs bei 8 und 10 kn (+11 %).

**Zu schnell hoch am Wind.** Beide Vergleiche zeigen dasselbe. Um auf die ORC-Fahrt zu kommen,
fehlen bei 10 kn Wind rund 250 N Widerstand, etwa ein Viertel des Vortriebs. Propeller und Welle erklären davon
wenig: Sie sind eingerechnet und machen dort 18 N aus (bei 6 kn Wind 10 von vorher 88 N). Weitere mögliche Ursachen:
Segelbeiwerte der ORC-Fassung von 2021 gegen die hier verwendeten älteren, abgegriffene Maße von Rigg und Kiel,
angenommener Crewhebel.

**Propeller, Welle, Bugstrahltunnel.** Eigene, abschaltbare Komponente, nur wo die Bootsdatei sie nennt; bei der YD-41
null, M1 bis M5 bleiben unverändert.

- Welle und Propeller nach ORC VPP Documentation 2025, Abschnitt 6.2. Mit den Maßen des Zertifikats 03420001HLM liefert
  die Formel 0,00507 m², das Zertifikat nennt 0,0051 m².
- Das Testboot hatte laut Yachting World einen Faltpropeller auf Welle. Dadurch wird die Testpolare hoch am Wind besser,
  raumschots schlechter: ein Punkt fällt knapp aus dem Band. Das bleibt so stehen.
- Obrigado: Dreiblatt-Drehflügelpropeller auf 30-mm-Welle, Wellenmaße vom Zertifikat des gleichen Rumpfs übernommen.
  Die Nabe ist ungemessen; Bereich 0,055 m (Faltpropeller) bis 0,12 m (Obergrenze der ORC), Nennwert die Mitte.
- Bugstrahltunnel: Beiwert 0,07 auf den Querschnitt (Stuntz, sorgfältig verkleidet, zitiert in Beveridge, *Design and
  Performance of Bow Thrusters*, NSRDC 1971, S. 17). Holtrop und Mennen geben umgerechnet 0,024 bis 0,096 an (nur aus
  zweiter Hand gelesen). Scharfkantige Öffnungen können mehr kosten. Durchmesser 185 mm ist angenommen.
- Zusammen rund 40 N bei 6 kn: 0,3 bis 0,7 % Fahrt ab 12 kn Wind, 3 % bei 6 kn. Voraussetzung ist, dass die Blätter
  beim Segeln wirklich in Segelstellung stehen; blockiert quer wären es rund 107 N.
- Der Widerstand greift vereinfacht in O an, ohne Stampf- und Giermoment und ohne Einfluss auf die Ruderanströmung.

**Fehlerband.** Streuung der Eingangsgrößen (Moment, BWL, Flügelkiel, Masse, Propellernabe) mal beobachtete
Modellabweichung bei ähnlichem Windwinkel (±10°). Der Nennwert bleibt unkorrigiert. Hoch am Wind ist
die untere Grenze daher die realistischere Annahme. Über 135° gilt die Abweichung nur für 6 bis 7 kn
Wind und ist auf andere Stärken übertragen.

**Aufrichtendes Moment.** Drei ORC-Vermessungen des Rumpfs liegen bei 148,7 bis 152,2 kg·m je Grad.
Der Wert 152,2 stammt aus dem vorliegenden Zertifikat 03420001HLM, die beiden anderen (und die
zugehörigen Massen) aus Suchtreffern, deren Originale nicht gelesen wurden.

**Flügelkiel.** Bereich der wirksamen Spannweite: 1,0 (wirkungslos) bis 1,31. Die Obergrenze ist der
kleinste induzierte Widerstand der T-förmigen Wirbelspur (`tools/wing_keel.py`, ohne Flügel gegen die
exakte Lösung geprüft) für 0,8 m Gesamtspannweite bei 1,0 m Kieltiefe. Diese Maße sind **angenommen**.
Der Nennwert 1,15 ist die Mitte und kein Messwert. Die Flügel kosten zusätzlich Reibung.

**Setzungen:** 2 Personen, 160 kg, 1,2 m Hebel; 700 kg Zuladung; LCB in der Mitte; Rudervolumen 25 l;
Kielprofil der Streifen NACA 0020 bei 17,5 % Dicke. Das Crewmoment der Referenz (fehlendes g) ist hier ersetzt.

**Praxis:** Die Polare sucht die höchste Fahrt und nimmt dafür ab 16 kn hoch am Wind rund 30° Krängung
hin. Wer früher refft, ist etwas langsamer.

**Am Boot zu messen**, nach Nutzen sortiert: Flügelspannweite und -sehne, Kielsehnen, GM durch
Krängungsversuch, P, E, I, J, Nabendurchmesser des Propellers, freie Wellenlänge, Tunneldurchmesser. Den Modellfehler zeigt aber nur ein Vergleich mit geloggten Fahrten.

## Lage in Fahrt: Bug und Heck

Anlass: Im Simulator tauchte der Bug der Obrigado deutlich tiefer ein als das Heck. Das stimmte zum Teil. Der Vortrieb
greift hoch über dem Wasser an und drückt den Bug herunter; das ist bei jedem Segelboot so. Zwei Gegenwirkungen fehlten:

1. **Absacken in Fahrt** (`hull/running.rs`). Das eigene Wellensystem senkt das Boot ab, über Fn 0,35 (6,4 kn) vor allem am
   Heck. Gemessen an Sysser 85 im Schlepptank Delft, ohne Segelmoment (Kleijweg, wiedergegeben in
   [A Bare Hull Upright Trimmed Resistance Prediction for High Performance Sailing Yachts](https://repository.tudelft.nl/file/File_b89cddac-c130-429c-9b24-b71e453a1061),
   MSc TU Delft, Tabelle 8.3): 0,0° bei Fn 0,35, 0,85° Bug hoch bei Fn 0,45. Der Kern setzt die Last an, die
   das Boot genau in diese Lage bringt.
2. **Gewicht der Crew im Cockpit.** 160 kg, 4,1 m hinter O, heben den Bug um 0,5°. Vorher zählte nur ihr Hebel nach Luv.

Glattes Wasser, eingeschwungen, Nicken (positiv = Bug hoch) und Eintauchen an den Enden der Wasserlinie gegen die Ruhelage:

| Wind kn | TWA | Nicken vorher | Bug / Heck cm | Nicken jetzt | Bug / Heck cm |
|--:|--:|--:|--:|--:|--:|
| 10 | 45 | −0.70° | +1 / −10 | −0.25° | −1 / −4 |
| 14 | 50 | −1.05° | +1 / −15 | −0.40° | −1 / −7 |
| 12 | 90 | −0.99° | +6 / −10 | −0.23° | +3 / −1 |
| 18 | 90 | −1.54° | +8 / −16 | −0.49° | +3 / −4 |
| 14 | 130 | −0.64° | +5 / −5 | −0.08° | +3 / +2 |
| 20 | 150 | −1.15° | +9 / −9 | −0.25° | +5 / +1 |
| 25 | 130 | −2.55° | +15 / −25 | −1.04° | +8 / −8 |

Fahrt und Krängung bleiben dabei praktisch gleich.

**Grenzen.** Sysser 85 ist breiter und leichter als die Obrigado. Ein schwererer Rumpf macht höhere Wellen und sackt
eher mehr ab, die Werte sind also eher zu klein; belegt ist das hier nicht. Gemessen ist nur aufrecht, gekrängt gilt dieselbe Lage (Annahme).
Der aufrichtende Hebel bleibt der in Ruhe, denn mit dem Rumpf sinkt auch das Wasser an ihm. Annahme ist auch, dass das Boot
ohne Crew an Deck ohne Trimm schwimmt: Wo Tanks, Kette und Gepäck liegen, ist nicht bekannt.
Am Boot prüfbar: Wasserpass vorn und achtern im Hafen ablesen, einmal mit und einmal ohne Crew im Cockpit.

**Form: geprüft und verworfen.** Nach dem Riss liegt der Auftrieb rund 0,5 m hinter der Mitte der Wasserlinie, im Rechenmodell
genau in der Mitte. Die Form aus Hauptmaßen kann ihn nur verschieben, indem sie die breiteste Stelle verlegt, hier um 1,36 m nach
achtern. Das Heck bleibt dabei spitz, statt breit auszulaufen. Mit dieser Form lief der Schleppversuch in 36 m langen, 2 m hohen
Wellen ohne den Anteil fürs tiefe Eintauchen davon, und am Wind kostete 1,2 m Welle rund 1 kn mehr. An der Schwimmlage in glattem Wasser änderte sie fast nichts (höchstens 0,15°).
Deshalb bleibt `lcb = 0`. Besser würde es nur mit Spanten aus einem Linienriss.

### Heckwelle am Ruder

Anlass: Im Simulator war das Ruder oft oben zu sehen. Im Riss endet das Blatt genau an der Wasserlinie, jede kleine Hebung
legt es also frei. Die Bewegung des Boots war nicht das Problem, es fehlte Wasser: In Fahrt steht am Heck die eigene
Heckwelle. Der Kern kannte sie nicht, und die Anzeige setzte dort eine erfundene Welle hin, bei 6 kn sogar ein Tal.

**Ansatz** (`tools/own_wave.py`): lineare Theorie des schlanken Schiffs (Michell) für die Form der Wellen, mit dem Rumpf des Kerns. Der
Wellenwiderstand wächst mit dem Quadrat der Höhe. Für den breiten Rumpf gibt die Theorie zu viel davon, deshalb ist die Höhe mit
√(Restwiderstand / Michell) verkleinert (0,57 bis 1,0). Das ist kein am Ergebnis eingestellter Faktor, beide Werte stehen vorher fest.
Gekrängt liegt der Rumpf nach Lee versetzt im Wasser und mit ihm der Wellenberg, das Ruder steht dann daneben. Dafür wird der gedrehte
Rumpf mit gleichem Volumen gerechnet, die Verkleinerung bleibt die von aufrecht (Annahme).

| Wasser am Ruder cm, bei kn | 3,7 | 4,6 | 5,5 | 6,4 | 7,3 | 8,2 |
|--|--:|--:|--:|--:|--:|--:|
| aufrecht | 0 | 4 | 15 | 28 | 45 | 46 |
| 15° Krängung | −1 | 6 | 22 | 37 | 49 | 40 |
| 30° Krängung | 2 | 11 | 15 | 20 | 23 | 7 |
| 45° Krängung | 2 | 0 | 1 | 11 | 17 | 5 |

**Probe** am Wigley-Rumpf (ohne Verkleinerung): Wasserhöhe am Rumpf in Promille der Länge, gemessen / gerechnet, über x/L (−0,5 = Bug). Messung:
Kajitani u. a. 1983, abgelesen aus Bild 2 von [arXiv:2610.14027](https://arxiv.org/abs/2610.14027).

| Fn | -0.45 | -0.40 | -0.30 | -0.20 | +0.00 | +0.20 | +0.40 | +0.50 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 0.25 | 12 / 10 | 3 / 7 | −5 / −7 | −1 / −3 | −2 / 0 | −3 / −3 | 0 / −0 | 7 / 0 |
| 0.267 | 12 / 10 | 5 / 8 | −6 / −5 | −4 / −6 | −0 / 2 | −3 / −4 | 0 / 1 | 6 / 4 |
| 0.289 | 14 / 10 | 8 / 10 | −6 / −2 | −6 / −8 | −0 / 1 | −3 / −2 | −2 / −4 | 7 / 2 |
| 0.316 | 16 / 11 | 10 / 11 | −4 / 2 | −8 / −9 | −2 / −4 | −1 / 1 | −3 / −4 | −4 / −2 |

Die Wellen liegen richtig, die Spitze am Bug ist rund ein Drittel zu niedrig, direkt am Heck meist auch.

**Wirkung.** Im Kern taucht das Ruder entsprechend tiefer ein (`[dynamics] stern_wave`), am Wind bei 14 kn sinkt die Ruderlage von
3,0° auf 2,6°, die Fahrt bleibt gleich. Die Anzeige nutzt dasselbe Wellenbild. Anteil der Zeit, in der die Oberkante des Ruders frei liegt:

| Fall | ohne | mit Heckwelle |
|---|--:|--:|
| nur Fock, 18 kn, TWA 57°, Welle 1,5 m / 5 s, 5,2 kn Fahrt | 44 % | 17 % |
| dasselbe mit 6 s, 6,0 kn Fahrt | 49 % | 3 % |
| 14 kn, TWA 50°, Welle 1 m | 74 % | 12 % |
| 14 kn, TWA 90°, Welle 1 m | 62 % | 8 % |
| 12 kn, TWA 90°, glatt | 100 % | 0 % |

In kurzer, steiler Welle und bei wenig Fahrt bleibt das Ruder also zeitweise oben frei. Das ist bei dieser Ruderlage zu erwarten.

**Grenzen.** Eine Messung an der Obrigado gibt es nicht. Die Theorie kennt weder den flachen Überhang über dem Ruder noch
die Abdrift. Auf Auftrieb und Trimm wirkt die Welle nicht zusätzlich, das steckt schon in der gemessenen Lage in Fahrt.
Am Boot prüfbar: Wie weit steht das Wasser bei 6 und 7 kn am Spiegel hoch? Ein Foto von achtern genügt.

**Nebenbefund.** In `tools/seakeeping.py` hatte die Kopplung von Tauchen und Stampfen das falsche Vorzeichen, und die Steifigkeit
beim Stampfen galt um den Schwerpunkt statt um O. Bei symmetrischem Rumpf sind beide Terme nahezu null, die vorhandenen Daten ändert das nicht.

## M7: Seegang

Zahlen in [m7_bericht.md](m7_bericht.md).

**Erfüllt:** Dispersion auch in flachem Wasser, Froude-Krylov, lange Wellen (Tauchen → Amplitude, Stampfen → Steigung),
Bewegungen gegen Capytaine auf 2 % des Höchstwerts, beschränkte Energie im unregelmäßigen Seegang, halber Zeitschritt
ohne Änderung, WASM bitgleich mit nativ.

### Zusatzwiderstand: eigene Wellen an der Wasserlinie

Der Zusatzwiderstand ist eine Kraft zweiter Ordnung. Bis Dezember 2026 enthielt der Kern davon nur den Druck der
ankommenden Welle am bewegten Rumpf und die Drehung der linearen Kräfte. Er erreichte 40 bis 60 % der Messwerte. Es
fehlte das Wasser, das der Rumpf selbst aufwirft: Strahlung und Beugung heben und senken die Wasserlinie, und auf dieser
Fläche steht Druck. Nach Choi (TU Delft 2018) ist das der größte Anteil, vor allem am Bug; nach Hengelmolen und Wellens (2022)
folgt der Zusatzwiderstand eines Schiffs dem Quadrat der relativen Wasserhöhe am Bug.

**Ansatz** (`Seakeeping::waterline`): an 20 Abschnitten der Wasserlinie ist ζ die Wasserhöhe über der Konstruktionslinie,
ζ₀ dieselbe nur mit der ankommenden Welle. Zusätzliche Kraft je Meter: −½ρg (ζ² − ζ₀²) n. Über Deck und unter dem Kiel
wächst sie nur noch linear. Die Höhe der eigenen Wellen folgt aus dem Potential φ von Capytaine mit
ζ = −(∂φ/∂t − U ∂φ/∂x)/g, das Feld bei der Begegnungsfrequenz und sonst wie ohne Fahrt (Salvesen, Tuck und Faltinsen
1970). Die abgestrahlten Wellen nutzen dieselben Pole wie die Kräfte; größter Fehler dabei über 1 1/s: 4 %, beim Fahrtterm 16 %.

Dazu eine Berichtigung: Der Kern rechnet die Zusatzmasse nach Kirchhoff. In unbegrenztem Wasser hebt der Term m_z q w die
Längskraft der mitdrehenden Zusatzmasse im Mittel genau auf. An der Oberfläche müssten das zwei Druckterme leisten
(Geschwindigkeitsquadrat, eigener Druck am verschobenen Rumpf). Nachgerechnet sind sie zusammen klein: höchstens 0,03 in der
Einheit der Tabelle unten. Deshalb entfällt der Term, und die beiden Druckterme bleiben weg.

**Probe im Stand** (`own_waves.rs`): Kraft je Amplitude² gegen die im Fernfeld gestreute Energie, eine unabhängige Rechnung.

| Wellenlänge m | Kern N/m² | Fernfeld N/m² |
|--:|--:|--:|
| 5,4 | 9094 | 5878 |
| 8,0 | 10749 | 11581 |
| 10,5 | 7479 | 10035 |
| 13,1 | 2214 | 3720 |
| 18,5 | 180 | 423 |

### Zusatzwiderstand: tiefes Eintauchen

Strahlung und Beugung gelten für kleine Bewegungen um die Konstruktionswasserlinie. Taucht ein Abschnitt tiefer ein, wird er breiter
und reißt mehr Wasser mit. `hull/immersion.rs` rechnet das mit der Impulsmethode nach von Kármán in der Form von Kapsenberg (TU Delft
2018): f = −D/Dt (a w), a = ½ρπ b² mit der halben Breite b an der wirklichen Wasserlinie, 24 Abschnitte, Höhe mit ankommender und
eigener Welle. Es zählt nur der Unterschied zur Konstruktionswasserlinie. Beim Austauchen bleibt nur der Auftrieb. Die räumliche Minderung
(0,82) folgt aus der Zusatzmasse von Capytaine, nicht aus einer Anpassung. Längs wirkt −a w ∂V/∂x (Impuls in ungleichförmiger
Strömung); im Mittel ist das k/ω_e mal die Verlustleistung, geprüft in `immersion.rs`.

Beim Eintauchen steigt das Wasser neben dem Rumpf hoch und die benetzte Breite wächst schneller als die Tauchtiefe. Der Faktor 1 + ψ
folgt Kapsenberg (Gl. 6.9 bis 6.11), ohne seine stehende Bugwelle. Ein Keil trifft damit die Formel von Payne auf 10 % (`immersion.rs`).

**Bei hohen Wellen** (5,9 kn, von vorn):

| Welle | Tauchen ohne | mit | Widerstand ohne | mit | Beiwert am Bug |
|---|--:|--:|--:|--:|--:|
| 13,5 m lang, 0,26 m hoch | 0,96 | 0,80 | 479 N | 312 N | 0,19 |
| 13,5 m, 0,50 m | 0,86 | 0,68 | 1335 N | 766 N | 0,18 |
| 13,5 m, 0,80 m | 0,69 | 0,57 | 2301 N | 1445 N | 0,18 |
| 18 m, 0,26 m | 1,42 | 1,26 | 180 N | 120 N | 0,14 |
| 18 m, 0,60 m | 1,41 | 1,07 | 850 N | 470 N | 0,14 |
| 18 m, 1,00 m | 1,46 | 0,93 | 2967 N | 1131 N | 0,17 |

Der Widerstand wächst langsamer als mit dem Quadrat der Wellenhöhe, bei 13,5 m Länge aber mit dem Quadrat der Wasserhöhe am Bug.
Dasselbe maßen Hengelmolen und Wellens (2022) im Tank; eingebaut ist es nicht. Der Zahlenwert ist nicht übertragbar, sie schleppten
ein schlankes Schiff.

### Fahrt in den Wellenkräften

Bis Dezember 2026 kannten Strahlung und Beugung die Fahrt nicht. Jetzt gilt die Streifentheorie mit Fahrt (Bordogna, TU Delft 2013,
Anhang A.1):

- **Beugung** (`tools/seakeeping.py --speed`): Kraft aus den Potentialen bei der Begegnungsfrequenz statt der Wellenfrequenz, Tabellen
  für 0 / 1,5 / 3 / 4,5 m/s. Dazu das Moment aus Fahrt mal Impuls.
- **Strahlung** (`Seakeeping::momentum`): Fahrt mal Impuls des mitbewegten Wassers als Stampf- und Giermoment.

Beide Momente zählen nur für schnelle Schwankungen. Die Streifentheorie setzt Schwingungen voraus, die schnell sind gegen Fahrt durch
Länge. Gleichförmig gibt es diese Momente nicht, dort stecken sie in den Kräften für glattes Wasser. Die langsame Bewegung gegen das
Wasser wird deshalb abgezogen, geglättet über die Zeit, in der das Wasser an der halben Wasserlinie vorbeiströmt (`PASSING` in
`sim.rs`, Setzung). Die beiden Munk-Momente rechnen jetzt ohne die Orbitalgeschwindigkeit: Den Anteil der Welle enthält die Beugung,
er zählte sonst doppelt.

Mit einer festen Glättung über 5 s schaukelte sich das Boot ab 8,7 kn in glattem Wasser von selbst auf, mit 7 bis 9 s Periode, und der
Zusatzwiderstand bei 9 kn war um ein Vielfaches zu groß. Die Grenze ist nach dieser Überlegung gesetzt, nicht am Tank: Ohne
sie läge das Stampfen näher an den Messwerten (0,56 statt 0,52 bei λ/LWL 2,05). `boat_calms_down_at_every_speed` prüft, dass nichts wächst.

**Bewegungen gegen den Tank**, Fn 0,325, Modell 43 (breit), vom Diagramm abgelesen (`validation/reference/delft_motions.csv`):

| Wellenlänge/LWL | Tauchen Tank | Simulation | Stampfen Tank | Simulation |
|--:|--:|--:|--:|--:|
| 1,17 | 0,61 | 0,30 | 0,34 | 0,26 |
| 1,32 | 0,88 | 0,52 | 0,47 | 0,36 |
| 1,46 | 1,09 | 0,74 | 0,56 | 0,44 |
| 1,75 | 1,19 | 1,10 | 0,59 | 0,52 |
| 2,05 | 1,22 | 1,28 | 0,56 | 0,52 |

In langen Wellen passt es auf 12 %. In kurzen Wellen taucht die Simulation 30 bis 50 % weniger als das Modell und stampft rund 23 %
weniger. Ob das am anderen Rumpf liegt oder am Modell, lässt sich hier nicht trennen.

### Segel beim Stampfen

Verlieren die Segel Vortrieb, wenn der Mast durch die Luft schwingt? Ja. Das alte Modell zeigte davon nichts, denn die Beiwerte
der ORC gelten für den besten Trimm, und den bekam das Segel in jedem Augenblick. Persson (Chalmers 2025) schreibt dazu, dass
auf See kaum jemand innerhalb einer Welle nachtrimmt und deshalb ein Beiwert neben dem besten Trimm gehört.

`sailsim sail-pitch`: Boot festgehalten, Stampfen aufgezwungen (2,5 rad/s). Vortrieb gegen das ruhige Boot, bei ±4° und ±8°:

| Wind, TWA | Segelstreifen, Schot fest | Beiwerte, Schot fest | Beiwerte, bester Trimm (früher) |
|---|--:|--:|--:|
| 10 kn, 45° | −3,6 / −9,7 % | −2,5 / −9,6 % | −0,3 / −1,3 % |
| 16 kn, 45° | −2,8 / −9,0 % | −1,5 / −5,8 % | 0,0 / −0,1 % |
| 10 kn, 90° | −7,6 / −24,3 % | −8,7 / −25,3 % | +0,1 / +1,3 % |
| 16 kn, 90° | −3,1 / −13,2 % | −7,6 / −19,7 % | +0,5 / +1,8 % |

Die Beiwerte mit fester Schot stammen aus denselben Streifen, die Übereinstimmung zeigt also nur, dass die Übertragung stimmt.
Eine Messung an einem stampfenden Rigg ist hier nicht verglichen. Halb bei 16 kn verliert der Weg über die Beiwerte mehr als die
Streifen.

**Nicht belegt:** die 60 s fürs Nachtrimmen; eine Quelle für diese Zeit wurde nicht gefunden. Ebenso, dass der Wind quer so
stark schwankt wie längs. **Möglich doppelt:** Die Beiwerte der ORC sind zum Teil an Segelschiffen im Betrieb abgeglichen und
können etwas unvollkommenen Trimm schon enthalten.

### Großschot in der Hand

In der Bö hält das Ruder ein überpresstes Boot nicht mehr, es schießt in den Wind. Eine gute Crew wirft vorher die Großschot los.
Test `hand_trim.rs`, Bö auf das 1,4- bis 2,2-fache:

| Segel | Schot fest: mittleres Anluven | Schot in der Hand |
|---|--:|--:|
| Beiwerte, 14 kn × 1,4 | 72,4° (geht durch den Wind) | 7,2° |
| Streifen, 16 kn × 2,2 | 24,8° | 12,1° |

Die Bö für die Streifen war vorher 1,9-fach. Mit der Heckwelle am Ruder luvt das Boot darin auch mit fester Schot nur noch 11,5° an;
erst eine stärkere Bö zeigt den Unterschied.

Danach kommt die Schot langsam wieder dicht. Im Browser und in allen Fahrten im Seegang ist das an.

### Brechende Wellen

`breaking.rs`: Ein Kamm bricht, wenn sein Wasser schneller als 0,388 g fällt. Dann läuft auf seiner Vorderseite eine Walze mit der Welle
mit (Querschnitt π a²/4, Dicke zu Länge 0,11). Trifft sie den Rumpf, verliert sie dort die Geschwindigkeit senkrecht zur Außenhaut.
Die Häufigkeit am festen Ort trifft die Formel von Srokosz (0,080 gegen 0,082).

`sailsim breakers`, 16 kn Wind, 45°, sechs Seegänge je Zeile, einmal mit und einmal ohne den Stoß:

| Hs / Tp | Hs / Wellenlänge | Treffer je Stunde | größte Längskraft | Unterschied der Fahrt |
|:-:|--:|--:|--:|--:|
| 0,5 m / 2,5 s | 0,051 | 655 | 1,9 kN | −0,03 ± 0,01 kn |
| 1,0 m / 4,0 s | 0,040 | 35 | 5,6 kN | −0,02 ± 0,01 kn |
| 1,5 m / 4,5 s | 0,047 | 80 | 6,7 kN | −0,03 ± 0,03 kn |
| 2,0 m / 5,0 s | 0,051 | 125 | 13,4 kN | −0,18 ± 0,33 kn |

Im Mittel kosten Brecher also kaum Fahrt: bis 1 m Welle 0,02 bis 0,03 kn, darüber liegt der Unterschied innerhalb der Streuung.
Einzelne Stöße sind kräftig.
Die Schwelle ist unsicher: Im Feld streut sie stark (Guimarães u. a. 2026).

### Gegen Messungen

Bordogna (TU Delft 2013) schleppte zwei Rümpfe der Delfter Reihe gegen Wellen. R/(ρ g L a²) bei Froude-Zahl
0,325 (5,9 kn), Werte vom Diagramm abgelesen, nicht zum Anpassen benutzt:

| Wellenlänge/LWL | Tank, breit | Tank, schmal | bis Dezember 2026 | mit eigenen Wellen | und Eintauchen | und Fahrt | Energiebilanz |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 1,17 | 0,27 | 0,16 | 0,11 | 0,26 | 0,23 | 0,21 | 0,22 |
| 1,32 | 0,33 | 0,23 | 0,15 | 0,29 | 0,24 | 0,22 | 0,27 |
| 1,46 | 0,33 | 0,26 | 0,16 | 0,27 | 0,22 | 0,21 | 0,28 |
| 1,75 | 0,20 | 0,17 | 0,12 | 0,18 | 0,14 | 0,14 | 0,25 |
| 2,05 | 0,12 | 0,07 | 0,07 | 0,10 | 0,08 | 0,07 | 0,19 |

Die Obrigado liegt in der Breite zwischen beiden Rümpfen, näher am breiten. Sie ist keiner davon, der Vergleich zeigt also
Größe und Verlauf. Er reicht nur bis 0,18 m Amplitude und gilt genau gegenan, aufrecht und ohne Segel. Bei λ/LWL 1,46 und 1,75 liegt das
Modell 18 bis 19 % unter dem schmalen Rumpf, also eher zu niedrig. Die Fahrt in den Kräften hat daran nichts verbessert.

**Folge:** Bei 45° am Wind und 0,5 / 1 / 1,5 m Welle kosten die Wellen bei 16 kn 9 / 20 / 16 % Fahrt (vor fester Schot 8 / 14 / 7 %) und bei
10 kn 23 / 41 / 31 % (vorher 21 / 30 / 21 %). Halb und raumschots ändert sich wenig (höchstens 3 %).

**Offen:**

- Kein Wasser an Deck.
- Die stehende Bugwelle in glattem Wasser fehlt in ζ und beim Eintauchen. Am Ruder ist die eigene Welle enthalten.
- Tauchen in kurzen Wellen (λ/LWL unter 1,5) ist kleiner als im Tank.
- In sehr langen Wellen (über 30 m) ist die Kraft klein und teils leicht negativ (−38 N bei 36 m und 1 m Höhe, −155 N bei 2 m).
- Für Wellen über 0,4 m Höhe gibt es keinen Vergleich mit einer gemessenen Yacht.
- Das Ruder in schwankender Anströmung ist nicht gegen Messungen geprüft.

Früher geprüft und verworfen: die Kräfte senkrecht zur örtlichen Wasseroberfläche statt zur Bootsachse wirken zu lassen.

### Annahmen in M7

- Strahlung und Beugung am aufrechten, tief schwimmenden Rumpf, Fahrt nach Streifentheorie. Krängung geht nur in die Druckintegration ein.
- Flaches Wasser ändert Wellen und Druck, nicht aber Strahlung und Beugung (Zuordnung über die Wellenlänge).
- Filterzeit 5 s, Ausblendung über 4,2 rad/s, cos²-Streuung und Übergang der Oberfläche (0,2 m Höhe je Sekunde)
  sind Setzungen.
- Steuermann ist der einfache Autopilot aus M3, die Schoten folgen dem Wind mit 60 s Verzug, die Großschot fliegt, wenn das Ruder nicht mehr hält.
- Die Walze eines Brechers ändert die Welle nicht, sie stößt nur. Kein Wasser an Deck.

## Reffen, Rollen und Code 0

Prüfungen in `sail_set.rs`: Flächen einzeln änderbar, eingerollte Segel ohne Last,
Spiegelsymmetrie, induzierter Widerstand aller drei Segel gegen die Trefftz-Ebene,
Krängung sinkt beim Reffen. Ohne Reff und Code 0 bleiben die Berichte M1 bis M4 gleich.

**Fahrt in kn und Krängung der Obrigado, je schnellster Trimm** (`sailsim trim-code0`,
Hydrodynamik der Stufe A, glattes Wasser):

| TWS | TWA | Fock | Code 0, Fock eingerollt | Code 0 und Fock |
|---|---|---|---|---|
| 6 | 50 | 5,02 / 9° | 4,80 / 9° | 5,02 / 10° |
| 6 | 60 | 5,43 / 9° | 5,40 / 11° | 5,77 / 14° |
| 6 | 75 | 5,74 / 8° | 5,95 / 12° | 6,23 / 14° |
| 6 | 90 | 5,77 / 6° | 6,16 / 11° | 6,39 / 11° |
| 6 | 110 | 5,42 / 3° | 6,07 / 6° | 6,25 / 7° |
| 6 | 135 | 4,35 / 1° | 5,05 / 2° | 5,27 / 3° |
| 10 | 50 | 6,46 / 23° | 6,19 / 23° | 6,40 / 26° |
| 10 | 60 | 6,70 / 22° | 6,60 / 25° | 6,72 / 30° |
| 10 | 75 | 6,92 / 18° | 6,93 / 26° | 7,03 / 29° |
| 10 | 90 | 6,97 / 12° | 7,13 / 23° | 7,22 / 24° |
| 10 | 110 | 6,86 / 6° | 7,20 / 13° | 7,28 / 16° |
| 10 | 135 | 6,20 / 1° | 6,71 / 4° | 6,86 / 5° |
| 14 | 50 | 6,84 / 30° | 6,59 / 26° | 6,70 / 36° |
| 14 | 60 | 7,04 / 30° | 6,93 / 30° | 6,98 / 33° |
| 14 | 75 | 7,33 / 28° | 7,26 / 30° | 7,38 / 30° |
| 14 | 90 | 7,56 / 20° | 7,60 / 30° | 7,69 / 29° |
| 14 | 110 | 7,51 / 8° | 7,97 / 20° | 8,06 / 21° |
| 14 | 135 | 7,02 / -1° | 7,51 / 5° | 7,70 / 7° |

Es gibt für das Boot keine Messung und kein Zertifikat mit Code 0. Die Tabelle ist also
**nicht validiert**, nur in sich verglichen. Offen und geschätzt sind:

- Hals, Kopf und Unterliek des Code 0. Nur die 72 m² stehen in den Stammdaten.
- Die Lage der Reffreihen (je 12 % des Vorlieks).
- „Code 0 und Fock“ ist fast überall schneller. Das Modell kennt aber keine Abdeckung durch
  abgelöste Strömung, der Vorteil ist deshalb eher eine Obergrenze.
- Nicht enthalten sind der Windwiderstand der Rollen und das schlechtere Profil einer
  teilweise gerollten Fock.

**Zwei Testfälle wurden während der Entwicklung geändert, keine Toleranz:**

- Der Vergleich der Krängung läuft bei 16 statt 20 kn. Bei 20 kn und vollem Tuch verliert das
  Ruder den Halt (3,3 kn Fahrt), ein Vergleich der Krängung sagt dort nichts aus.
- Der Vergleich Fock gegen Code 0 (6 kn, 80°) lief mit offenen Schoten und fiel durch. Mit dicht
  geholten Schoten ist der Code 0 schneller. Die verlangte Differenz sank von 5 auf 2 %; die
  5 % waren eine Erwartung ohne Quelle.

**Modelländerung:** Fock und Code 0 mit je einem Wirbel über die Sehne konvergierten nicht.
Zwischen Code 0 und den anderen Segeln sind es jetzt zwei Wirbel (`CHORDWISE`).

## Strömung

Geprüft: Wind und Strom um denselben Vektor verschoben geben dieselbe Fahrt durchs Wasser. SOG und KüG im Browser stimmen
mit dem Stromdreieck überein. Der Übergang nach einer Änderung (0,05 m/s je Sekunde) ist gesetzt.

## Polaren für Routing

**Geprüft**

- Ohne Code 0 und Seegang ist die Tabelle gleich der Polare aus M6: auf 0,1 % an gemeinsamen Punkten, auf 0,6 % dazwischen.
- Ein fliegendes Segel mit Form und Beiwerten der Fock gibt exakt die Kräfte der Fock.
- Der Zusatzwiderstand bei 5 kn und 12 m Welle von vorn ist gleich dem Wert im M7-Bericht.
- Mehr Welle von vorn macht nie schneller.

**Dämpfung bei kurzen Wellen.** Die Abschnittstabelle aus M7 endet bei 4,2 1/s, gegenan reichen die Begegnungsfrequenzen
bis etwa 9 1/s. Den letzten Wert festzuhalten überschätzte die Dämpfung dort dreifach. `obrigado_sections_high.csv` ergänzt
5 bis 10 1/s. Der Deckel gegen irreguläre Frequenzen ist dort feiner; ein viermal feineres Netz ändert die Summe um höchstens 1,5 %.

**Zusatzwiderstand ist unsicher.** Bei 16 kn, 45°, Hs 1 m und 4 s, 1. Reff:

| Quelle | Fahrt gegen glattes Wasser |
|---|--:|
| Zeitsimulation M7 | −20 % |
| Polare, `waveDrag` 0,5 | −11 % |
| Polare, `waveDrag` 1 (Standard) | −23 % |

Beide rechnen mit eigenen Wellen am Rumpf, tiefem Eintauchen und fester Schot, siehe M7. Bei höheren Wellen und wenig Wind bremst die
Polare stärker als die Zeitsimulation: 16 kn und 1,5 m −30 gegen −16 %, 10 kn und 1 m −65 gegen −41 %. In der Tabelle fehlen
Reflexion an kurzen Wellen und Schläge. Der Ansatz wächst mit Hs² und überschätzt steile Wellen.

**Schwankung kostet nur (Setzung).** Im Mittel der Segelkraft steckt auch die Energie der Schwankung. Ungebremst fuhr das Boot
bei 3 kn Wind in 3 m Welle 5,7 statt 2,5 kn, und bei viel Wind trug es mehr Tuch als in ruhiger Luft. Darum gilt je Stufe
höchstens die Fahrt und mindestens die Krängung der ruhigeren. In glattem Wasser kosten Böen und langsamer Trimm 0 bis 0,1 kn.
Entscheiden kann das nur ein Logbuch mit Seegang. Kalibriert ist nichts.

**Doppelt gezählt:** ORC-Zertifikate enthalten schon einen Zuschlag für Seegang. Das Modell für glattes Wasser traf sie in M6
im Mittel auf 1,2 %, ist also eher etwas zu langsam für wirklich glattes Wasser.

**Annahmen**

- Code 0: Maße geschätzt, quadratischer Widerstand wie bei der Fock, Druckpunkt im Flächenschwerpunkt.
- Grenzen der Segelwahl: 25° Krängung (Setzung), Code 0 bis 16 kn AWS und bei 45 bis 110° AWA (UK Sailmakers).
- Über 20 kn sind Beiwerte und Restwiderstand extrapoliert. Ab 25 kn hält hoch am Wind kein Segel die 25° ein; die
  Crew würde dort offener trimmen als `flat` 0,53 zulässt.
- Kein Surfen, kein Zusatzwiderstand bei Wellen ab 90°.

## Bewegung im Seegang für den Törnplaner

`sailsim motion` fährt die Obrigado 360-mal drei Minuten durch JONSWAP-Seegang (18 min Rechenzeit auf vier Kernen) und
schreibt `polars/obrigado_motion.json`: Rollen, Stampfen und Senkrechtbeschleunigung im Cockpit als Effektivwerte je
Wellenhöhe, Periode und Richtung, Mittel aus drei Seegängen. Der Törnplaner macht daraus seine Skala.

**Setzungen:** 16 kn Wind für alle Wellen, je Richtung ein Windwinkel, eine Segelstellung. Cockpit 0,3 Wasserlinienlängen
hinter der Mitte. Wellen steiler als Hs/Lp = 0,06 sind mit dieser Steilheit gerechnet und mit der Höhe hochgerechnet.

**Trimm:** Schoten mit 60 s Verzug, Großschot in der Hand.

**Grenzen:** Eine der 360 Fahrten kenterte (bricht über 80° Lage ab) und fehlt im Mittel. Ab 2 m kurzer Welle streuen die
Rollwerte zwischen Nachbarn um einige Grad. Für die Skala macht das nichts aus, dort gilt ohnehin die Stufe vor dem No-Go. Die
Bewegungen sind gegen Capytaine geprüft (M7), nicht gegen Messungen an Bord.

## Fahrt unter Maschine

Für Motorabschnitte des Törnplaners wirkt ein Schub in Fahrtrichtung; ein Regler gibt so viel Gas, dass die geplante
Fahrt durchs Wasser steht. Ohne Segel bleiben Rumpfwiderstand und Windwiderstand des Rumpfs. Die Obrigado braucht so für
5,5 kn bei 10 kn Wind rund 560 bis 750 N Schub, je nach Windrichtung und bis 0,5 m Welle.

**Setzungen:** Schub höchstens 2800 N (20 kW, 40 % Wirkungsgrad), Reglerwerte, Angriffspunkt im Bootsnullpunkt wie bei
den Widerständen. Die 2800 N sind keine Angabe zur eingebauten Maschine.

**Fehlt:** Windwiderstand von Mast, Rigg und aufgerolltem Tuch, Propellerstrahl am Ruder, Radeffekt, Kennlinie von
Maschine und Propeller. Der nötige Schub ist gegenan also eher zu klein, und ob die echte Maschine die Fahrt hält, sagt
das Modell nicht. Polaren und Segelbetrieb sind unverändert.

## Anzeige

Das sichtbare Modell der Obrigado ist **nicht** der gerechnete Rumpf. Kräfte und Bewegungen
kommen vom vereinfachten Rechenmodell, „Rechenmodell zeigen“ blendet es ein. Auch Gischt,
Schaum und Kräuselung sind nur Anzeige und wirken nicht auf das Boot. Die großen
Wellen sind dieselben wie in der Rechnung. Kiellinie und Lage des sichtbaren Rumpfs folgen dem Riss; er saß bis dahin
8 cm zu weit achtern.

## Befunde zur Referenz

Bewusst **nicht** korrigiert, sonst wäre es kein Vergleich mit gleicher Physik.

1. **Crew-Moment ohne g.** `Yacht._get_RmC` rechnet Hebel × Masse (kg·m) und
   addiert das zu N·m. Bei 20° Krängung ergibt das 3,9 kN·m statt 38 kN·m; die
   Hydrostatik liefert 46,5 kN·m. Die Crew wirkt also nur zu etwa einem Zehntel.
   Zugleich sind Masse (882 + 277 kg) und Hebel (3,56 m bei 2,1 m halber Breite)
   sehr hoch angesetzt. Nur g zu ergänzen wäre deshalb auch falsch.
   **Für die Obrigado nicht übernehmen.**
2. **Punkte bei genau 30° Krängung.** Ursache ist nicht der Widerstandszuschlag:
   er beginnt mit 0,0004·(φ−30)² glatt (bei 31° erst 0,04 %). Den Knick macht die
   **linear interpolierte GZ-Kurve** mit Stützstelle bei 30°. Mit einem glatten
   Spline durch dieselben Punkte verlassen alle fünf Optima die 30°
   (28,4° bis 31,0°).
3. **Ein Nebenoptimum.** Bei TWS 20 / TWA 40 findet die Referenz 8,127 kn; mit
   40 Startwerten ergeben sich 8,150 kn (`flat` 0,53, `RED` 0,976). Für M1
   unerheblich, weil `flat` und `RED` vorgegeben sind. Die übrigen 23 Punkte
   bestätigten sich mit 12 bis 40 Startwerten.
4. **Kiel- und Rudervolumen** (`0.666·Sehne·1.2·Spannweite`) ist dimensionsmäßig
   eine Fläche. Es geht in den Restwiderstand des Kiels ein.
5. Die Referenz rechnet mit 0,5144 m/s je Knoten statt 0,51444. Der Vergleich
   verwendet denselben Wert.

## Hinweise für die nächsten Stufen

- Das Munk-Moment wirkt ab M3 nur um die Hochachse und nur mit der Zusatzmasse des
  Rumpfs. Der Rollanteil (früher bis 0,7° Krängung) entfällt: bei waagerechter Fahrt
  hebt ihn die Spiegelung an der Oberfläche auf.
- Die Zeitreihe ändert sich zwischen 10 ms und 0,6 ms Schritt nicht sichtbar.
  10 ms reichen auch mit Streifen: Wende mit 5 ms gleich auf 0,2 %.
- Mit vollem Tuch bei 20 kn hoch am Wind bleibt das Boot überpowert quer liegen.
  Das liegt außerhalb des Gültigkeitsbereichs, nicht außerhalb des Codes.
