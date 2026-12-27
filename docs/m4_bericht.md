# M4: Segelstreifen, YD-41

Erzeugt mit `sailsim trim-m4` (Trimm, `validation/m4_trim.csv`) und `sailsim report-m4 docs/m4_bericht.md`. Nicht von Hand ändern.

**Kriterium M4 (Fahrt 5 %, Krängung 3°): NICHT an allen Punkten erfüllt.** 5 von 24 Punkten mit sechs Freiheitsgraden, 10 mit gesperrtem Gieren, 9 stationär mit der Hydrodynamik der Referenz. Erläuterung in [validierung.md](validierung.md).

## Polare

Trimm je Punkt auf höchste Fahrt optimiert. „Stationär“ tauscht nur die Segel gegen die Referenz und ist der reinste Vergleich. Die 6-DOF-Spalten enthalten zusätzlich die Abweichungen aus M3. Ruder positiv = leegierig.

| TWS | TWA | stationär: Fahrt Δ % | Krängung Δ ° | ok | gesperrt: Fahrt Δ % | Krängung Δ ° | ok | frei: Fahrt Δ % | Krängung Δ ° | Ruder ° | ok |
|--:|--:|--:|--:|:-:|--:|--:|:-:|--:|--:|--:|:-:|
| 6 | 40 | +1.9 | +1.3 | ja | +0.4 | +1.1 | ja | -11.6 | -0.1 | 8.5 | **nein** |
| 6 | 52 | +2.5 | +2.0 | ja | +0.8 | +1.5 | ja | -3.4 | +0.9 | 5.4 | ja |
| 6 | 75 | +6.3 | +3.7 | **nein** | +5.0 | +3.3 | **nein** | +3.9 | +3.2 | 3.2 | **nein** |
| 6 | 90 | +9.8 | +2.5 | **nein** | +8.9 | +2.3 | **nein** | +8.1 | +2.3 | 2.4 | **nein** |
| 6 | 110 | +16.9 | +1.4 | **nein** | +15.6 | +1.2 | **nein** | +15.3 | +1.3 | 1.4 | **nein** |
| 6 | 135 | +26.3 | +0.2 | **nein** | +5.8 | -0.2 | **nein** | +5.8 | -0.2 | -0.0 | **nein** |
| 10 | 40 | -0.8 | +0.9 | ja | -3.7 | -1.1 | ja | -8.3 | -3.2 | 7.0 | **nein** |
| 10 | 52 | -0.1 | +3.4 | **nein** | -1.7 | +1.9 | ja | -2.8 | +1.0 | 4.2 | ja |
| 10 | 75 | +3.7 | +5.7 | **nein** | +2.9 | +5.1 | **nein** | +2.9 | +5.1 | -0.0 | **nein** |
| 10 | 90 | +7.1 | +5.8 | **nein** | +6.4 | +5.5 | **nein** | +6.4 | +5.5 | -0.3 | **nein** |
| 10 | 110 | +9.4 | +1.7 | **nein** | +9.0 | +1.5 | **nein** | +9.0 | +1.6 | 0.1 | **nein** |
| 10 | 135 | +18.2 | -0.5 | **nein** | +17.6 | -0.6 | **nein** | +17.6 | -0.6 | -0.6 | **nein** |
| 14 | 40 | -1.4 | +0.5 | ja | -3.7 | -1.7 | ja | -7.2 | -4.5 | 9.0 | **nein** |
| 14 | 52 | -0.6 | -0.4 | ja | -2.0 | -1.9 | ja | -2.9 | -2.9 | 5.4 | ja |
| 14 | 75 | +3.0 | +1.8 | ja | +1.6 | +1.0 | ja | +1.9 | +1.5 | -5.6 | ja |
| 14 | 90 | +8.5 | +7.2 | **nein** | +7.0 | +6.9 | **nein** | +7.2 | +7.1 | -9.1 | **nein** |
| 14 | 110 | +17.0 | +4.2 | **nein** | +15.8 | +3.9 | **nein** | +16.4 | +4.0 | -2.6 | **nein** |
| 14 | 135 | +11.8 | -3.1 | **nein** | +11.3 | -3.1 | **nein** | +11.3 | -3.3 | -1.7 | **nein** |
| 20 | 40 | -1.3 | -0.0 | ja | -3.3 | -2.5 | ja | -14.0 | -9.2 | 18.4 | **nein** |
| 20 | 52 | -0.5 | -0.0 | ja | -2.3 | -1.7 | ja | -4.8 | -3.7 | 10.3 | **nein** |
| 20 | 75 | +4.5 | -0.0 | ja | +2.7 | -0.8 | ja | +3.0 | -0.6 | -2.8 | ja |
| 20 | 90 | +9.3 | -0.0 | **nein** | +7.2 | -0.6 | **nein** | +5.4 | +0.6 | -19.3 | **nein** |
| 20 | 110 | +24.4 | +6.4 | **nein** | +21.8 | +6.8 | **nein** | kein Gleichgewicht | – | – | **nein** |
| 20 | 135 | +23.3 | -8.0 | **nein** | +22.0 | -8.0 | **nein** | +22.3 | -8.4 | -2.5 | **nein** |

## Trimm und Segelkräfte

Winkel in Grad, Groß / Fock. CL·A und CD·A in m² aus den Kräften im jeweiligen Optimum, Streifen gegen ORC mit `flat` und `RED` der Referenz bei derselben Anströmung.

| TWS | TWA | AWA | Schot | Twist | Wölbung % | RED | CL·A | ORC | CD·A | ORC | CL/CD | ORC |
|--:|--:|--:|:-:|:-:|:-:|--:|--:|--:|--:|--:|--:|--:|
| 6 | 40 | 21 | 0 / 8 | 7 / 14 | 12 / 12 | 2.00 | 136 | 132 | 14.7 | 14.2 | 9.3 | 9.3 |
| 6 | 52 | 24 | 0 / 10 | 14 / 17 | 12 / 12 | 2.00 | 149 | 139 | 18.5 | 16.6 | 8.1 | 8.3 |
| 6 | 75 | 32 | 0 / 15 | 26 / 20 | 14 / 16 | 2.00 | 175 | 138 | 29.5 | 20.4 | 5.9 | 6.8 |
| 6 | 90 | 38 | 3 / 20 | 30 / 19 | 14 / 16 | 2.00 | 179 | 139 | 32.4 | 25.3 | 5.5 | 5.5 |
| 6 | 110 | 48 | 13 / 26 | 30 / 21 | 14 / 16 | 2.00 | 178 | 137 | 33.1 | 34.6 | 5.4 | 4.0 |
| 6 | 135 | 74 | 41 / 46 | 30 / 24 | 14 / 16 | 1.99 | 167 | 109 | 30.6 | 49.2 | 5.5 | 2.2 |
| 10 | 40 | 21 | 2 / 8 | 11 / 16 | 12 / 12 | 2.00 | 120 | 128 | 10.9 | 13.3 | 11.0 | 9.7 |
| 10 | 52 | 27 | 5 / 10 | 14 / 21 | 12 / 12 | 2.00 | 132 | 131 | 14.1 | 15.1 | 9.4 | 8.7 |
| 10 | 75 | 38 | 7 / 20 | 26 / 21 | 12 / 12 | 2.00 | 165 | 139 | 25.3 | 25.5 | 6.5 | 5.4 |
| 10 | 90 | 47 | 11 / 26 | 30 / 19 | 14 / 16 | 2.00 | 182 | 138 | 33.9 | 34.0 | 5.4 | 4.0 |
| 10 | 110 | 60 | 25 / 37 | 30 / 20 | 14 / 16 | 2.00 | 178 | 125 | 32.9 | 42.2 | 5.4 | 3.0 |
| 10 | 135 | 84 | 51 / 56 | 30 / 22 | 14 / 16 | 2.00 | 168 | 97 | 29.9 | 55.8 | 5.6 | 1.7 |
| 14 | 40 | 23 | 5 / 8 | 13 / 16 | 4 / 12 | 2.00 | 90 | 101 | 6.9 | 9.1 | 13.1 | 11.0 |
| 14 | 52 | 29 | 8 / 11 | 18 / 22 | 4 / 12 | 2.00 | 102 | 111 | 9.5 | 12.3 | 10.8 | 9.1 |
| 14 | 75 | 42 | 15 / 22 | 25 / 24 | 7 / 12 | 2.00 | 135 | 132 | 17.3 | 25.6 | 7.8 | 5.1 |
| 14 | 90 | 51 | 18 / 30 | 30 / 23 | 12 / 12 | 2.00 | 165 | 135 | 27.0 | 37.2 | 6.1 | 3.6 |
| 14 | 110 | 67 | 31 / 42 | 30 / 20 | 14 / 16 | 2.00 | 179 | 117 | 33.4 | 45.4 | 5.3 | 2.6 |
| 14 | 135 | 96 | 63 / 69 | 30 / 18 | 14 / 16 | 2.00 | – | 83 | – | 66.7 | – | 1.2 |
| 20 | 40 | 25 | 8 / 9 | 23 / 16 | 4 / 12 | 2.00 | 65 | 71 | 5.5 | 6.0 | 11.8 | 11.8 |
| 20 | 52 | 33 | 10 / 13 | 10 / 23 | 4 / 12 | 0.50 | 74 | 75 | 6.7 | 8.1 | 11.0 | 9.3 |
| 20 | 75 | 47 | 20 / 26 | 16 / 24 | 12 / 12 | 0.59 | 96 | 93 | 11.0 | 19.2 | 8.7 | 4.8 |
| 20 | 90 | 57 | 29 / 34 | 30 / 27 | 4 / 12 | 2.00 | 117 | 112 | 15.1 | 31.8 | 7.8 | 3.5 |
| 20 | 110 | 70 | 37 / 45 | 30 / 25 | 12 / 16 | 2.00 | 167 | 113 | 29.3 | 47.2 | 5.7 | 2.4 |
| 20 | 135 | 101 | 68 / 73 | 30 / 18 | 14 / 16 | 1.99 | 171 | 77 | 29.9 | 72.4 | 5.7 | 1.1 |

## Unterliek der Fock

Grundannahme: Die Fock schließt mit dem Deck ab, die Zirkulation läuft durch den Rumpf bis zur Wasserfläche. Vergleich mit freiem Spalt, stationär, Trimm jeweils neu optimiert.

| TWS | TWA | geschlossen: Fahrt Δ % | freier Spalt: Fahrt Δ % |
|--:|--:|--:|--:|
| 6 | 40 | +1.9 | -10.4 |
| 10 | 40 | -0.8 | -6.7 |
| 14 | 40 | -1.4 | -4.8 |
| 20 | 40 | -1.3 | -4.1 |

## Wende

TWS 10 kn, TWA 45°, feste Schoten 5° / 11°. Bei t = 0 springt der Sollkurs um 90°.

| t s | Fahrt kn | Kurs ° | Baum ° | Fock ° | Ruder ° | Rollwinkel ° |
|--:|--:|--:|--:|--:|--:|--:|
| 0 | 7.20 | 4 | -5 | -11 | 5 | -18.5 |
| 2 | 6.73 | 12 | -5 | -11 | 34 | -17.5 |
| 4 | 5.40 | 45 | -5 | -11 | 33 | -6.8 |
| 6 | 5.09 | 81 | 4 | 10 | 3 | 4.8 |
| 8 | 5.29 | 104 | 5 | 11 | -23 | 11.8 |
| 10 | 5.50 | 116 | 5 | 11 | -28 | 8.5 |
| 15 | 5.69 | 99 | 5 | 11 | -7 | 17.1 |
| 20 | 6.51 | 92 | 5 | 11 | -7 | 20.8 |
| 30 | 7.25 | 88 | 5 | 11 | -5 | 20.1 |
| 60 | 7.22 | 86 | 5 | 11 | -5 | 18.6 |
| 120 | 7.20 | 86 | 5 | 11 | -5 | 18.5 |

Größte Änderung einer Beschleunigung je Schritt (10 ms): 0.038 m/s² bzw. rad/s².

## Halse

TWS 10 kn, TWA 150°. Bei t = 0 werden die Schoten auf 10° dichtgeholt, der Sollkurs springt um 60°; bei 15 s werden sie wieder gefiert.

| t s | Fahrt kn | Kurs ° | Baum ° | Fock ° | Ruder ° | Rollwinkel ° |
|--:|--:|--:|--:|--:|--:|--:|
| 0 | 5.66 | -0 | -70 | -70 | -1 | -0.2 |
| 2 | 5.44 | -7 | -10 | -10 | -31 | -1.3 |
| 4 | 4.72 | -35 | -10 | -2 | -14 | 1.3 |
| 6 | 4.60 | -53 | 10 | 10 | -4 | 2.8 |
| 8 | 4.50 | -59 | 10 | 10 | -3 | 2.9 |
| 10 | 4.41 | -62 | 10 | 10 | -2 | 3.0 |
| 15 | 4.24 | -63 | 10 | 10 | -1 | 3.1 |
| 20 | 4.60 | -63 | 70 | 70 | 2 | 0.2 |
| 30 | 5.23 | -61 | 70 | 70 | 1 | 0.2 |
| 60 | 5.58 | -60 | 70 | 70 | 1 | 0.2 |
| 120 | 5.61 | -60 | 70 | 70 | 1 | 0.2 |

Größte Änderung einer Beschleunigung je Schritt (10 ms): 0.009 m/s² bzw. rad/s².

## Kraftbilanz, TWS 10 kn, TWA 110°

Momente im Körpersystem um O.

| Komponente | längs N | nach Lee N | krängend N·m | abfallend N·m |
|---|---:|---:|---:|---:|
| Windwiderstand Rumpf | -78 | 137 | 1126 | 192 |
| Reibung Rumpf | -611 | 0 | 0 | 0 |
| Restwiderstand | -1503 | 0 | 0 | 0 |
| Induzierter Widerstand | -29 | 0 | 0 | 0 |
| Seitenkraft | 0 | -769 | 155 | 0 |
| Hydrostatik | 0 | 0 | -18334 | -2407 |
| Gewicht | 0 | 0 | 282 | -62 |
| Wellendämpfung | 0 | 0 | 0 | 0 |
| Stabilitätsverlust Fahrt | 0 | 0 | 3010 | 0 |
| Crew | 0 | 0 | -4068 | 0 |
| Munk-Moment Rumpf | 0 | 0 | -6 | -535 |
| Kiel (Streifen) | -181 | -1280 | 1597 | -292 |
| Ruder (Streifen) | -40 | -114 | 67 | 566 |
| GZ-Korrektur auf Vorgabe | 0 | 0 | -304 | 0 |
| Groß (Streifen) | 915 | 1000 | 8710 | -362 |
| Fock (Streifen) | 1527 | 1025 | 7766 | 2901 |
| **Summe** | 0 | 0 | 0 | 0 |
