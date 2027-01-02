# M4: Segelstreifen, YD-41

Erzeugt mit `sailsim trim-m4` (Trimm, `validation/m4_trim.csv`) und `sailsim report-m4 docs/m4_bericht.md`. Nicht von Hand ändern.

**Kriterium M4 (Fahrt 5 %, Krängung 3°): NICHT an allen Punkten erfüllt.** 4 von 24 Punkten mit sechs Freiheitsgraden, 10 mit gesperrtem Gieren, 9 stationär mit der Hydrodynamik der Referenz. Erläuterung in [validierung.md](validierung.md).

## Polare

Trimm je Punkt auf höchste Fahrt optimiert. „Stationär“ tauscht nur die Segel gegen die Referenz und ist der reinste Vergleich. Die 6-DOF-Spalten enthalten zusätzlich die Abweichungen aus M3. Ruder positiv = leegierig.

| TWS | TWA | stationär: Fahrt Δ % | Krängung Δ ° | ok | gesperrt: Fahrt Δ % | Krängung Δ ° | ok | frei: Fahrt Δ % | Krängung Δ ° | Ruder ° | ok |
|--:|--:|--:|--:|:-:|--:|--:|:-:|--:|--:|--:|:-:|
| 6 | 40 | +1.9 | +1.3 | ja | +0.4 | +1.1 | ja | -11.7 | -0.1 | 8.5 | **nein** |
| 6 | 52 | +2.5 | +2.0 | ja | +0.8 | +1.5 | ja | -3.5 | +0.9 | 5.4 | ja |
| 6 | 75 | +6.3 | +3.7 | **nein** | +5.0 | +3.3 | **nein** | +3.8 | +3.1 | 3.2 | **nein** |
| 6 | 90 | +9.8 | +2.5 | **nein** | +8.8 | +2.3 | **nein** | +8.1 | +2.3 | 2.4 | **nein** |
| 6 | 110 | +16.9 | +1.4 | **nein** | +15.6 | +1.3 | **nein** | +15.3 | +1.3 | 1.4 | **nein** |
| 6 | 135 | +26.3 | +0.2 | **nein** | +5.8 | -0.2 | **nein** | +5.8 | -0.2 | -0.0 | **nein** |
| 10 | 40 | -0.8 | +0.9 | ja | -3.7 | -1.1 | ja | -8.3 | -3.2 | 6.9 | **nein** |
| 10 | 52 | -0.1 | +3.4 | **nein** | -1.5 | +1.8 | ja | -2.7 | +1.0 | 3.9 | ja |
| 10 | 75 | +3.7 | +5.7 | **nein** | +3.1 | +4.8 | **nein** | +3.1 | +4.8 | 0.1 | **nein** |
| 10 | 90 | +7.1 | +5.8 | **nein** | +6.5 | +5.2 | **nein** | +6.6 | +5.2 | -0.3 | **nein** |
| 10 | 110 | +9.4 | +1.7 | **nein** | +9.0 | +1.6 | **nein** | +9.0 | +1.6 | 0.1 | **nein** |
| 10 | 135 | +18.2 | -0.5 | **nein** | +17.5 | -0.5 | **nein** | +17.5 | -0.6 | -0.6 | **nein** |
| 14 | 40 | -1.4 | +0.5 | ja | -3.5 | -1.7 | ja | -7.0 | -4.5 | 8.4 | **nein** |
| 14 | 52 | -0.6 | -0.4 | ja | -1.8 | -2.0 | ja | -2.6 | -3.0 | 4.4 | **nein** |
| 14 | 75 | +3.0 | +1.8 | ja | +2.1 | +0.7 | ja | +2.4 | +1.2 | -4.5 | ja |
| 14 | 90 | +8.5 | +7.2 | **nein** | +7.9 | +6.4 | **nein** | +8.6 | +6.5 | -5.7 | **nein** |
| 14 | 110 | +17.0 | +4.2 | **nein** | +16.1 | +3.4 | **nein** | +16.7 | +3.4 | -2.3 | **nein** |
| 14 | 135 | +11.8 | -3.1 | **nein** | +11.3 | -3.1 | **nein** | +11.2 | -3.2 | -1.8 | **nein** |
| 20 | 40 | -1.3 | -0.0 | ja | -3.0 | -2.6 | ja | -11.8 | -8.7 | 15.5 | **nein** |
| 20 | 52 | -0.5 | -0.0 | ja | -1.9 | -1.8 | ja | -4.0 | -3.8 | 8.0 | **nein** |
| 20 | 75 | +4.5 | -0.0 | ja | +3.7 | -1.1 | ja | +4.0 | -0.9 | -2.1 | ja |
| 20 | 90 | +9.3 | -0.0 | **nein** | +9.0 | -1.0 | **nein** | +9.3 | -0.3 | -9.0 | **nein** |
| 20 | 110 | +24.4 | +6.4 | **nein** | +24.7 | +5.3 | **nein** | +26.2 | +4.6 | -7.2 | **nein** |
| 20 | 135 | +23.3 | -8.0 | **nein** | +22.1 | -8.1 | **nein** | +22.4 | -8.4 | -2.4 | **nein** |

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
| 4 | 5.39 | 45 | -5 | -11 | 33 | -6.8 |
| 6 | 5.08 | 81 | 4 | 10 | 3 | 4.8 |
| 8 | 5.28 | 104 | 5 | 11 | -24 | 11.7 |
| 10 | 5.48 | 117 | 5 | 11 | -29 | 8.5 |
| 15 | 5.64 | 100 | 5 | 11 | -7 | 16.6 |
| 20 | 6.46 | 92 | 5 | 11 | -6 | 20.6 |
| 30 | 7.23 | 88 | 5 | 11 | -5 | 20.0 |
| 60 | 7.22 | 86 | 5 | 11 | -5 | 18.6 |
| 120 | 7.20 | 86 | 5 | 11 | -5 | 18.5 |

Größte Änderung einer Beschleunigung je Schritt (10 ms): 0.037 m/s² bzw. rad/s².

## Halse

TWS 10 kn, TWA 150°. Bei t = 0 werden die Schoten auf 10° dichtgeholt, der Sollkurs springt um 60°; bei 15 s werden sie wieder gefiert.

| t s | Fahrt kn | Kurs ° | Baum ° | Fock ° | Ruder ° | Rollwinkel ° |
|--:|--:|--:|--:|--:|--:|--:|
| 0 | 5.66 | -0 | -70 | -70 | -1 | -0.2 |
| 2 | 5.44 | -7 | -10 | -10 | -31 | -1.3 |
| 4 | 4.72 | -35 | -10 | -2 | -14 | 1.3 |
| 6 | 4.59 | -53 | 10 | 10 | -4 | 2.8 |
| 8 | 4.50 | -59 | 10 | 10 | -3 | 2.9 |
| 10 | 4.40 | -62 | 10 | 10 | -2 | 3.0 |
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
| Windwiderstand Rumpf | -77 | 136 | 1117 | 191 |
| Reibung Rumpf | -611 | 0 | 0 | 0 |
| Restwiderstand | -1502 | 0 | 0 | 0 |
| Induzierter Widerstand | -26 | 0 | 0 | 0 |
| Seitenkraft | 0 | -731 | 147 | 0 |
| Hydrostatik | 0 | 0 | -19490 | -775 |
| Gewicht | 0 | 0 | 284 | -62 |
| Wellendämpfung | 0 | 0 | 0 | 0 |
| Lage und Stabilität in Fahrt | 0 | 0 | 4194 | -1788 |
| Crew | 0 | 0 | -4074 | 0 |
| Munk-Moment Rumpf | 0 | 0 | -2 | -509 |
| Kiel (Streifen) | -181 | -1285 | 1604 | -293 |
| Ruder (Streifen) | -40 | -142 | 83 | 708 |
| GZ-Korrektur auf Vorgabe | 0 | 0 | -309 | 0 |
| Groß (Streifen) | 914 | 999 | 8695 | -362 |
| Fock (Streifen) | 1524 | 1024 | 7751 | 2891 |
| **Summe** | 0 | 0 | 0 | 0 |
