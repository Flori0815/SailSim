# M3: Sechs Freiheitsgrade, Kiel und Ruder als Streifen, YD-41

Erzeugt mit `cargo run --release -p sim-cli -- report-m3 docs/m3_bericht.md`. Nicht von Hand ändern.

**Kriterium M3 (Fahrt 3 %, Krängung 2°): NICHT an allen Punkten erfüllt.** 19 von 24 Punkten mit freiem Gieren, 23 von 24 ohne Giergleichgewicht wie in der Referenz. Erläuterung in [validierung.md](validierung.md).

## Polare

`flat` und `RED` aus der Referenz, Stabilität auf deren GZ-Kurve gehoben, Start mit deren Fahrt. Ruder positiv = dreht nach Luv, das Boot ist also leegierig. Gieren gesperrt heißt Ruder mittschiffs.

| TWS | TWA | gesperrt: Fahrt Δ % | Krängung Δ ° | ok | frei: Fahrt Δ % | Krängung Δ ° | Ruder ° | Abdrift ° | Ref. ° | ok |
|--:|--:|--:|--:|:-:|--:|--:|--:|--:|--:|:-:|
| 6 | 40 | -0.54 | -0.17 | ja | -6.24 | -0.49 | 5.0 | 4.03 | 3.04 | **nein** |
| 6 | 52 | -1.49 | -0.36 | ja | -3.84 | -0.56 | 3.4 | 2.97 | 2.33 | **nein** |
| 6 | 75 | -1.38 | -0.25 | ja | -2.23 | -0.28 | 2.1 | 1.99 | 1.64 | ja |
| 6 | 90 | -1.36 | -0.15 | ja | -1.90 | -0.15 | 1.7 | 1.58 | 1.33 | ja |
| 6 | 110 | -1.93 | -0.13 | ja | -2.29 | -0.13 | 1.2 | 1.05 | 0.90 | ja |
| 6 | 135 | -2.50 | -0.03 | ja | -2.59 | -0.02 | 0.6 | 0.50 | 0.41 | ja |
| 10 | 40 | -3.15 | -1.82 | **nein** | -5.27 | -2.31 | 3.9 | 4.47 | 2.79 | **nein** |
| 10 | 52 | -1.49 | -1.27 | ja | -2.00 | -1.36 | 2.0 | 3.45 | 2.35 | ja |
| 10 | 75 | -0.62 | -0.43 | ja | -0.73 | -0.42 | 0.9 | 2.46 | 1.90 | ja |
| 10 | 90 | -0.41 | -0.32 | ja | -0.51 | -0.29 | 1.0 | 1.89 | 1.59 | ja |
| 10 | 110 | -0.54 | -0.10 | ja | -0.63 | -0.09 | 0.9 | 1.15 | 1.01 | ja |
| 10 | 135 | -1.23 | -0.05 | ja | -1.28 | -0.03 | 0.6 | 0.54 | 0.47 | ja |
| 14 | 40 | -2.53 | -1.76 | ja | -3.28 | -1.96 | 2.9 | 4.64 | 2.84 | **nein** |
| 14 | 52 | -1.52 | -1.37 | ja | -1.44 | -1.36 | -0.7 | 3.87 | 2.52 | ja |
| 14 | 75 | -1.16 | -0.90 | ja | -0.89 | -0.92 | -4.1 | 2.75 | 1.97 | ja |
| 14 | 90 | -0.76 | -0.41 | ja | -0.60 | -0.44 | -1.7 | 2.10 | 1.67 | ja |
| 14 | 110 | -0.36 | -0.17 | ja | -0.39 | -0.16 | 0.3 | 1.31 | 1.18 | ja |
| 14 | 135 | -0.46 | -0.04 | ja | -0.48 | -0.03 | 0.5 | 0.67 | 0.61 | ja |
| 20 | 40 | -1.94 | -1.59 | ja | -2.32 | -1.66 | 2.2 | 4.88 | 2.99 | ja |
| 20 | 52 | -1.71 | -1.31 | ja | -1.56 | -1.29 | -1.2 | 3.91 | 2.53 | ja |
| 20 | 75 | -1.45 | -0.93 | ja | -1.20 | -1.00 | -6.3 | 2.75 | 1.92 | ja |
| 20 | 90 | -1.44 | -0.76 | ja | kein Gleichgewicht | – | – | – | 1.56 | **nein** |
| 20 | 110 | -0.80 | -0.08 | ja | -0.63 | -0.21 | -3.8 | 1.35 | 1.20 | ja |
| 20 | 135 | -0.30 | -0.07 | ja | -0.30 | -0.08 | -0.1 | 0.94 | 0.91 | ja |

## Empfindlichkeit gegen den Segeldruckpunkt

`sail_x` ist unbekannt, Grundannahme 1,41 m vor O. Fahrt Δ % / Krängung Δ ° / Ruder °; fett = verfehlt.

| sail_x m | 6/40 | 6/52 | 10/40 | 14/40 | 20/75 | 20/90 |
|--:|:-:|:-:|:-:|:-:|:-:|:-:|
| 1.41 | **-6.2 / -0.5 / 5.0** | **-3.8 / -0.6 / 3.4** | **-5.3 / -2.3 / 3.9** | **-3.3 / -2.0 / 2.9** | -1.2 / -1.0 / -6.3 | **kein Gleichgewicht** |
| 1 | **-3.5 / -0.3 / 3.2** | -2.8 / -0.5 / 2.1 | **-4.0 / -2.0 / 1.8** | -2.5 / -1.7 / 0.2 | -1.3 / -1.1 / -8.6 | **kein Gleichgewicht** |
| 0.6 | -1.8 / -0.2 / 1.6 | -2.0 / -0.4 / 0.9 | **-3.1 / -1.8 / -0.1** | -2.1 / -1.6 / -2.5 | -1.6 / -1.2 / -10.8 | **kein Gleichgewicht** |
| 0.2 | -0.6 / -0.2 / 0.1 | -1.3 / -0.3 / -0.3 | -2.4 / -1.6 / -2.0 | -1.9 / -1.6 / -5.1 | **kein Gleichgewicht** | **kein Gleichgewicht** |

## Rollabklingen

Ohne Wind aus 10° losgelassen, Stabilität des Rumpfnetzes. Umkehrpunkte in Grad.

| Anfangsfahrt m/s | halbe Perioden s | Umkehrpunkte |
|--:|---|---|
| 0 | 1.13, 1.12, 1.11, 1.12, 1.11 | 10.00 → -7.54 → 6.06 → -5.06 → 4.34 → -3.79 |
| 1 | 1.14, 1.11, 1.11, 1.10, 1.11 | 10.00 → -6.46 → 4.41 → -2.96 → 1.87 → -1.08 |
| 2 | 1.17, 1.18, 1.20, 1.20, 1.10 | 10.00 → -3.72 → 0.64 → -0.16 → 0.08 → -0.04 |
| 3 | 1.35, 2.24, 1.22, 1.07, 1.18 | 10.00 → -1.14 → 0.11 → -0.02 → 0.05 → -0.02 |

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
| 2 | 6.86 | 13 | 33 | -20.7 | 11.0 |
| 4 | 4.84 | 44 | 35 | -20.3 | 15.3 |
| 6 | 3.94 | 73 | 15 | -4.1 | 12.9 |
| 8 | 4.26 | 97 | -15 | 9.9 | 10.6 |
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
| Segel | 587 | 2088 | 16754 | 3013 |
| Windwiderstand Rumpf | -67 | 27 | 215 | 31 |
| Reibung Rumpf | -220 | 0 | 0 | 0 |
| Restwiderstand | -70 | 0 | 0 | 0 |
| Induzierter Widerstand | -125 | 0 | 0 | 0 |
| Seitenkraft | 0 | -889 | 179 | 0 |
| Hydrostatik | 0 | 0 | -16811 | -316 |
| Gewicht | 0 | 0 | 256 | -56 |
| Wellendämpfung | 0 | 0 | 0 | 0 |
| Stabilitätsverlust Fahrt | 0 | 0 | 1562 | 0 |
| Crew | 0 | 0 | -3744 | 0 |
| Munk-Moment Rumpf | 0 | 0 | -1 | -617 |
| Kiel (Streifen) | -99 | -1570 | 1957 | -358 |
| Ruder (Streifen) | -6 | 345 | -198 | -1697 |
| GZ-Korrektur auf Vorgabe | 0 | 0 | -167 | 0 |
| **Summe** | 0 | 0 | 0 | 0 |
