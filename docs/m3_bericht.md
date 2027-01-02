# M3: Sechs Freiheitsgrade, Kiel und Ruder als Streifen, YD-41

Erzeugt mit `cargo run --release -p sim-cli -- report-m3 docs/m3_bericht.md`. Nicht von Hand ändern.

**Kriterium M3 (Fahrt 3 %, Krängung 2°): NICHT an allen Punkten erfüllt.** 19 von 24 Punkten mit freiem Gieren, 23 von 24 ohne Giergleichgewicht wie in der Referenz. Erläuterung in [validierung.md](validierung.md).

## Polare

`flat` und `RED` aus der Referenz, Stabilität auf deren GZ-Kurve gehoben, Start mit deren Fahrt. Ruder positiv = dreht nach Luv, das Boot ist also leegierig. Gieren gesperrt heißt Ruder mittschiffs.

| TWS | TWA | gesperrt: Fahrt Δ % | Krängung Δ ° | ok | frei: Fahrt Δ % | Krängung Δ ° | Ruder ° | Abdrift ° | Ref. ° | ok |
|--:|--:|--:|--:|:-:|--:|--:|--:|--:|--:|:-:|
| 6 | 40 | -0.57 | -0.15 | ja | -6.35 | -0.47 | 5.1 | 4.05 | 3.04 | **nein** |
| 6 | 52 | -1.51 | -0.33 | ja | -3.88 | -0.53 | 3.4 | 2.98 | 2.33 | **nein** |
| 6 | 75 | -1.40 | -0.20 | ja | -2.25 | -0.23 | 2.1 | 1.99 | 1.64 | ja |
| 6 | 90 | -1.38 | -0.10 | ja | -1.92 | -0.10 | 1.7 | 1.58 | 1.33 | ja |
| 6 | 110 | -1.95 | -0.09 | ja | -2.31 | -0.09 | 1.2 | 1.06 | 0.90 | ja |
| 6 | 135 | -2.51 | -0.02 | ja | -2.61 | -0.01 | 0.6 | 0.50 | 0.41 | ja |
| 10 | 40 | -3.12 | -1.84 | **nein** | -5.28 | -2.33 | 3.8 | 4.47 | 2.79 | **nein** |
| 10 | 52 | -1.41 | -1.33 | ja | -1.91 | -1.41 | 1.9 | 3.38 | 2.35 | ja |
| 10 | 75 | -0.56 | -0.57 | ja | -0.66 | -0.56 | 0.8 | 2.36 | 1.90 | ja |
| 10 | 90 | -0.39 | -0.43 | ja | -0.47 | -0.40 | 0.9 | 1.84 | 1.59 | ja |
| 10 | 110 | -0.55 | -0.04 | ja | -0.64 | -0.02 | 0.9 | 1.13 | 1.01 | ja |
| 10 | 135 | -1.26 | -0.00 | ja | -1.31 | +0.01 | 0.6 | 0.54 | 0.47 | ja |
| 14 | 40 | -2.29 | -1.83 | ja | -3.13 | -2.02 | 2.6 | 4.57 | 2.84 | **nein** |
| 14 | 52 | -1.29 | -1.45 | ja | -1.21 | -1.44 | -0.5 | 3.67 | 2.52 | ja |
| 14 | 75 | -0.81 | -1.12 | ja | -0.47 | -1.16 | -2.9 | 2.43 | 1.97 | ja |
| 14 | 90 | -0.58 | -0.65 | ja | -0.42 | -0.69 | -1.4 | 1.87 | 1.67 | ja |
| 14 | 110 | -0.36 | -0.21 | ja | -0.37 | -0.20 | 0.2 | 1.23 | 1.18 | ja |
| 14 | 135 | -0.49 | +0.03 | ja | -0.51 | +0.04 | 0.4 | 0.65 | 0.61 | ja |
| 20 | 40 | -1.70 | -1.67 | ja | -2.09 | -1.72 | 2.0 | 4.72 | 2.99 | ja |
| 20 | 52 | -1.32 | -1.41 | ja | -1.18 | -1.41 | -0.9 | 3.61 | 2.53 | ja |
| 20 | 75 | -0.87 | -1.12 | ja | -0.40 | -1.20 | -4.4 | 2.28 | 1.92 | ja |
| 20 | 90 | -0.59 | -1.00 | ja | kein Gleichgewicht | – | – | – | 1.56 | **nein** |
| 20 | 110 | -0.40 | -0.64 | ja | -0.16 | -0.79 | -2.7 | 1.03 | 1.20 | ja |
| 20 | 135 | -0.34 | -0.08 | ja | -0.33 | -0.09 | -0.2 | 0.86 | 0.91 | ja |

## Empfindlichkeit gegen den Segeldruckpunkt

`sail_x` ist unbekannt, Grundannahme 1,41 m vor O. Fahrt Δ % / Krängung Δ ° / Ruder °; fett = verfehlt.

| sail_x m | 6/40 | 6/52 | 10/40 | 14/40 | 20/75 | 20/90 |
|--:|:-:|:-:|:-:|:-:|:-:|:-:|
| 1.41 | **-6.3 / -0.5 / 5.1** | **-3.9 / -0.5 / 3.4** | **-5.3 / -2.3 / 3.8** | **-3.1 / -2.0 / 2.6** | -0.4 / -1.2 / -4.4 | **kein Gleichgewicht** |
| 1 | **-3.6 / -0.3 / 3.3** | -2.8 / -0.4 / 2.1 | **-4.0 / -2.0 / 1.8** | -2.4 / -1.8 / 0.4 | -0.3 / -1.3 / -5.9 | **kein Gleichgewicht** |
| 0.6 | -1.9 / -0.2 / 1.6 | -2.0 / -0.4 / 0.9 | **-3.1 / -1.8 / -0.1** | -1.8 / -1.7 / -1.7 | **kein Gleichgewicht** | **kein Gleichgewicht** |
| 0.2 | -0.6 / -0.1 / 0.1 | -1.4 / -0.3 / -0.3 | -2.4 / -1.6 / -1.9 | -1.4 / -1.7 / -3.8 | **kein Gleichgewicht** | **kein Gleichgewicht** |

## Rollabklingen

Ohne Wind aus 10° losgelassen, Stabilität des Rumpfnetzes. Umkehrpunkte in Grad.

| Anfangsfahrt m/s | halbe Perioden s | Umkehrpunkte |
|--:|---|---|
| 0 | 1.13, 1.12, 1.11, 1.12, 1.11 | 10.00 → -7.54 → 6.06 → -5.06 → 4.34 → -3.79 |
| 1 | 1.14, 1.11, 1.11, 1.11, 1.12 | 10.00 → -6.44 → 4.40 → -2.95 → 1.86 → -1.07 |
| 2 | 1.17, 1.20, 1.20, 1.21, 1.10 | 10.00 → -3.66 → 0.61 → -0.15 → 0.08 → -0.04 |
| 3 | 1.39, 2.25, 1.22, 1.07, 1.19 | 10.00 → -1.04 → 0.11 → -0.02 → 0.05 → -0.02 |

## Drehkreis

Ohne Wind und Antrieb, Anfangsfahrt 3 m/s, Werte nach 15 s.

| Ruder ° | Fahrt m/s | Drehrate °/s | Durchmesser / LüA | Abdrift ° |
|--:|--:|--:|--:|--:|
| 10 | 2.01 | 4.2 | 4.4 | 2.5 |
| 20 | 1.69 | 7.4 | 2.1 | 5.1 |
| 30 | 1.33 | 9.6 | 1.3 | 8.2 |

## Wende

TWS 10 kn, TWA 45°, `flat` 0,94; bei t = 0 springt der Sollkurs um 90°.

| t s | Fahrt kn | Kurs ° | Ruder ° | Rollwinkel ° | Drehrate °/s |
|--:|--:|--:|--:|--:|--:|
| 0 | 7.39 | 4 | 3 | -20.7 | -0.0 |
| 2 | 6.85 | 13 | 33 | -20.6 | 11.0 |
| 4 | 4.83 | 44 | 35 | -20.1 | 15.3 |
| 6 | 3.94 | 73 | 15 | -4.0 | 12.8 |
| 8 | 4.25 | 97 | -15 | 9.9 | 10.5 |
| 10 | 4.88 | 114 | -32 | 8.1 | 5.5 |
| 15 | 5.56 | 101 | -8 | 11.9 | -4.8 |
| 20 | 6.28 | 90 | -5 | 15.7 | -1.0 |
| 30 | 7.05 | 86 | -3 | 19.2 | -0.1 |
| 60 | 7.38 | 86 | -3 | 20.7 | 0.0 |
| 120 | 7.39 | 86 | -3 | 20.7 | 0.0 |

## Kraftbilanz am größten Fahrtverlust, TWS 6 kn, TWA 40°

Momente im Körpersystem um O. Das Ruder drückt nach Lee und muss vom Kiel mitgetragen werden.

| Komponente | längs N | nach Lee N | krängend N·m | abfallend N·m |
|---|---:|---:|---:|---:|
| Segel | 586 | 2085 | 16734 | 3010 |
| Windwiderstand Rumpf | -67 | 27 | 214 | 31 |
| Reibung Rumpf | -219 | 0 | 0 | 0 |
| Restwiderstand | -70 | 0 | 0 | 0 |
| Induzierter Widerstand | -125 | 0 | 0 | 0 |
| Seitenkraft | 0 | -890 | 179 | 0 |
| Hydrostatik | 0 | 0 | -17077 | -564 |
| Gewicht | 0 | 0 | 256 | -56 |
| Wellendämpfung | 0 | 0 | 0 | 0 |
| Lage und Stabilität in Fahrt | 0 | 0 | 1868 | 267 |
| Crew | 0 | 0 | -3758 | 0 |
| Munk-Moment Rumpf | 0 | 0 | -2 | -618 |
| Kiel (Streifen) | -99 | -1569 | 1956 | -357 |
| Ruder (Streifen) | -6 | 348 | -200 | -1712 |
| GZ-Korrektur auf Vorgabe | 0 | 0 | -171 | 0 |
| **Summe** | 0 | 0 | 0 | 0 |
