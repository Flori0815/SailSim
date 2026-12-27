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
| 31 | 60° von vorn | 0.976 | 0.974 | 6.30 | 6.20 |
| 31 | von vorn | 0.921 | 0.921 | 12.06 | 11.91 |
| 15 | von achtern | 0.675 | 0.684 | 25.10 | 24.96 |
| 15 | 60° von vorn | 0.916 | 0.901 | 15.28 | 14.95 |
| 15 | von vorn | 0.679 | 0.682 | 25.14 | 25.02 |
| 11 | von achtern | 0.421 | 0.436 | 31.34 | 31.64 |
| 11 | 60° von vorn | 0.802 | 0.798 | 24.25 | 24.12 |
| 11 | von vorn | 0.432 | 0.428 | 31.26 | 31.86 |
| 7 | von achtern | 0.214 | 0.209 | 13.15 | 13.14 |
| 7 | 60° von vorn | 0.548 | 0.551 | 20.35 | 20.51 |
| 7 | von vorn | 0.215 | 0.207 | 12.87 | 13.09 |

Größte Abweichung, bezogen auf den Höchstwert: Tauchen 1.6 %, Stampfen 1.8 %.

## Zusatzwiderstand gegen die Welle

Schleppversuch bei 5 kn. „Simulation“: mittlere Kraft der Simulation gegenüber ruhigem Wasser. „Energie“: abgestrahlte Leistung nach dem Ansatz von Gerritsma und Beukelman mit der Dämpfung je Rumpfabschnitt aus Capytaine. Bewegungen je Amplitude beziehungsweise je Wellensteigung.

| Wellenlänge m | Amplitude m | Tauchen | Stampfen | Simulation N | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie N | Verhältnis |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 6 | 0.1 | 0.07 | 0.03 | 90 | 1 | -1 | 1 | 92 | -3 | 134 | 0.67 |
| 8 | 0.1 | 0.11 | 0.08 | 122 | 45 | -2 | -15 | 95 | -2 | 143 | 0.86 |
| 10 | 0.1 | 0.29 | 0.30 | 202 | 167 | -19 | -55 | 115 | -5 | 220 | 0.92 |
| 12 | 0.1 | 0.65 | 0.60 | 225 | 303 | -75 | -93 | 103 | -13 | 299 | 0.75 |
| 15 | 0.1 | 1.10 | 0.98 | 139 | 314 | -142 | -75 | 57 | -15 | 270 | 0.51 |
| 20 | 0.1 | 1.27 | 1.23 | 30 | 131 | -106 | -13 | 23 | -5 | 123 | 0.25 |
| 30 | 0.1 | 1.13 | 1.30 | 0 | 12 | -35 | 14 | 9 | -0 | 23 | 0.02 |
| 12 | 0.2 | 0.56 | 0.52 | 622 | 995 | -229 | -289 | 204 | -59 | 870 | 0.72 |
| 15 | 0.2 | 0.96 | 0.85 | 408 | 1067 | -446 | -236 | 107 | -83 | 758 | 0.54 |

## Zusatzwiderstand gegen Messungen

Zwei Yachtrümpfe der Delfter Reihe im Schlepptank (Bordogna 2013), Froude-Zahl 0,325, für die Obrigado also 5.9 kn und 0.13 m Amplitude. R/(ρ g L a²). Die Obrigado (Breite/Länge 0.34) ist keiner der beiden Rümpfe (0,36 und 0,24); der Vergleich zeigt Größe und Verlauf, nicht mehr.

| Wellenlänge/LWL | Tank, breit | Tank, schmal | Simulation | davon Druck | Strahlung | Beugung | Wasserlinie | Eintauchen | Energie |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 1.17 | 0.27 | 0.16 | **0.21** | 0.19 | -0.02 | -0.07 | 0.12 | -0.01 | 0.23 |
| 1.32 | 0.33 | 0.23 | **0.23** | 0.29 | -0.06 | -0.09 | 0.11 | -0.02 | 0.28 |
| 1.46 | 0.33 | 0.26 | **0.22** | 0.35 | -0.10 | -0.10 | 0.09 | -0.02 | 0.31 |
| 1.75 | 0.20 | 0.17 | **0.14** | 0.35 | -0.16 | -0.08 | 0.06 | -0.02 | 0.28 |
| 2.05 | 0.12 | 0.07 | **0.06** | 0.24 | -0.16 | -0.03 | 0.03 | -0.01 | 0.19 |

Bewegungen dazu, Modell 43 (breit): Tauchen je Amplitude, Stampfwinkel mal LWL/(2π a).

| Wellenlänge/LWL | Tauchen Tank | Simulation | Stampfen Tank | Simulation |
|--:|--:|--:|--:|--:|
| 1.17 | 0.61 | **0.30** | 0.34 | **0.27** |
| 1.32 | 0.88 | **0.53** | 0.47 | **0.38** |
| 1.46 | 1.09 | **0.76** | 0.56 | **0.47** |
| 1.75 | 1.19 | **1.13** | 0.59 | **0.56** |
| 2.05 | 1.22 | **1.30** | 0.56 | **0.56** |

## Hohe Wellen

Wie oben bei 5.9 kn, mit wachsender Höhe, ohne und mit tiefem Eintauchen. R/(ρ g L a²); bliebe die Kraft quadratisch, stünde je Wellenlänge immer dieselbe Zahl. Beiwert am Bug nach Hengelmolen und Wellens (2022): R L/(ρ g B² (H/2)²) mit der Wasserhöhe H am Bug, dort im Tank über Fahrt und Steilheit fast konstant.

| Wellenlänge m | Höhe m | Tauchen ohne | mit | Stampfen ohne | mit | R N ohne | mit | R/(ρ g L a²) ohne | mit | Wasser am Bug m | Beiwert am Bug |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 13.5 | 0.26 | 1.03 | 0.82 | 0.90 | 0.74 | 528 | 324 | 0.35 | **0.21** | 0.83 | 0.18 |
| 13.5 | 0.50 | 0.90 | 0.69 | 0.80 | 0.62 | 1426 | 784 | 0.25 | **0.14** | 1.33 | 0.17 |
| 13.5 | 0.80 | 0.67 | 0.58 | 0.65 | 0.52 | 2298 | 1472 | 0.16 | **0.10** | 1.79 | 0.18 |
| 18 | 0.26 | 1.45 | 1.29 | 1.25 | 1.13 | 151 | 104 | 0.10 | **0.07** | 0.59 | 0.12 |
| 18 | 0.60 | 1.42 | 1.09 | 1.16 | 0.93 | 736 | 445 | 0.09 | **0.05** | 1.14 | 0.13 |
| 18 | 1.00 | 1.40 | 0.94 | 1.26 | 0.81 | 1682 | 1119 | 0.07 | **0.05** | 1.63 | 0.16 |
| 27 | 0.26 | 1.24 | 1.23 | 1.23 | 1.21 | 4 | 4 | 0.00 | **0.00** | 0.24 | 0.03 |
| 27 | 1.00 | 1.25 | 1.19 | 1.14 | 1.07 | 248 | 203 | 0.01 | **0.01** | 0.85 | 0.11 |
| 27 | 1.60 | 1.40 | 1.15 | 1.67 | 1.01 | 1801 | 459 | 0.03 | **0.01** | 1.31 | 0.10 |
| 36 | 1.00 | 1.14 | 1.14 | 1.14 | 1.08 | -34 | -26 | -0.00 | **-0.00** | 0.43 | -0.06 |
| 36 | 2.00 | 1.59 | 1.24 | 3.15 | 1.62 | -1198 | -411 | -0.01 | **-0.00** | 1.09 | -0.13 |

## Unter Segeln

Windsee aus der Windrichtung (JONSWAP, 32 Wellen, Streuung cos²), Autopilot, ORC-Segel mit festem Trimm. Je Zeile drei verschiedene Seegänge zu zwei Minuten; Fahrt als Mittel mit Spanne, Schwankungen als Standardabweichung. Sonnenschuss: mehr als 45° vom Kurs abgekommen.

| TWS kn | TWA | flat / RED | Hs m / Tp s | Fahrt kn | gegen ruhig % | Rollen ° | Stampfen ° | Bug g | Brecher/h | Sonnenschüsse |
|--:|--:|:-:|:-:|--:|--:|--:|--:|--:|--:|--:|
| 10 | 45 | 1 / 2 | ruhig | 6.08 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 | 0 |
| 10 | 45 | 1 / 2 | 0.5 / 3 | 4.83 ± 0.24 | -20.5 | 1.6 | 1.9 | 0.20 | 10 | 0 |
| 10 | 45 | 1 / 2 | 1 / 4 | 4.28 ± 0.32 | -29.7 | 3.3 | 3.4 | 0.27 | 20 | 0 |
| 10 | 45 | 1 / 2 | 1.5 / 5 | 4.80 ± 0.19 | -21.0 | 3.1 | 3.9 | 0.28 | 0 | 0 |
| 16 | 45 | 0.7 / 1.5 | ruhig | 6.71 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 | 0 |
| 16 | 45 | 0.7 / 1.5 | 0.5 / 3 | 6.20 ± 0.19 | -7.6 | 1.6 | 1.8 | 0.22 | 10 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4 | 5.81 ± 0.41 | -13.5 | 3.0 | 3.6 | 0.31 | 30 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1.5 / 5 | 6.23 ± 0.05 | -7.1 | 3.2 | 4.2 | 0.32 | 0 | 0 |
| 16 | 90 | 0.8 / 1.5 | ruhig | 7.18 ± 0.00 | +0.0 | 0.1 | 0.0 | 0.00 | 0 | 0 |
| 16 | 90 | 0.8 / 1.5 | 0.5 / 3 | 7.14 ± 0.16 | -0.5 | 2.0 | 1.4 | 0.16 | 20 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1 / 4 | 7.16 ± 0.02 | -0.2 | 3.7 | 2.2 | 0.17 | 10 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1.5 / 5 | 7.15 ± 0.06 | -0.4 | 4.3 | 2.4 | 0.15 | 0 | 0 |
| 16 | 135 | 1 / 2 | ruhig | 6.84 ± 0.00 | +0.0 | 0.0 | 0.0 | 0.00 | 0 | 0 |
| 16 | 135 | 1 / 2 | 0.5 / 3 | 6.98 ± 0.03 | +2.1 | 2.4 | 2.0 | 0.05 | 0 | 0 |
| 16 | 135 | 1 / 2 | 1 / 4 | 6.93 ± 0.11 | +1.3 | 3.9 | 3.0 | 0.07 | 10 | 0 |
| 16 | 135 | 1 / 2 | 1.5 / 5 | 6.64 ± 0.19 | -3.0 | 5.2 | 3.8 | 0.08 | 10 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4, 8 m tief | 5.73 ± 0.35 | -14.7 | 3.2 | 3.6 | 0.31 | 30 | 0 |
