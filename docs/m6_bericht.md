# M6: Dehler 37 und Obrigado

Erzeugt mit `sailsim report-m6 docs/m6_bericht.md`. Nicht von Hand ändern. Quellen und Annahmen: `boats/*.toml`, Erläuterung in [validierung.md](validierung.md).

Gerechnet wird stationär mit ORC-Segelbeiwerten, der Hydrodynamik aus M1 und der GZ-Kurve des Rumpfnetzes. `flat` und `RED` sind je Punkt auf höchste Fahrt optimiert.

## Testboot mit 1,80-m-Kiel gegen die gemessene Polare

Yachting World 1/1995, 6 bis 7 kn Wind. **14 von 14 Punkten liegen höchstens 10 % neben dem gerechneten Band (8 von 14 gegen die Bandmitte 6,5 kn; mittlere Abweichung dort -2.9 %).**

| TWA | gemessen kn | 6 kn | 6,5 kn | 7 kn | Δ zu 6,5 kn % | Abstand zum Band % | ok |
|--:|--:|--:|--:|--:|--:|--:|:-:|
| 51 | 4.92 | 5.23 | 5.51 | 5.74 | +11.9 | +6.3 | ja |
| 60 | 5.20 | 5.50 | 5.74 | 5.98 | +10.4 | +5.7 | ja |
| 70 | 5.35 | 5.62 | 5.87 | 6.08 | +9.7 | +5.0 | ja |
| 80 | 5.62 | 5.62 | 5.88 | 6.08 | +4.5 | +0.0 | ja |
| 90 | 5.78 | 5.52 | 5.77 | 6.00 | -0.3 | +0.0 | ja |
| 100 | 5.63 | 5.30 | 5.56 | 5.79 | -1.2 | +0.0 | ja |
| 110 | 5.29 | 4.96 | 5.21 | 5.46 | -1.5 | +0.0 | ja |
| 120 | 5.07 | 4.50 | 4.76 | 5.02 | -6.1 | -0.9 | ja |
| 130 | 4.65 | 4.00 | 4.26 | 4.51 | -8.5 | -3.0 | ja |
| 140 | 4.36 | 3.55 | 3.81 | 4.06 | -12.7 | -7.0 | ja |
| 150 | 4.13 | 3.25 | 3.51 | 3.75 | -15.1 | -9.2 | ja |
| 160 | 3.82 | 3.06 | 3.31 | 3.55 | -13.4 | -7.0 | ja |
| 170 | 3.65 | 2.95 | 3.20 | 3.43 | -12.4 | -6.0 | ja |
| 179 | 3.35 | 2.91 | 3.15 | 3.39 | -5.8 | +0.0 | ja |

## Derselbe Rumpf gegen ein ORC-Zertifikat

Dehler 36 CWS, Zertifikat 03420001HLM. Laut Yachting World hat die 37 denselben Rumpf. Masse, Tiefgang, Moment, Segelflächen und Crewgewicht stehen im Zertifikat, alles andere stammt aus `dehler37_18.toml`. Nichts ist angepasst. **24 von 35 Punkten innerhalb 5 %, 32 innerhalb 10 %, im Mittel +1.7 %.** Je Feld: gerechnet / ORC (Δ %).

| TWS | Kreuzkurs | 52° | 60° | 75° | 90° |
|--:|--:|--:|--:|--:|--:|
| 6 | 4.84 / 4.34 (+11.5) | 5.15 / 4.76 (+8.3) | 5.37 / 5.06 (+6.1) | 5.51 / 5.30 (+4.0) | 5.39 / 5.41 (-0.3) |
| 8 | 5.68 / 5.06 (+12.3) | 6.06 / 5.64 (+7.5) | 6.24 / 5.96 (+4.7) | 6.36 / 6.23 (+2.2) | 6.25 / 6.47 (-3.4) |
| 10 | 6.31 / 5.65 (+11.8) | 6.57 / 6.34 (+3.6) | 6.68 / 6.62 (+0.9) | 6.77 / 6.84 (-1.1) | 6.70 / 7.10 (-5.7) |
| 12 | 6.59 / 6.19 (+6.5) | 6.87 / 6.81 (+0.8) | 6.95 / 7.00 (-0.7) | 7.02 / 7.16 (-1.9) | 6.99 / 7.39 (-5.5) |
| 14 | 6.72 / 6.41 (+4.8) | 7.00 / 7.04 (-0.6) | 7.11 / 7.22 (-1.5) | 7.24 / 7.39 (-2.0) | 7.22 / 7.53 (-4.1) |
| 16 | 6.85 / 6.49 (+5.5) | 7.10 / 7.13 (-0.4) | 7.24 / 7.33 (-1.2) | 7.42 / 7.58 (-2.1) | 7.45 / 7.68 (-3.0) |
| 20 | 6.97 / 6.49 (+7.4) | 7.27 / 7.17 (+1.3) | 7.42 / 7.40 (+0.3) | 7.69 / 7.79 (-1.3) | 7.84 / 8.13 (-3.5) |

Hoch am Wind ist das Modell zu schnell. Kraftbilanz bei 10 kn, 42° (6.31 kn Fahrt, 17° Krängung, `flat` 1.00, `RED` 1.15):

| Komponente | längs N | nach Lee N | krängend N·m |
|---|---:|---:|---:|
| Segel | 1015 | 3029 | 22025 |
| Windwiderstand Rumpf | -90 | 39 | 287 |
| Reibung Rumpf | -274 | 0 | 0 |
| Reibung Anhänge | -131 | 0 | 0 |
| Restwiderstand | -442 | 0 | 0 |
| Induzierter Widerstand | -78 | 0 | 0 |
| Seitenkraft | 0 | -3076 | 2574 |
| Hydrostatik | 0 | 0 | -22321 |
| Stabilitätsverlust Fahrt | 0 | 0 | 4023 |
| Crew | 0 | 0 | -6581 |
| Munk-Moment Rumpf (abgeschaltet) | 0 | 0 | 0 |
| **Summe** | 0 | -8 | 6 |

Überschüssiger Vortrieb, wenn das Boot auf die ORC-Fahrt gebremst wird (Kreuzkurs):

| TWS | ORC kn | Überschuss N |
|--:|--:|--:|
| 6 | 4.34 | 88 |
| 8 | 5.06 | 174 |
| 10 | 5.65 | 272 |
| 12 | 6.19 | 296 |
| 14 | 6.41 | 310 |
| 16 | 6.49 | 365 |
| 20 | 6.49 | 610 |

## Obrigado: Polare mit Fehlerband

Fahrt in Knoten: Nennwert, darunter das Fehlerband. Es besteht aus der Streuung der unsicheren Eingangsgrößen (90 % der Varianten) und der oben beobachteten Abweichung von Testpolare und ORC-Zertifikat bei ähnlichem Windwinkel. Der Nennwert ist nicht korrigiert. „–“: kein Gleichgewicht.

| TWA | 4 kn | 6 kn | 8 kn | 10 kn | 12 kn | 14 kn | 16 kn | 20 kn | 25 kn |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 35 | **2.7**<br>2.3–2.8 | **4.0**<br>3.5–4.1 | **5.1**<br>4.5–5.1 | **5.8**<br>5.1–5.9 | **6.2**<br>5.4–6.3 | **6.4**<br>5.6–6.5 | **6.5**<br>5.7–6.6 | **6.7**<br>5.8–6.8 | **6.8**<br>5.9–6.9 |
| 40 | **3.1**<br>2.7–3.2 | **4.5**<br>4.0–4.5 | **5.5**<br>4.8–5.5 | **6.1**<br>5.4–6.2 | **6.5**<br>5.7–6.5 | **6.6**<br>5.8–6.7 | **6.7**<br>5.9–6.8 | **6.9**<br>6.0–7.0 | **7.0**<br>6.1–7.0 |
| 45 | **3.5**<br>3.1–3.6 | **4.8**<br>4.2–4.9 | **5.8**<br>5.1–5.9 | **6.4**<br>5.6–6.5 | **6.6**<br>5.8–6.7 | **6.8**<br>5.9–6.9 | **6.9**<br>6.0–7.0 | **7.0**<br>6.1–7.1 | **7.1**<br>6.2–7.2 |
| 52 | **3.8**<br>3.4–3.9 | **5.1**<br>4.5–5.3 | **6.0**<br>5.3–6.2 | **6.5**<br>5.8–6.7 | **6.8**<br>6.0–7.0 | **6.9**<br>6.1–7.1 | **7.0**<br>6.2–7.2 | **7.2**<br>6.3–7.4 | **7.2**<br>6.3–7.5 |
| 60 | **4.1**<br>3.6–4.2 | **5.4**<br>4.7–5.5 | **6.2**<br>5.5–6.4 | **6.6**<br>5.9–6.8 | **6.9**<br>6.1–7.0 | **7.0**<br>6.2–7.2 | **7.1**<br>6.3–7.3 | **7.3**<br>6.4–7.5 | **7.5**<br>6.5–7.7 |
| 75 | **4.2**<br>3.8–4.4 | **5.5**<br>5.0–5.7 | **6.4**<br>5.7–6.5 | **6.7**<br>6.1–6.9 | **7.0**<br>6.3–7.2 | **7.2**<br>6.5–7.4 | **7.3**<br>6.6–7.6 | **7.6**<br>6.7–7.8 | **7.7**<br>6.9–8.1 |
| 90 | **4.1**<br>3.9–4.4 | **5.4**<br>5.1–5.8 | **6.2**<br>5.9–6.7 | **6.7**<br>6.3–7.1 | **7.0**<br>6.6–7.4 | **7.2**<br>6.8–7.7 | **7.4**<br>7.0–7.9 | **7.7**<br>7.3–8.3 | **8.0**<br>7.5–8.6 |
| 110 | **3.6**<br>3.6–3.9 | **4.8**<br>4.8–5.2 | **5.7**<br>5.7–6.2 | **6.4**<br>6.3–6.9 | **6.7**<br>6.7–7.2 | **7.0**<br>7.0–7.5 | **7.2**<br>7.2–7.8 | **7.7**<br>7.6–8.3 | **8.2**<br>8.0–8.8 |
| 120 | **3.2**<br>3.1–3.5 | **4.4**<br>4.4–4.9 | **5.3**<br>5.3–5.9 | **6.1**<br>6.0–6.7 | **6.5**<br>6.5–7.2 | **6.9**<br>6.8–7.5 | **7.1**<br>7.0–7.8 | **7.5**<br>7.5–8.3 | **8.1**<br>8.0–9.0 |
| 135 | **2.5**<br>2.5–2.9 | **3.7**<br>3.7–4.3 | **4.6**<br>4.6–5.4 | **5.4**<br>5.4–6.3 | **6.1**<br>6.0–7.0 | **6.5**<br>6.5–7.5 | **6.9**<br>6.8–7.9 | **7.4**<br>7.3–8.5 | **8.0**<br>7.9–9.3 |
| 150 | **2.1**<br>2.1–2.5 | **3.2**<br>3.2–3.8 | **4.2**<br>4.1–4.9 | **5.0**<br>4.9–5.9 | **5.7**<br>5.6–6.8 | **6.3**<br>6.2–7.5 | **6.7**<br>6.6–7.9 | **7.2**<br>7.2–8.6 | **7.9**<br>7.8–9.4 |
| 165 | **2.0**<br>1.9–2.3 | **3.0**<br>2.9–3.4 | **3.9**<br>3.9–4.5 | **4.7**<br>4.7–5.5 | **5.4**<br>5.4–6.3 | **6.1**<br>6.0–7.1 | **6.5**<br>6.5–7.6 | **7.1**<br>7.1–8.3 | **7.8**<br>7.7–9.1 |
| 180 | **1.9**<br>1.9–2.2 | **2.9**<br>2.9–3.3 | **3.8**<br>3.8–4.3 | **4.6**<br>4.6–5.3 | **5.3**<br>5.3–6.1 | **6.0**<br>5.9–6.9 | **6.5**<br>6.5–7.4 | **7.1**<br>7.0–8.1 | **7.8**<br>7.7–9.0 |

Krängung und Segel im Nennfall (Grad / `flat` / `RED`; RED 2 = voll, 1 = kleinste Fock, 0,8 = Groß auf 64 % Fläche):

| TWA | 10 kn | 16 kn | 25 kn |
|--:|--:|--:|--:|
| 40 | 20° / 0.95 / 2.00 | 30° / 0.71 / 2.00 | 31° / 0.68 / 0.64 |
| 60 | 18° / 1.00 / 2.00 | 30° / 0.82 / 2.00 | 33° / 0.53 / 1.01 |
| 90 | 10° / 1.00 / 2.00 | 21° / 1.00 / 2.00 | 33° / 0.86 / 1.01 |
| 135 | 2° / 1.00 / 2.00 | 5° / 1.00 / 2.00 | 15° / 1.00 / 2.00 |

## Was die Unsicherheit ausmacht

Änderung der Fahrt in Prozent, wenn eine Größe allein auf ihre untere / obere Grenze gesetzt wird.

| Größe | Nennwert | Bereich | Grund | 6 kn, 45° | 12 kn, 45° | 20 kn, 45° | 12 kn, 90° | 20 kn, 135° |
|---|--:|:-:|---|:-:|:-:|:-:|:-:|:-:|
| Aufrichtendes Moment, kg·m je Grad | 145.7 | 135 bis 155 | drei Vermessungen 149 bis 152, Flügelkiel unvermessen | +0.2 / -0.2 | -0.9 / +0.6 | -0.9 / +0.8 | -0.1 / +0.1 | -0.0 / +0.0 |
| BWL, m | 3.04 | 2.9 bis 3.2 | aus der Zeichnung ±5 % | +0.0 / -0.1 | +0.8 / -1.2 | +1.0 / -1.2 | +0.1 / -0.2 | +0.0 / -0.0 |
| Flügelkiel, Spannweitenfaktor | 1.15 | 1 bis 1.31 | wirkungslos bis theoretisches Optimum | -0.9 / +0.7 | -0.1 / +0.1 | -0.1 / +0.1 | -0.0 / +0.0 | -0.0 / +0.0 |
| Masse, kg | 6300 | 5800 bis 6900 | fast leer bis Urlaubsbeladung | +0.8 / -0.9 | +0.1 / -0.2 | -0.1 / +0.0 | +0.7 / -0.6 | +1.0 / -1.0 |

64 Varianten, in denen alle vier Größen gleichzeitig und gleichverteilt schwanken (Halton-Folge), streuen höchstens ±2.9 %. Der größere Teil des Bands kommt also aus der Modellabweichung. Nicht enthalten sind Seegang, Bewuchs, Segelzustand und Rudergänger; ihr Einfluss ist hier nicht beziffert.

## Kontrolle in sechs Freiheitsgraden

Dieselbe Obrigado mit Rumpfnetz sowie Kiel und Ruder als Streifen, frei gerechnet mit Autopilot aus der Ruhe, gleiche Segelstellung.

| TWS | TWA | stationär kn | 6 DOF kn | Δ % | Krängung ° stationär / 6 DOF | Abdrift ° |
|--:|--:|--:|--:|--:|--:|--:|
| 6 | 45 | 4.82 | 4.71 | -2.2 | 7.3 / 6.9 | 2.7 |
| 12 | 45 | 6.61 | 6.48 | -2.0 | 27.7 / 26.8 | 3.7 |
| 20 | 45 | 7.01 | 6.91 | -1.5 | 30.4 / 30.3 | 4.1 |
| 12 | 90 | 6.97 | 6.95 | -0.3 | 13.0 / 12.7 | 1.6 |
| 20 | 135 | 7.35 | 7.34 | -0.1 | 8.3 / 8.3 | 0.9 |

## Dateien für Routing

`polars/obrigado.csv` (Nennwert), `polars/obrigado_low.csv` und `polars/obrigado_high.csv` (Rand des Bands). Semikolon-Tabelle, TWA in Grad je Zeile, TWS in Knoten auf 10 m Höhe je Spalte. 0 = nicht segelbar.
