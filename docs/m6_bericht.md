# M6: Dehler 37 und Obrigado

Erzeugt mit `sailsim report-m6 docs/m6_bericht.md`. Nicht von Hand ändern. Quellen und Annahmen: `boats/*.toml`, Erläuterung in [validierung.md](validierung.md).

Gerechnet wird stationär mit ORC-Segelbeiwerten, der Hydrodynamik aus M1 und der GZ-Kurve des Rumpfnetzes. `flat` und `RED` sind je Punkt auf höchste Fahrt optimiert.

## Testboot mit 1,80-m-Kiel gegen die gemessene Polare

Yachting World 1/1995, 6 bis 7 kn Wind. **13 von 14 Punkten liegen höchstens 10 % neben dem gerechneten Band (9 von 14 gegen die Bandmitte 6,5 kn; mittlere Abweichung dort -4.1 %).**

| TWA | gemessen kn | 6 kn | 6,5 kn | 7 kn | Δ zu 6,5 kn % | Abstand zum Band % | ok |
|--:|--:|--:|--:|--:|--:|--:|:-:|
| 51 | 4.92 | 5.16 | 5.43 | 5.67 | +10.4 | +4.8 | ja |
| 60 | 5.20 | 5.42 | 5.68 | 5.92 | +9.1 | +4.3 | ja |
| 70 | 5.35 | 5.55 | 5.80 | 6.03 | +8.5 | +3.8 | ja |
| 80 | 5.62 | 5.56 | 5.81 | 6.03 | +3.3 | +0.0 | ja |
| 90 | 5.78 | 5.45 | 5.70 | 5.95 | -1.4 | +0.0 | ja |
| 100 | 5.63 | 5.23 | 5.50 | 5.72 | -2.4 | +0.0 | ja |
| 110 | 5.29 | 4.88 | 5.14 | 5.38 | -2.8 | +0.0 | ja |
| 120 | 5.07 | 4.42 | 4.68 | 4.94 | -7.6 | -2.5 | ja |
| 130 | 4.65 | 3.93 | 4.19 | 4.44 | -9.9 | -4.6 | ja |
| 140 | 4.36 | 3.49 | 3.75 | 4.00 | -14.0 | -8.3 | ja |
| 150 | 4.13 | 3.21 | 3.46 | 3.71 | -16.3 | -10.3 | **nein** |
| 160 | 3.82 | 3.02 | 3.27 | 3.51 | -14.4 | -8.2 | ja |
| 170 | 3.65 | 2.92 | 3.16 | 3.39 | -13.4 | -7.0 | ja |
| 179 | 3.35 | 2.88 | 3.12 | 3.35 | -6.9 | +0.0 | ja |

## Derselbe Rumpf gegen ein ORC-Zertifikat

Dehler 36 CWS, Zertifikat 03420001HLM. Laut Yachting World hat die 37 denselben Rumpf. Masse, Tiefgang, Moment, Segelflächen und Crewgewicht stehen im Zertifikat, alles andere stammt aus `dehler37_18.toml`. Nichts ist angepasst. **25 von 35 Punkten innerhalb 5 %, 33 innerhalb 10 %, im Mittel +1.2 %.** Je Feld: gerechnet / ORC (Δ %).

| TWS | Kreuzkurs | 52° | 60° | 75° | 90° |
|--:|--:|--:|--:|--:|--:|
| 6 | 4.76 / 4.34 (+9.8) | 5.09 / 4.76 (+6.9) | 5.30 / 5.06 (+4.8) | 5.45 / 5.30 (+2.8) | 5.32 / 5.41 (-1.6) |
| 8 | 5.62 / 5.06 (+11.1) | 6.02 / 5.64 (+6.7) | 6.19 / 5.96 (+3.9) | 6.31 / 6.23 (+1.3) | 6.20 / 6.47 (-4.2) |
| 10 | 6.27 / 5.65 (+10.9) | 6.54 / 6.34 (+3.2) | 6.66 / 6.62 (+0.5) | 6.74 / 6.84 (-1.4) | 6.67 / 7.10 (-6.0) |
| 12 | 6.57 / 6.19 (+6.1) | 6.85 / 6.81 (+0.6) | 6.94 / 7.00 (-0.9) | 7.01 / 7.16 (-2.1) | 6.97 / 7.39 (-5.7) |
| 14 | 6.69 / 6.41 (+4.4) | 6.98 / 7.04 (-0.8) | 7.10 / 7.22 (-1.7) | 7.23 / 7.39 (-2.2) | 7.21 / 7.53 (-4.3) |
| 16 | 6.83 / 6.49 (+5.2) | 7.09 / 7.13 (-0.6) | 7.23 / 7.33 (-1.4) | 7.41 / 7.58 (-2.3) | 7.44 / 7.68 (-3.2) |
| 20 | 6.96 / 6.49 (+7.2) | 7.25 / 7.17 (+1.1) | 7.41 / 7.40 (+0.1) | 7.67 / 7.79 (-1.5) | 7.83 / 8.13 (-3.7) |

Hoch am Wind ist das Modell zu schnell. Kraftbilanz bei 10 kn, 42° (6.27 kn Fahrt, 16° Krängung, `flat` 1.00, `RED` 1.65):

| Komponente | längs N | nach Lee N | krängend N·m |
|---|---:|---:|---:|
| Segel | 1014 | 3014 | 21899 |
| Windwiderstand Rumpf | -90 | 39 | 286 |
| Reibung Rumpf | -270 | 0 | 0 |
| Reibung Anhänge | -129 | 0 | 0 |
| Restwiderstand | -425 | 0 | 0 |
| Induzierter Widerstand | -79 | 0 | 0 |
| Seitenkraft | 0 | -3061 | 2559 |
| Hydrostatik | 0 | 0 | -22099 |
| Lage und Stabilität in Fahrt | 0 | 0 | 3949 |
| Crew | 0 | 0 | -6588 |
| Munk-Moment Rumpf (abgeschaltet) | 0 | 0 | 0 |
| Propeller, Welle, Bugstrahltunnel | -22 | 0 | 0 |
| **Summe** | 0 | -8 | 6 |

Überschüssiger Vortrieb, wenn das Boot auf die ORC-Fahrt gebremst wird (Kreuzkurs). Propeller und Welle sind schon enthalten, die letzte Spalte zeigt ihren Widerstand:

| TWS | ORC kn | Überschuss N | Propeller und Welle N |
|--:|--:|--:|--:|
| 6 | 4.34 | 76 | 10 |
| 8 | 5.06 | 158 | 14 |
| 10 | 5.65 | 254 | 18 |
| 12 | 6.19 | 275 | 21 |
| 14 | 6.41 | 288 | 23 |
| 16 | 6.49 | 343 | 23 |
| 20 | 6.49 | 588 | 23 |

## Obrigado: Polare mit Fehlerband

Fahrt in Knoten: Nennwert, darunter das Fehlerband. Es besteht aus der Streuung der unsicheren Eingangsgrößen (90 % der Varianten) und der oben beobachteten Abweichung von Testpolare und ORC-Zertifikat bei ähnlichem Windwinkel. Der Nennwert ist nicht korrigiert. „–“: kein Gleichgewicht.

| TWA | 4 kn | 6 kn | 8 kn | 10 kn | 12 kn | 14 kn | 16 kn | 20 kn | 25 kn |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 35 | **2.6**<br>2.2–2.6 | **3.9**<br>3.4–4.0 | **5.0**<br>4.4–5.0 | **5.7**<br>5.1–5.7 | **6.1**<br>5.4–6.2 | **6.4**<br>5.6–6.4 | **6.5**<br>5.7–6.6 | **6.7**<br>5.8–6.8 | **6.8**<br>5.9–6.9 |
| 40 | **3.0**<br>2.6–3.1 | **4.3**<br>3.8–4.4 | **5.4**<br>4.8–5.4 | **6.1**<br>5.4–6.1 | **6.4**<br>5.7–6.5 | **6.6**<br>5.8–6.6 | **6.7**<br>5.9–6.8 | **6.9**<br>6.0–6.9 | **6.9**<br>6.1–7.0 |
| 45 | **3.3**<br>2.9–3.4 | **4.7**<br>4.1–4.8 | **5.7**<br>5.0–5.8 | **6.3**<br>5.6–6.4 | **6.6**<br>5.8–6.7 | **6.7**<br>5.9–6.9 | **6.9**<br>6.0–7.0 | **7.0**<br>6.2–7.1 | **7.1**<br>6.2–7.2 |
| 52 | **3.7**<br>3.3–3.8 | **5.0**<br>4.4–5.1 | **6.0**<br>5.3–6.1 | **6.5**<br>5.8–6.6 | **6.7**<br>6.0–6.9 | **6.9**<br>6.1–7.1 | **7.0**<br>6.2–7.2 | **7.1**<br>6.3–7.4 | **7.2**<br>6.4–7.4 |
| 60 | **3.9**<br>3.5–4.0 | **5.2**<br>4.7–5.4 | **6.1**<br>5.5–6.3 | **6.6**<br>5.9–6.8 | **6.9**<br>6.2–7.0 | **7.0**<br>6.3–7.2 | **7.1**<br>6.4–7.3 | **7.3**<br>6.5–7.5 | **7.4**<br>6.5–7.7 |
| 75 | **4.1**<br>3.7–4.2 | **5.4**<br>4.9–5.6 | **6.3**<br>5.7–6.5 | **6.7**<br>6.1–6.9 | **7.0**<br>6.4–7.2 | **7.1**<br>6.5–7.4 | **7.3**<br>6.6–7.6 | **7.5**<br>6.8–7.8 | **7.7**<br>6.9–8.0 |
| 90 | **4.0**<br>3.8–4.3 | **5.3**<br>5.0–5.7 | **6.1**<br>5.9–6.6 | **6.6**<br>6.4–7.1 | **6.9**<br>6.7–7.4 | **7.2**<br>6.9–7.7 | **7.4**<br>7.1–7.9 | **7.7**<br>7.3–8.3 | **8.0**<br>7.5–8.6 |
| 110 | **3.4**<br>3.4–3.8 | **4.7**<br>4.6–5.1 | **5.6**<br>5.6–6.2 | **6.3**<br>6.2–6.9 | **6.7**<br>6.6–7.3 | **7.0**<br>6.9–7.6 | **7.2**<br>7.1–7.8 | **7.6**<br>7.6–8.4 | **8.1**<br>8.0–8.9 |
| 120 | **3.0**<br>3.0–3.4 | **4.3**<br>4.2–4.8 | **5.2**<br>5.1–5.9 | **6.0**<br>5.9–6.7 | **6.5**<br>6.4–7.2 | **6.8**<br>6.8–7.6 | **7.0**<br>7.0–7.9 | **7.5**<br>7.4–8.4 | **8.1**<br>7.9–9.1 |
| 135 | **2.4**<br>2.4–2.8 | **3.6**<br>3.5–4.2 | **4.5**<br>4.5–5.3 | **5.3**<br>5.3–6.3 | **6.0**<br>6.0–7.1 | **6.5**<br>6.5–7.6 | **6.9**<br>6.8–8.0 | **7.3**<br>7.3–8.6 | **7.9**<br>7.8–9.4 |
| 150 | **2.1**<br>2.0–2.5 | **3.1**<br>3.1–3.8 | **4.1**<br>4.0–4.9 | **4.9**<br>4.8–5.9 | **5.6**<br>5.6–6.8 | **6.2**<br>6.2–7.5 | **6.6**<br>6.6–8.0 | **7.2**<br>7.1–8.7 | **7.9**<br>7.8–9.5 |
| 165 | **1.9**<br>1.9–2.2 | **2.9**<br>2.9–3.4 | **3.8**<br>3.8–4.5 | **4.6**<br>4.6–5.4 | **5.4**<br>5.3–6.3 | **6.0**<br>6.0–7.1 | **6.5**<br>6.5–7.6 | **7.1**<br>7.1–8.4 | **7.8**<br>7.7–9.2 |
| 180 | **1.9**<br>1.8–2.2 | **2.8**<br>2.8–3.3 | **3.7**<br>3.7–4.3 | **4.5**<br>4.5–5.3 | **5.3**<br>5.2–6.1 | **5.9**<br>5.9–6.9 | **6.4**<br>6.4–7.5 | **7.1**<br>7.0–8.2 | **7.7**<br>7.7–9.0 |

Krängung und Segel im Nennfall (Grad / `flat` / `RED`; RED 2 = voll, 1 = kleinste Fock, 0,8 = Groß auf 64 % Fläche):

| TWA | 10 kn | 16 kn | 25 kn |
|--:|--:|--:|--:|
| 40 | 20° / 0.96 / 2.00 | 30° / 0.72 / 2.00 | 31° / 0.68 / 0.64 |
| 60 | 18° / 1.00 / 2.00 | 30° / 0.83 / 2.00 | 33° / 0.53 / 1.01 |
| 90 | 9° / 1.00 / 2.00 | 21° / 1.00 / 2.00 | 33° / 0.86 / 1.01 |
| 135 | 2° / 1.00 / 2.00 | 5° / 1.00 / 2.00 | 15° / 1.00 / 2.00 |

## Was die Unsicherheit ausmacht

Änderung der Fahrt in Prozent, wenn eine Größe allein auf ihre untere / obere Grenze gesetzt wird.

| Größe | Nennwert | Bereich | Grund | 6 kn, 45° | 12 kn, 45° | 20 kn, 45° | 12 kn, 90° | 20 kn, 135° |
|---|--:|:-:|---|:-:|:-:|:-:|:-:|:-:|
| Aufrichtendes Moment, kg·m je Grad | 145.7 | 135 bis 155 | drei Vermessungen 149 bis 152, Flügelkiel unvermessen | +0.2 / -0.2 | -0.9 / +0.6 | -0.9 / +0.8 | -0.1 / +0.1 | -0.0 / +0.0 |
| BWL, m | 3.04 | 2.9 bis 3.2 | aus der Zeichnung ±5 % | -0.0 / -0.1 | +0.8 / -1.2 | +1.0 / -1.2 | +0.1 / -0.2 | +0.0 / -0.0 |
| Flügelkiel, Spannweitenfaktor | 1.15 | 1 bis 1.31 | wirkungslos bis theoretisches Optimum | -0.9 / +0.7 | -0.1 / +0.1 | -0.1 / +0.1 | -0.0 / +0.0 | -0.0 / +0.0 |
| Masse, kg | 6300 | 5800 bis 6900 | fast leer bis Urlaubsbeladung | +0.6 / -0.7 | +0.1 / -0.1 | -0.1 / +0.1 | +0.6 / -0.6 | +0.9 / -1.0 |
| Propellernabe, m | 0.0875 | 0.055 bis 0.12 | Faltpropeller bis Obergrenze der ORC | +0.8 / -1.1 | +0.2 / -0.3 | +0.1 / -0.1 | +0.1 / -0.1 | +0.1 / -0.1 |

64 Varianten, in denen alle fünf Größen gleichzeitig und gleichverteilt schwanken (Halton-Folge), streuen höchstens ±3.2 %. Der größere Teil des Bands kommt also aus der Modellabweichung. Nicht enthalten sind Seegang, Bewuchs, Segelzustand und Rudergänger; ihr Einfluss ist hier nicht beziffert.

## Propeller, Welle und Bugstrahltunnel

Widerstandsfläche nach ORC (Welle, Propeller) und Stuntz (Tunnel), Widerstand bei 6 kn, dazu die Fahrt in Knoten und die Änderung in Prozent gegen das Boot ohne beides.

| Fall | Fläche cm² | N bei 6 kn | 6 kn, 45° | 12 kn, 45° | 20 kn, 45° | 12 kn, 90° | 20 kn, 135° |
|---|--:|--:|--:|--:|--:|--:|--:|
| ohne beides | 0 | 0 | 4.82 (+0.0) | 6.61 (+0.0) | 7.01 (+0.0) | 6.97 (+0.0) | 7.35 (+0.0) |
| nur Welle und Drehflügelpropeller | 63 | 31 | 4.70 (-2.4) | 6.58 (-0.5) | 6.99 (-0.3) | 6.95 (-0.3) | 7.33 (-0.3) |
| nur Bugstrahltunnel | 19 | 9 | 4.78 (-0.7) | 6.60 (-0.2) | 7.01 (-0.1) | 6.96 (-0.1) | 7.35 (-0.1) |
| **beides (Obrigado)** | 82 | 40 | 4.67 (-3.1) | 6.57 (-0.7) | 6.98 (-0.4) | 6.94 (-0.4) | 7.33 (-0.3) |
| zum Vergleich: Festpropeller, blockiert | 220 | 107 | 4.43 (-8.0) | 6.49 (-1.8) | 6.94 (-1.0) | 6.90 (-1.1) | 7.28 (-0.9) |

## Kontrolle in sechs Freiheitsgraden

Dieselbe Obrigado mit Rumpfnetz sowie Kiel und Ruder als Streifen, frei gerechnet mit Autopilot aus der Ruhe, gleiche Segelstellung.

| TWS | TWA | stationär kn | 6 DOF kn | Δ % | Krängung ° stationär / 6 DOF | Abdrift ° |
|--:|--:|--:|--:|--:|--:|--:|
| 6 | 45 | 4.67 | 4.58 | -1.9 | 7.0 / 6.7 | 2.7 |
| 12 | 45 | 6.57 | 6.44 | -2.0 | 27.8 / 26.6 | 3.6 |
| 20 | 45 | 6.99 | 6.89 | -1.3 | 30.3 / 29.9 | 3.8 |
| 12 | 90 | 6.94 | 6.92 | -0.3 | 13.0 / 12.6 | 1.5 |
| 20 | 135 | 7.33 | 7.31 | -0.2 | 8.3 / 8.3 | 0.8 |

## Dateien für Routing

`polars/obrigado.csv` (Nennwert), `polars/obrigado_low.csv` und `polars/obrigado_high.csv` (Rand des Bands). Semikolon-Tabelle, TWA in Grad je Zeile, TWS in Knoten auf 10 m Höhe je Spalte. 0 = nicht segelbar.
