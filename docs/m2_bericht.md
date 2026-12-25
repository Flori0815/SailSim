# M2: Rumpfnetz der YD-41

Erzeugt mit `cargo run --release -p sim-cli -- report-m2 docs/m2_bericht.md`. Nicht von Hand ändern.

**Kriterium M2 (GZ bis 30° auf 5 %): NICHT erfüllt.** Erläuterung in [validierung.md](validierung.md).

## Form und Schwimmlage

| Größe | Wert |
|---|--:|
| Dreiecke mit Kiel und Ruder | 1652 |
| Exponent Spant / Wasserlinie / Tiefgang | 2.36 / 2.31 / 1.34 |
| Fehler Auftrieb gegen Gewicht | 1e-9 |
| Absenkung gegen Konstruktionswasserlinie | 3.0 mm |
| Trimm in Ruhe | 0.000° |
| Schwerpunkt unter der Wasserlinie (aus GM) | -0.035 m |
| GM | 2.303 m |

## Hebelarm

| Krängung ° | GZ Netz m | GZ Vorgabe m | Δ % | ok |
|--:|--:|--:|--:|:-:|
| 10 | 0.381 | 0.400 | -4.8 | ja |
| 20 | 0.630 | 0.730 | -13.8 | **nein** |
| 30 | 0.775 | 0.960 | -19.3 | **nein** |
| 40 | 0.877 | 1.100 | -20.2 | – |

## Empfindlichkeit gegen unbekannte Größen

Jeweils nur die genannten Werte geändert, GZ in m und Abweichung von der Vorgabe. Keine dieser Varianten wird verwendet.

| Variante | 10° | 20° | 30° | alle ≤ 5 % |
|---|--:|--:|--:|:-:|
| Grundannahme | 0.381 (-5 %) | 0.630 (-14 %) | 0.775 (-19 %) | nein |
| GM 2,40 statt 2,303 m | 0.398 (-1 %) | 0.663 (-9 %) | 0.823 (-14 %) | nein |
| benetzte Fläche 27,0 statt 28,2 m² | 0.389 (-3 %) | 0.672 (-8 %) | 0.862 (-10 %) | nein |
| benetzte Fläche 30,0 m² | 0.364 (-9 %) | 0.555 (-24 %) | 0.632 (-34 %) | nein |
| Hauptspantfläche 1,10 statt 1,051 m² | 0.391 (-2 %) | 0.654 (-10 %) | 0.804 (-16 %) | nein |
| BOA 3,7 statt 4,2 m | 0.373 (-7 %) | 0.604 (-17 %) | 0.726 (-24 %) | nein |
| Spiegel 3,2 m breit | 0.383 (-4 %) | 0.637 (-13 %) | 0.787 (-18 %) | nein |
| LCB 0,4 m achterlicher | 0.381 (-5 %) | 0.629 (-14 %) | 0.774 (-19 %) | nein |
| Überwasserspant bauchig, Exponent 2 | 0.394 (-2 %) | 0.670 (-8 %) | 0.840 (-13 %) | nein |
| Überwasserspant bauchig, Exponent 3 | 0.404 (+1 %) | 0.701 (-4 %) | 0.880 (-8 %) | nein |
| Exponent 2 und GM 2,40 | 0.411 (+3 %) | 0.703 (-4 %) | 0.888 (-7 %) | nein |
| Exponent 2 und benetzte Fläche 27,0 | 0.400 (+0 %) | 0.711 (-3 %) | 0.925 (-4 %) | ja |
| Exponent 3 und benetzte Fläche 30,0 | 0.390 (-2 %) | 0.630 (-14 %) | 0.742 (-23 %) | nein |

## Polare mit Rumpfnetz

Zur Einordnung, kein Kriterium. `flat` und `RED` aus der Referenz, also nicht für die geringere Stabilität neu getrimmt. Tauchen und Stampfen frei, Gieren gesperrt. Zeitschritt 10 ms.

| TWS | TWA | Fahrt kn | Δ zur Referenz % | Krängung ° | Δ ° | Trimm ° | Absenkung mm |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 6 | 40 | 5.16 | +0.0 | 7.1 | +0.1 | -0.12 | -2 |
| 6 | 52 | 6.24 | +0.0 | 8.9 | +0.3 | -0.19 | -5 |
| 6 | 75 | 6.83 | -0.0 | 7.0 | +0.1 | -0.23 | -2 |
| 6 | 90 | 6.70 | -0.0 | 5.5 | +0.0 | -0.21 | 1 |
| 6 | 110 | 5.97 | -0.0 | 3.3 | -0.0 | -0.15 | 2 |
| 6 | 135 | 4.21 | -0.0 | 0.8 | -0.0 | -0.06 | 3 |
| 10 | 40 | 7.01 | -4.2 | 30.9 | +8.8 | -0.39 | -184 |
| 10 | 52 | 7.64 | -2.9 | 31.7 | +10.2 | -0.55 | -195 |
| 10 | 75 | 8.12 | -0.5 | 20.3 | +3.6 | -0.66 | -69 |
| 10 | 90 | 8.10 | -0.1 | 12.5 | +1.0 | -0.55 | -19 |
| 10 | 110 | 7.73 | -0.0 | 5.7 | +0.0 | -0.36 | 0 |
| 10 | 135 | 6.42 | -0.0 | 2.2 | -0.0 | -0.17 | 3 |
| 14 | 40 | 7.22 | -8.0 | 42.6 | +14.7 | -0.44 | -363 |
| 14 | 52 | 7.65 | -7.8 | 47.8 | +17.8 | -0.57 | -458 |
| 14 | 75 | 8.39 | -5.7 | 40.6 | +12.6 | -0.98 | -330 |
| 14 | 90 | 8.82 | -2.2 | 26.9 | +7.1 | -1.11 | -138 |
| 14 | 110 | 8.55 | -0.1 | 9.4 | +0.5 | -0.69 | -8 |
| 14 | 135 | 7.74 | -0.0 | 4.0 | -0.0 | -0.36 | 2 |
| 20 | 40 | 7.37 | -9.4 | 47.8 | +17.8 | -0.45 | -456 |
| 20 | 52 | 8.00 | -8.0 | 47.5 | +17.5 | -0.68 | -452 |
| 20 | 75 | 8.78 | -8.1 | 42.6 | +12.6 | -1.11 | -365 |
| 20 | 90 | 9.24 | -8.7 | 40.5 | +10.5 | -1.42 | -330 |
| 20 | 110 | 9.88 | -2.5 | 23.2 | +4.9 | -1.56 | -101 |
| 20 | 135 | 9.01 | -0.0 | 7.7 | +0.3 | -0.85 | -5 |
