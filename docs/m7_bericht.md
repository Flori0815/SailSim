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

| Wellenlänge m | Amplitude m | Tauchen | Stampfen | Simulation N | davon Druck | Strahlung | Beugung | Wasserlinie | Energie N | Verhältnis |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 6 | 0.1 | 0.06 | 0.05 | 91 | 1 | -0 | -1 | 91 | 135 | 0.68 |
| 8 | 0.1 | 0.13 | 0.08 | 131 | 50 | -4 | -9 | 95 | 143 | 0.92 |
| 10 | 0.1 | 0.35 | 0.27 | 224 | 168 | -26 | -43 | 125 | 224 | 1.00 |
| 12 | 0.1 | 0.71 | 0.52 | 252 | 295 | -80 | -75 | 111 | 298 | 0.85 |
| 15 | 0.1 | 1.08 | 0.79 | 168 | 304 | -121 | -70 | 56 | 254 | 0.66 |
| 20 | 0.1 | 1.29 | 1.13 | 68 | 184 | -86 | -57 | 27 | 157 | 0.44 |
| 30 | 0.1 | 1.12 | 1.80 | -6 | 13 | -28 | 3 | 6 | 41 | -0.14 |
| 12 | 0.2 | 0.67 | 0.49 | 854 | 1087 | -282 | -279 | 327 | 1096 | 0.78 |
| 15 | 0.2 | 1.05 | 0.74 | 604 | 1149 | -458 | -255 | 169 | 919 | 0.66 |

## Zusatzwiderstand gegen Messungen

Zwei Yachtrümpfe der Delfter Reihe im Schlepptank (Bordogna 2013), Froude-Zahl 0,325, für die Obrigado also 5.9 kn und 0.13 m Amplitude. R/(ρ g L a²). Die Obrigado (Breite/Länge 0.34) ist keiner der beiden Rümpfe (0,36 und 0,24); der Vergleich zeigt Größe und Verlauf, nicht mehr.

| Wellenlänge/LWL | Tank, breit | Tank, schmal | Simulation | davon Druck | Strahlung | Beugung | Wasserlinie | Energie |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 1.17 | 0.27 | 0.16 | **0.26** | 0.19 | -0.03 | -0.06 | 0.15 | 0.25 |
| 1.32 | 0.33 | 0.23 | **0.29** | 0.30 | -0.07 | -0.08 | 0.14 | 0.32 |
| 1.46 | 0.33 | 0.26 | **0.27** | 0.37 | -0.12 | -0.09 | 0.11 | 0.34 |
| 1.75 | 0.20 | 0.17 | **0.18** | 0.34 | -0.15 | -0.07 | 0.05 | 0.27 |
| 2.05 | 0.12 | 0.07 | **0.10** | 0.26 | -0.13 | -0.05 | 0.02 | 0.19 |

## Unter Segeln

Windsee aus der Windrichtung (JONSWAP, 32 Wellen, Streuung cos²), Autopilot, ORC-Segel mit festem Trimm. Je Zeile drei verschiedene Seegänge zu zwei Minuten; Fahrt als Mittel mit Spanne, Schwankungen als Standardabweichung. Sonnenschuss: mehr als 45° vom Kurs abgekommen.

| TWS kn | TWA | flat / RED | Hs m / Tp s | Fahrt kn | gegen ruhig % | Rollen ° | Stampfen ° | Bug g | Sonnenschüsse |
|--:|--:|:-:|:-:|--:|--:|--:|--:|--:|--:|
| 10 | 45 | 1 / 2 | ruhig | 6.08 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 |
| 10 | 45 | 1 / 2 | 0.5 / 3 | 4.96 ± 0.16 | -18.5 | 1.8 | 1.7 | 0.19 | 0 |
| 10 | 45 | 1 / 2 | 1 / 4 | 3.82 ± 0.78 | -37.2 | 3.4 | 3.6 | 0.26 | 0 |
| 10 | 45 | 1 / 2 | 1.5 / 5 | 4.64 ± 0.63 | -23.6 | 4.1 | 4.3 | 0.29 | 0 |
| 16 | 45 | 0.7 / 1.5 | ruhig | 6.71 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 |
| 16 | 45 | 0.7 / 1.5 | 0.5 / 3 | 6.35 ± 0.04 | -5.3 | 2.0 | 1.6 | 0.20 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4 | 5.83 ± 0.21 | -13.1 | 3.8 | 3.7 | 0.30 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1.5 / 5 | 6.18 ± 0.17 | -7.9 | 4.0 | 4.2 | 0.29 | 0 |
| 16 | 90 | 0.8 / 1.5 | ruhig | 7.18 ± 0.00 | +0.0 | 0.1 | 0.0 | 0.00 | 0 |
| 16 | 90 | 0.8 / 1.5 | 0.5 / 3 | 7.11 ± 0.05 | -0.9 | 2.8 | 1.3 | 0.15 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1 / 4 | 7.13 ± 0.03 | -0.7 | 4.6 | 2.2 | 0.17 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1.5 / 5 | 7.16 ± 0.06 | -0.3 | 5.4 | 2.8 | 0.17 | 0 |
| 16 | 135 | 1 / 2 | ruhig | 6.84 ± 0.00 | +0.0 | 0.0 | 0.0 | 0.00 | 0 |
| 16 | 135 | 1 / 2 | 0.5 / 3 | 6.82 ± 0.05 | -0.3 | 2.5 | 1.2 | 0.05 | 0 |
| 16 | 135 | 1 / 2 | 1 / 4 | 6.82 ± 0.08 | -0.4 | 3.8 | 1.8 | 0.06 | 0 |
| 16 | 135 | 1 / 2 | 1.5 / 5 | 6.91 ± 0.22 | +1.0 | 4.9 | 2.3 | 0.07 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4, 8 m tief | 5.81 ± 0.16 | -13.5 | 4.0 | 3.4 | 0.29 | 0 |
