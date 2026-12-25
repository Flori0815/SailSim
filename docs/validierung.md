# Validierung

Zahlen: [m1_bericht.md](m1_bericht.md), [m2_bericht.md](m2_bericht.md) und
[m3_bericht.md](m3_bericht.md). Ein VPP ist ein Modell,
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

**10/40 verfehlt auch ohne Ruderdruck knapp** (−3,15 %). Die Abdrift ist dort 1° größer als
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
