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

| Wellenlänge m | Amplitude m | Tauchen | Stampfen | Simulation N | davon Druck | Strahlung | Beugung | Energie N | Verhältnis |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 6 | 0.1 | 0.06 | 0.05 | 0 | 1 | -0 | -1 | 135 | 0.00 |
| 8 | 0.1 | 0.13 | 0.08 | 37 | 50 | -4 | -9 | 143 | 0.26 |
| 10 | 0.1 | 0.35 | 0.27 | 99 | 168 | -26 | -43 | 224 | 0.44 |
| 12 | 0.1 | 0.71 | 0.53 | 141 | 296 | -80 | -75 | 299 | 0.47 |
| 15 | 0.1 | 1.09 | 0.79 | 112 | 304 | -122 | -70 | 254 | 0.44 |
| 20 | 0.1 | 1.30 | 1.12 | 41 | 184 | -86 | -57 | 157 | 0.26 |
| 30 | 0.1 | 1.12 | 1.79 | -12 | 13 | -28 | 3 | 40 | -0.29 |
| 12 | 0.2 | 0.67 | 0.49 | 526 | 1086 | -281 | -279 | 1098 | 0.48 |
| 15 | 0.2 | 1.05 | 0.73 | 437 | 1148 | -458 | -253 | 917 | 0.48 |

## Unter Segeln

Windsee aus der Windrichtung (JONSWAP, 32 Wellen, Streuung cos²), Autopilot, ORC-Segel mit festem Trimm. Je Zeile drei verschiedene Seegänge zu zwei Minuten; Fahrt als Mittel mit Spanne, Schwankungen als Standardabweichung. Sonnenschuss: mehr als 45° vom Kurs abgekommen.

| TWS kn | TWA | flat / RED | Hs m / Tp s | Fahrt kn | gegen ruhig % | Rollen ° | Stampfen ° | Bug g | Sonnenschüsse |
|--:|--:|:-:|:-:|--:|--:|--:|--:|--:|--:|
| 10 | 45 | 1 / 2 | ruhig | 6.17 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 |
| 10 | 45 | 1 / 2 | 0.5 / 3 | 5.93 ± 0.11 | -3.8 | 1.8 | 1.8 | 0.23 | 0 |
| 10 | 45 | 1 / 2 | 1 / 4 | 5.88 ± 0.34 | -4.6 | 3.5 | 3.4 | 0.31 | 0 |
| 10 | 45 | 1 / 2 | 1.5 / 5 | 6.35 ± 0.18 | +2.9 | 4.1 | 4.1 | 0.33 | 0 |
| 16 | 45 | 0.7 / 1.5 | ruhig | 6.76 ± 0.00 | +0.0 | 0.2 | 0.0 | 0.00 | 0 |
| 16 | 45 | 0.7 / 1.5 | 0.5 / 3 | 6.62 ± 0.03 | -2.0 | 2.1 | 1.7 | 0.24 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4 | 6.56 ± 0.09 | -2.9 | 4.1 | 3.7 | 0.35 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1.5 / 5 | 6.68 ± 0.09 | -1.2 | 5.0 | 4.4 | 0.35 | 0 |
| 16 | 90 | 0.8 / 1.5 | ruhig | 7.21 ± 0.00 | +0.0 | 0.1 | 0.0 | 0.00 | 0 |
| 16 | 90 | 0.8 / 1.5 | 0.5 / 3 | 7.22 ± 0.07 | +0.2 | 3.0 | 1.4 | 0.17 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1 / 4 | 7.28 ± 0.06 | +1.0 | 4.9 | 2.3 | 0.19 | 0 |
| 16 | 90 | 0.8 / 1.5 | 1.5 / 5 | 7.25 ± 0.05 | +0.6 | 5.4 | 2.8 | 0.17 | 0 |
| 16 | 135 | 1 / 2 | ruhig | 6.87 ± 0.00 | +0.0 | 0.0 | 0.0 | 0.00 | 0 |
| 16 | 135 | 1 / 2 | 0.5 / 3 | 6.81 ± 0.05 | -0.8 | 2.6 | 1.2 | 0.06 | 0 |
| 16 | 135 | 1 / 2 | 1 / 4 | 6.71 ± 0.07 | -2.4 | 4.1 | 1.9 | 0.07 | 0 |
| 16 | 135 | 1 / 2 | 1.5 / 5 | 6.71 ± 0.12 | -2.3 | 5.0 | 2.6 | 0.07 | 0 |
| 16 | 45 | 0.7 / 1.5 | 1 / 4, 8 m tief | 6.62 ± 0.05 | -2.1 | 4.3 | 3.7 | 0.36 | 0 |
