# Validierung

Zahlen für alle Punkte: [m1_bericht.md](m1_bericht.md). Ein VPP ist ein Modell,
keine Messung. M1 zeigt, dass Kern und Formeln richtig **umgesetzt** sind, nicht
dass sie die Wirklichkeit treffen.

## Kalibrierfaktoren

Keine.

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

- Das Munk-Moment im Rollen (Drift bei Krängung) verschiebt das Gleichgewicht um
  bis zu 0,7°. In M3 (Grenze 2°) einschalten und einrechnen.
- Die Zeitreihe ändert sich zwischen 10 ms und 0,6 ms Schritt nicht sichtbar. Für M1
  reichen 10 ms; mit Streifen und Zirkulation in M3 neu prüfen.
- Mit vollem Tuch bei 20 kn hoch am Wind bleibt das Boot überpowert quer liegen.
  Das liegt außerhalb des Gültigkeitsbereichs, nicht außerhalb des Codes.
