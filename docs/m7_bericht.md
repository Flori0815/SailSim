# M7: Seegang, Obrigado

Erzeugt mit `sailsim report-m7 docs/m7_bericht.md`. Nicht von Hand ändern. Erläuterung in [validierung.md](validierung.md).

## Bewegungen ohne Fahrt gegen Capytaine

Zeitbereich (Druckintegration, Gedächtnis, Beugung) gegen Frequenzbereich. Tauchen in m je m Wellenamplitude, Stampfen in Grad je m.

| Wellenlänge m | Richtung | Tauchen | Capytaine | Stampfen | Capytaine |
|--:|---|--:|--:|--:|--:|
| 96 | von achtern | 0.993 | 0.989 | 3.81 | 3.79 |
| 96 | 60° von vorn | 0.998 | 0.994 | 1.92 | 1.90 |
| 96 | von vorn | 0.993 | 0.989 | 3.82 | 3.79 |
| 31 | von achtern | 0.921 | 0.921 | 12.02 | 11.91 |
| 31 | 60° von vorn | 0.976 | 0.974 | 6.29 | 6.20 |
| 31 | von vorn | 0.921 | 0.921 | 12.06 | 11.91 |
| 15 | von achtern | 0.675 | 0.684 | 25.10 | 24.96 |
| 15 | 60° von vorn | 0.916 | 0.901 | 15.28 | 14.95 |
| 15 | von vorn | 0.679 | 0.682 | 25.14 | 25.02 |
| 11 | von achtern | 0.421 | 0.436 | 31.34 | 31.64 |
| 11 | 60° von vorn | 0.802 | 0.798 | 24.26 | 24.12 |
| 11 | von vorn | 0.432 | 0.428 | 31.27 | 31.86 |
| 7 | von achtern | 0.214 | 0.209 | 13.14 | 13.14 |
| 7 | 60° von vorn | 0.548 | 0.551 | 20.35 | 20.51 |
| 7 | von vorn | 0.215 | 0.207 | 12.87 | 13.09 |

Größte Abweichung, bezogen auf den Höchstwert: Tauchen 1.6 %, Stampfen 1.8 %.

## Zusatzwiderstand gegen die Welle

Schleppversuch bei 5 kn. „Simulation“: mittlere Kraft der Simulation gegenüber ruhigem Wasser. „Energie“: abgestrahlte Leistung nach dem Ansatz von Gerritsma und Beukelman mit der Dämpfung je Rumpfabschnitt aus Capytaine. Bewegungen je Amplitude beziehungsweise je Wellensteigung.

| Wellenlänge m | Amplitude m | Tauchen | Stampfen | Simulation N | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie N | Verhältnis |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 6 | 0.1 | 0.07 | 0.03 | 83 | -1 | -1 | 1 | 85 | -3 | 131 | 0.63 |
| 8 | 0.1 | 0.11 | 0.08 | 120 | 42 | -2 | -14 | 95 | -2 | 141 | 0.85 |
| 10 | 0.1 | 0.28 | 0.29 | 199 | 163 | -19 | -53 | 113 | -5 | 214 | 0.93 |
| 12 | 0.1 | 0.64 | 0.58 | 218 | 292 | -72 | -88 | 98 | -12 | 283 | 0.77 |
| 15 | 0.1 | 1.08 | 0.93 | 140 | 307 | -134 | -73 | 54 | -14 | 257 | 0.54 |
| 20 | 0.1 | 1.28 | 1.23 | 36 | 140 | -104 | -19 | 25 | -5 | 131 | 0.28 |
| 30 | 0.1 | 1.13 | 1.44 | -1 | 6 | -35 | 19 | 9 | -0 | 27 | -0.03 |
| 12 | 0.2 | 0.56 | 0.51 | 608 | 967 | -222 | -277 | 195 | -56 | 833 | 0.73 |
| 15 | 0.2 | 0.95 | 0.81 | 407 | 1039 | -427 | -226 | 98 | -77 | 722 | 0.56 |

## Zusatzwiderstand gegen Messungen

Zwei Yachtrümpfe der Delfter Reihe im Schlepptank (Bordogna 2013), Froude-Zahl 0,325, für die Obrigado also 5.9 kn und 0.13 m Amplitude. R/(ρ g L a²). Die Obrigado (Breite/Länge 0.34) ist keiner der beiden Rümpfe (0,36 und 0,24); der Vergleich zeigt Größe und Verlauf, nicht mehr.

| Wellenlänge/LWL | Tank, breit | Tank, schmal | Simulation | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 1.17 | 0.27 | 0.16 | **0.21** | 0.18 | -0.02 | -0.06 | 0.12 | -0.01 | 0.22 |
| 1.32 | 0.33 | 0.23 | **0.22** | 0.27 | -0.05 | -0.09 | 0.10 | -0.01 | 0.27 |
| 1.46 | 0.33 | 0.26 | **0.21** | 0.33 | -0.09 | -0.10 | 0.09 | -0.02 | 0.28 |
| 1.75 | 0.20 | 0.17 | **0.14** | 0.33 | -0.15 | -0.08 | 0.05 | -0.02 | 0.25 |
| 2.05 | 0.12 | 0.07 | **0.07** | 0.24 | -0.15 | -0.04 | 0.03 | -0.01 | 0.19 |

Bewegungen dazu, Modell 43 (breit): Tauchen je Amplitude, Stampfwinkel mal LWL/(2π a).

| Wellenlänge/LWL | Tauchen Tank | Simulation | Stampfen Tank | Simulation |
|--:|--:|--:|--:|--:|
| 1.17 | 0.61 | **0.30** | 0.34 | **0.26** |
| 1.32 | 0.88 | **0.52** | 0.47 | **0.36** |
| 1.46 | 1.09 | **0.74** | 0.56 | **0.44** |
| 1.75 | 1.19 | **1.10** | 0.59 | **0.52** |
| 2.05 | 1.22 | **1.28** | 0.56 | **0.52** |

## Hohe Wellen

Wie oben bei 5.9 kn, mit wachsender Höhe, ohne und mit tiefem Eintauchen. R/(ρ g L a²); bliebe die Kraft quadratisch, stünde je Wellenlänge immer dieselbe Zahl. Beiwert am Bug nach Hengelmolen und Wellens (2022): R L/(ρ g B² (H/2)²) mit der Wasserhöhe H am Bug, dort im Tank über Fahrt und Steilheit fast konstant.

| Wellenlänge m | Höhe m | Tauchen ohne | mit | Stampfen ohne | mit | R N ohne | mit | R/(ρ g L a²) ohne | mit | Wasser am Bug m | Beiwert am Bug |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 13.5 | 0.26 | 0.96 | 0.80 | 0.79 | 0.68 | 479 | 312 | 0.31 | **0.20** | 0.80 | 0.19 |
| 13.5 | 0.50 | 0.86 | 0.68 | 0.72 | 0.59 | 1335 | 766 | 0.24 | **0.14** | 1.29 | 0.18 |
| 13.5 | 0.80 | 0.69 | 0.57 | 0.62 | 0.51 | 2301 | 1445 | 0.16 | **0.10** | 1.75 | 0.18 |
| 18 | 0.26 | 1.42 | 1.26 | 1.14 | 1.05 | 180 | 120 | 0.12 | **0.08** | 0.59 | 0.14 |
| 18 | 0.60 | 1.41 | 1.07 | 1.14 | 0.88 | 850 | 470 | 0.10 | **0.06** | 1.12 | 0.14 |
| 18 | 1.00 | 1.46 | 0.93 | 1.48 | 0.78 | 2967 | 1131 | 0.13 | **0.05** | 1.59 | 0.17 |
| 27 | 0.26 | 1.29 | 1.27 | 1.33 | 1.28 | 8 | 7 | 0.01 | **0.00** | 0.27 | 0.04 |
| 27 | 1.00 | 1.30 | 1.20 | 1.18 | 1.08 | 384 | 239 | 0.02 | **0.01** | 0.89 | 0.12 |
| 27 | 1.60 | 4.74 | 1.15 | 5.27 | 1.02 | -1367 | 472 | -0.02 | **0.01** | 1.32 | 0.10 |
| 36 | 1.00 | 1.15 | 1.15 | 1.36 | 1.23 | -43 | -38 | -0.00 | **-0.00** | 0.44 | -0.08 |
| 36 | 2.00 | 1.30 | 1.25 | 2.09 | 1.33 | -418 | -155 | -0.00 | **-0.00** | 1.07 | -0.05 |

## Unter Segeln

Windsee aus der Windrichtung (JONSWAP, 32 Wellen, Streuung cos²), Autopilot, ORC-Segel mit festem Trimm. Je Zeile drei verschiedene Seegänge zu zwei Minuten; Fahrt als Mittel mit Spanne, Schwankungen als Standardabweichung. Sonnenschuss: mehr als 45° vom Kurs abgekommen.

| TWS kn | TWA | flat / RED | Hs m / Tp s | Fahrt kn | gegen ruhig % | Rollen ° | Stampfen ° | Bug g | Brecher/h | Sonnenschüsse |
|--:|--:|:-:|:-:|--:|--:|--:|--:|--:|--:|--:|
| 10 | 45 | 1 / 2 | ruhig | 6.08 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 | 0 |
| 10 | 45 | 1 / 2 | 0.5 / 3 | 4.76 ± 0.49 | -21.8 | 1.9 | 1.8 | 0.19 | 0 | 0 |
| 10 | 45 | 1 / 2 | 1 / 4 | 3.60 ± 0.26 | -40.8 | 2.8 | 3.2 | 0.24 | 0 | 0 |
| 10 | 45 | 1 / 2 | 1.5 / 5 | 4.32 ± 0.40 | -29.0 | 3.1 | 4.1 | 0.26 | 0 | 0 |
| 16 | 45 | 0.7 / 1.5 | ruhig | 6.72 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 | 0 |
| 16 | 45 | 0.7 / 1.5 | 0.5 / 3 | 6.10 ± 0.25 | -9.3 | 2.2 | 1.8 | 0.22 | 0 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4 | 5.41 ± 0.39 | -19.5 | 3.4 | 3.7 | 0.31 | 50 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1.5 / 5 | 5.90 ± 0.12 | -12.2 | 3.6 | 4.4 | 0.29 | 10 | 0 |
| 16 | 90 | 0.8 / 1.5 | ruhig | 7.18 ± 0.00 | +0.0 | 0.1 | 0.0 | 0.00 | 0 | 0 |
| 16 | 90 | 0.8 / 1.5 | 0.5 / 3 | 7.13 ± 0.16 | -0.7 | 2.2 | 1.5 | 0.16 | 20 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1 / 4 | 7.00 ± 0.08 | -2.4 | 3.7 | 2.5 | 0.17 | 20 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1.5 / 5 | 7.02 ± 0.11 | -2.2 | 4.6 | 2.9 | 0.14 | 20 | 0 |
| 16 | 135 | 1 / 2 | ruhig | 6.84 ± 0.00 | +0.0 | 0.0 | 0.0 | 0.00 | 0 | 0 |
| 16 | 135 | 1 / 2 | 0.5 / 3 | 6.93 ± 0.08 | +1.3 | 3.0 | 1.2 | 0.05 | 10 | 0 |
| 16 | 135 | 1 / 2 | 1 / 4 | 7.03 ± 0.16 | +2.8 | 4.4 | 1.7 | 0.06 | 10 | 0 |
| 16 | 135 | 1 / 2 | 1.5 / 5 | 6.94 ± 0.18 | +1.5 | 5.1 | 2.6 | 0.06 | 20 | 1 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4, 8 m tief | 5.31 ± 0.59 | -21.0 | 3.8 | 3.8 | 0.30 | 60 | 0 |
