# M7: Seegang, Obrigado

Erzeugt mit `sailsim report-m7 docs/m7_bericht.md`. Nicht von Hand ändern. Erläuterung in [validierung.md](validierung.md).

## Bewegungen ohne Fahrt gegen Capytaine

Zeitbereich (Druckintegration, Gedächtnis, Beugung) gegen Frequenzbereich. Tauchen in m je m Wellenamplitude, Stampfen in Grad je m.

| Wellenlänge m | Richtung | Tauchen | Capytaine | Stampfen | Capytaine |
|--:|---|--:|--:|--:|--:|
| 96 | von achtern | 0.993 | 0.989 | 3.82 | 3.79 |
| 96 | 60° von vorn | 0.998 | 0.994 | 1.92 | 1.90 |
| 96 | von vorn | 0.993 | 0.989 | 3.82 | 3.79 |
| 31 | von achtern | 0.921 | 0.921 | 12.05 | 11.91 |
| 31 | 60° von vorn | 0.975 | 0.974 | 6.28 | 6.20 |
| 31 | von vorn | 0.921 | 0.921 | 12.05 | 11.91 |
| 15 | von achtern | 0.675 | 0.684 | 25.13 | 24.96 |
| 15 | 60° von vorn | 0.916 | 0.901 | 15.21 | 14.95 |
| 15 | von vorn | 0.679 | 0.682 | 25.12 | 25.02 |
| 11 | von achtern | 0.422 | 0.436 | 31.37 | 31.64 |
| 11 | 60° von vorn | 0.802 | 0.798 | 24.15 | 24.12 |
| 11 | von vorn | 0.432 | 0.428 | 31.22 | 31.86 |
| 7 | von achtern | 0.215 | 0.209 | 13.29 | 13.14 |
| 7 | 60° von vorn | 0.551 | 0.551 | 20.32 | 20.51 |
| 7 | von vorn | 0.216 | 0.207 | 12.91 | 13.09 |

Größte Abweichung, bezogen auf den Höchstwert: Tauchen 1.4 %, Stampfen 2.0 %.

## Zusatzwiderstand gegen die Welle

Schleppversuch bei 5 kn. „Simulation“: mittlere Kraft der Simulation gegenüber ruhigem Wasser. „Energie“: abgestrahlte Leistung nach dem Ansatz von Gerritsma und Beukelman mit der Dämpfung je Rumpfabschnitt aus Capytaine. Bewegungen je Amplitude beziehungsweise je Wellensteigung.

| Wellenlänge m | Amplitude m | Tauchen | Stampfen | Simulation N | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie N | Verhältnis |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 6 | 0.1 | 0.06 | 0.05 | 89 | 1 | -0 | -1 | 91 | -2 | 134 | 0.67 |
| 8 | 0.1 | 0.13 | 0.09 | 129 | 54 | -5 | -9 | 91 | -2 | 141 | 0.92 |
| 10 | 0.1 | 0.35 | 0.27 | 203 | 167 | -25 | -40 | 106 | -5 | 203 | 1.00 |
| 12 | 0.1 | 0.66 | 0.51 | 213 | 274 | -71 | -66 | 85 | -8 | 251 | 0.85 |
| 15 | 0.1 | 1.02 | 0.77 | 140 | 282 | -111 | -63 | 40 | -7 | 214 | 0.65 |
| 20 | 0.1 | 1.25 | 1.10 | 58 | 175 | -86 | -50 | 22 | -4 | 136 | 0.43 |
| 30 | 0.1 | 1.12 | 1.75 | -5 | 16 | -29 | 1 | 7 | 0 | 38 | -0.12 |
| 12 | 0.2 | 0.60 | 0.47 | 657 | 958 | -239 | -222 | 202 | -43 | 817 | 0.80 |
| 15 | 0.2 | 0.93 | 0.72 | 450 | 1007 | -390 | -212 | 93 | -48 | 686 | 0.66 |

## Zusatzwiderstand gegen Messungen

Zwei Yachtrümpfe der Delfter Reihe im Schlepptank (Bordogna 2013), Froude-Zahl 0,325, für die Obrigado also 5.9 kn und 0.13 m Amplitude. R/(ρ g L a²). Die Obrigado (Breite/Länge 0.34) ist keiner der beiden Rümpfe (0,36 und 0,24); der Vergleich zeigt Größe und Verlauf, nicht mehr.

| Wellenlänge/LWL | Tank, breit | Tank, schmal | Simulation | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 1.17 | 0.27 | 0.16 | **0.23** | 0.20 | -0.03 | -0.05 | 0.12 | -0.01 | 0.22 |
| 1.32 | 0.33 | 0.23 | **0.24** | 0.28 | -0.06 | -0.07 | 0.10 | -0.01 | 0.26 |
| 1.46 | 0.33 | 0.26 | **0.22** | 0.33 | -0.10 | -0.08 | 0.07 | -0.01 | 0.27 |
| 1.75 | 0.20 | 0.17 | **0.14** | 0.31 | -0.13 | -0.06 | 0.03 | -0.01 | 0.22 |
| 2.05 | 0.12 | 0.07 | **0.08** | 0.24 | -0.12 | -0.05 | 0.02 | -0.01 | 0.16 |

## Hohe Wellen

Wie oben bei 5.9 kn, mit wachsender Höhe, ohne und mit tiefem Eintauchen. R/(ρ g L a²); bliebe die Kraft quadratisch, stünde je Wellenlänge immer dieselbe Zahl. Beiwert am Bug nach Hengelmolen und Wellens (2022): R L/(ρ g B² (H/2)²) mit der Wasserhöhe H am Bug, dort im Tank über Fahrt und Steilheit fast konstant.

| Wellenlänge m | Höhe m | Tauchen ohne | mit | Stampfen ohne | mit | R N ohne | mit | R/(ρ g L a²) ohne | mit | Wasser am Bug m | Beiwert am Bug |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 13.5 | 0.26 | 0.92 | 0.82 | 0.68 | 0.64 | 405 | 319 | 0.27 | **0.21** | 0.77 | 0.21 |
| 13.5 | 0.50 | 0.93 | 0.73 | 0.74 | 0.58 | 1216 | 867 | 0.21 | **0.15** | 1.31 | 0.20 |
| 13.5 | 0.80 | 1.06 | 0.65 | 0.89 | 0.52 | 2460 | 1721 | 0.17 | **0.12** | 1.85 | 0.20 |
| 18 | 0.26 | 1.25 | 1.18 | 0.90 | 0.89 | 163 | 133 | 0.11 | **0.09** | 0.56 | 0.17 |
| 18 | 0.60 | 1.21 | 1.06 | 0.87 | 0.82 | 794 | 558 | 0.10 | **0.07** | 1.13 | 0.17 |
| 18 | 1.00 | 1.79 | 0.96 | 1.88 | 0.77 | 4531 | 1297 | 0.20 | **0.06** | 1.68 | 0.18 |
| 27 | 0.26 | 1.33 | 1.30 | 1.38 | 1.34 | 26 | 21 | 0.02 | **0.01** | 0.33 | 0.08 |
| 27 | 1.00 | 1.28 | 1.20 | 1.08 | 1.09 | 728 | 434 | 0.03 | **0.02** | 1.06 | 0.15 |
| 27 | 1.60 | 1.20 | 1.14 | 0.93 | 1.00 | 1648 | 976 | 0.03 | **0.02** | 1.55 | 0.16 |
| 36 | 1.00 | 1.12 | 1.13 | 1.67 | 1.52 | -90 | -76 | -0.00 | **-0.00** | 0.54 | -0.10 |
| 36 | 2.00 | 1.30 | 1.21 | 1.59 | 1.26 | 445 | 152 | 0.00 | **0.00** | 1.35 | 0.03 |

## Unter Segeln

Windsee aus der Windrichtung (JONSWAP, 32 Wellen, Streuung cos²), Autopilot, ORC-Segel mit festem Trimm. Je Zeile drei verschiedene Seegänge zu zwei Minuten; Fahrt als Mittel mit Spanne, Schwankungen als Standardabweichung. Sonnenschuss: mehr als 45° vom Kurs abgekommen.

| TWS kn | TWA | flat / RED | Hs m / Tp s | Fahrt kn | gegen ruhig % | Rollen ° | Stampfen ° | Bug g | Sonnenschüsse |
|--:|--:|:-:|:-:|--:|--:|--:|--:|--:|--:|
| 10 | 45 | 1 / 2 | ruhig | 6.08 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 |
| 10 | 45 | 1 / 2 | 0.5 / 3 | 4.76 ± 0.33 | -21.6 | 1.7 | 1.9 | 0.20 | 0 |
| 10 | 45 | 1 / 2 | 1 / 4 | 3.81 ± 0.68 | -37.3 | 3.3 | 3.5 | 0.26 | 0 |
| 10 | 45 | 1 / 2 | 1.5 / 5 | 4.72 ± 0.15 | -22.4 | 3.5 | 3.8 | 0.27 | 0 |
| 16 | 45 | 0.7 / 1.5 | ruhig | 6.71 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 |
| 16 | 45 | 0.7 / 1.5 | 0.5 / 3 | 6.15 ± 0.20 | -8.3 | 1.8 | 1.8 | 0.22 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4 | 5.75 ± 0.34 | -14.3 | 2.9 | 3.5 | 0.30 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1.5 / 5 | 6.16 ± 0.10 | -8.2 | 3.3 | 4.0 | 0.29 | 0 |
| 16 | 90 | 0.8 / 1.5 | ruhig | 7.18 ± 0.00 | +0.0 | 0.1 | 0.0 | 0.00 | 0 |
| 16 | 90 | 0.8 / 1.5 | 0.5 / 3 | 7.13 ± 0.05 | -0.7 | 2.8 | 1.5 | 0.15 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1 / 4 | 7.13 ± 0.03 | -0.6 | 4.5 | 2.3 | 0.17 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1.5 / 5 | 7.15 ± 0.05 | -0.4 | 5.2 | 2.5 | 0.14 | 0 |
| 16 | 135 | 1 / 2 | ruhig | 6.84 ± 0.00 | +0.0 | 0.0 | 0.0 | 0.00 | 0 |
| 16 | 135 | 1 / 2 | 0.5 / 3 | 6.82 ± 0.05 | -0.4 | 2.6 | 1.3 | 0.05 | 0 |
| 16 | 135 | 1 / 2 | 1 / 4 | 6.76 ± 0.05 | -1.2 | 4.0 | 1.8 | 0.06 | 0 |
| 16 | 135 | 1 / 2 | 1.5 / 5 | 6.91 ± 0.23 | +0.9 | 5.1 | 2.6 | 0.07 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4, 8 m tief | 5.73 ± 0.26 | -14.6 | 3.3 | 3.5 | 0.30 | 0 |
