# Polaren der Obrigado für Wetterrouting

| Datei | Inhalt |
|---|---|
| `obrigado.json` | alle Werte, für Browser und Node (0,6 MB komprimiert) |
| `polar.js` | Abfrage dazu: Interpolation, Segelwahl, Seegang, Strom |
| `obrigado.sqlite` | dieselben Werte als Datenbank, nicht im Repo: `python3 tools/polar_db.py build` |
| `csv/` | einzelne Polaren für qtVlm und OpenCPN |
| `obrigado_motion.json` | Rollen, Stampfen und Beschleunigung im Seegang (`sailsim motion`) |
| `obrigado.csv`, `_low`, `_high` | ältere Polare aus M6 mit Fehlerband, ohne Code 0, glattes Wasser |

Online: `https://flori0815.github.io/SailSim/polare/` mit `polar.js`, `obrigado.json` und `obrigado.sqlite`.

## Abfragen

```js
import { loadPolar } from "https://flori0815.github.io/SailSim/polare/polar.js";
const polar = await loadPolar("https://flori0815.github.io/SailSim/polare/obrigado.json");

// Wind und Strom über Grund, Wellen aus der Vorhersage, Kurs durchs Wasser
polar.sail({ wind: { tws: 14, twd: 300 }, current: { drift: 1.5, set: 90 },
             waves: { hs: 1, tp: 5, from: 300 }, track: 350 });
// { sail: "reff1", speed, heel, leeway, sog, cog, heading, tws, twa, over, outside, blocked }

polar.sailTo({ …, cog: 350 });                         // Kurs über Grund vorgeben
polar.at("code0", { tws: 8, twa: 80, hs: 0.5, tp: 3, wave: 80 });   // ein Segel
polar.best({ tws: 14, twa: 60 }, { sails: ["voll", "reff1"] });      // Code 0 nicht an Bord
polar.best({ … }, { limits: { heel: 20, code0Aws: 14 }, waveDrag: 0.5 });
```

```sql
select sail, speed, heel from best  where tws=12 and twa=60 and hs=1 and tp=4 and wave=45;
select sail, speed, heel from polar where tws=12 and twa=60 and hs=1 and tp=4 and wave=45;
```

```bash
python3 tools/polar_db.py export --sail best --hs 1 --tp 4 --wave wind > obrigado_1m.csv
```

## Achsen

- **Segel:** `voll`, `reff1`, `reff1_fock80`, `reff2_fock80`, `reff2_fock60`, `reff2_fock40`, `code0` (volles Groß, Fock
  eingerollt), `fock` (allein)
- **Wind übers Wasser:** 3 bis 35 kn. **TWA:** 30 bis 180°, zum Kurs durchs Wasser
- **Wellen:** Hs 0 bis 4 m, Spitzenperiode 3 bis 11 s, Herkunft 0 bis 180° vom Bug. Das Raster enthält auch
  Kombinationen, die es nicht gibt, etwa 4 m bei 3 s
- **Strom** ist keine Achse. Eine Polare gilt gegenüber dem Wasser. Zuerst wird der Wind umgerechnet, am Ende
  der Strom addiert. Das macht `sail()`. Wer den Wind über Grund einsetzt, liegt um bis zu die Stromstärke daneben

`speed` 0 mit Krängung 90 heißt nicht segelbar. `best` nimmt das schnellste Segel bis 25° Krängung, den Code 0 nur
bis 16 kn scheinbaren Wind und bei 45 bis 110° scheinbarem Winkel. Hält kein Segel die 25° ein, kommt das mit der geringsten Krängung und `over`.

## Wie genau

Herleitung und Prüfung stehen in [docs/validierung.md](../docs/validierung.md#polaren-für-routing). Kurz:

- **Glattes Wasser, Groß und Fock, 6 bis 20 kn:** Modell aus M6, dort mit ORC und eigener Messung verglichen.
  Unter 6 und über 20 kn extrapoliert.
- **Code 0:** ORC-Beiwerte, aber geschätzte Segelmaße. Nicht geprüft.
- **Seegang:** der unsicherste Teil. Der Zusatzwiderstand nach Gerritsma und Beukelman passt bei 16 kn
  und 1 m Welle zur eigenen Zeitsimulation, in höheren Wellen ist er etwa doppelt so groß. `waveDrag` verkleinert ihn. Von der Seite und von achtern wirken Wellen fast nicht,
  Surfen fehlt.
