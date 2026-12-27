# SailSim

6-DOF-Simulation einer Segelyacht in Rust, nativ und als WASM.
Stand: **M1** gegen Python-VPP verifiziert (YD-41, Groß + Fock). **M2** (Rumpfnetz)
läuft, das GZ-Kriterium ist aber noch nicht erfüllt, siehe docs/validierung.md.
**M3** (Kiel und Ruder als Streifen, 6 DOF, Autopilot) läuft; 19 von 24 Punkten erfüllen
das Kriterium. **M4** (Segelstreifen, Trimmoptimierer, Halse) passt hart am Wind, ist raumschots
aber bis 26 % zu schnell. **M5** (Oberfläche im Browser) läuft.
**M6** (Obrigado, Dehler 37 mit Flügelkiel): 13 von 14 Punkten der Testpolare erfüllt, Propeller, Welle und Bugstrahltunnel eingerechnet, Polare mit Fehlerband für Routing in `polars/`.
**M7** (Seegang): Bewegungen treffen Capytaine auf 2 %. Der Zusatzwiderstand liegt mit eigenen Wellen, tiefem Eintauchen und Fahrt in den Wellenkräften nah an zwei im Schlepptank gemessenen Yachten.
**Polaren für Routing**: Fahrt der Obrigado für acht Segelgarderoben über Wind und Seegang, als JSON, SQLite und CSV, siehe [polars/README.md](polars/README.md).
Dazu Strömung, Bindereffs im Groß, Rollfock und für die Obrigado ein Code 0 (nicht validiert, siehe `docs/validierung.md`).

```bash
scripts/fetch_orc.sh                 # ORC-Tabellen laden (nicht im Repo, siehe THIRD_PARTY.md)
cargo test --workspace
cargo run --release -p sim-cli -- report                    # Vergleich aller 24 Punkte
cargo run --release -p sim-cli -- report-m2                 # Rumpfnetz: Schwimmlage, GZ, Polare
cargo run --release -p sim-cli -- report-m3                 # 6 DOF: Polare, Rollen, Drehkreis, Wende
cargo run --release -p sim-cli -- trim-m4                   # Segeltrimm optimieren (1 min)
cargo run --release -p sim-cli -- report-m4                 # Segelstreifen: Polare, Wende, Halse
cargo run --release -p sim-cli -- report-m6                 # Dehler 37, Obrigado, schreibt polars/ (1 min)
cargo run --release -p sim-cli -- report-m7                 # Seegang: Bewegungen, Zusatzwiderstand, Fahrt (2 min)
scripts/fetch_orc_flying.sh && cargo run --release -p sim-cli -- polars   # Polaren für Routing (10 s)
python3 tools/polar_db.py build                              # daraus SQLite und CSV
cargo run --release -p sim-cli -- balance 14 52 0.80 2      # Kraftbilanz: TWS TWA flat RED
cargo run --release -p sim-cli -- series 14 52 0.80 2 120   # Zeitreihe als CSV
```

`balance-netz` und `series-netz` rechnen mit Rumpfnetz statt GZ-Kurve,
`balance-6dof` und `series-6dof` zusätzlich mit Kiel- und Ruderstreifen,
`balance-segel` und `series-segel` auch mit Segelstreifen im Grundtrimm.

WASM bauen und gegen die native Zeitreihe prüfen:

```bash
rustup target add wasm32-unknown-unknown
scripts/build_wasm.sh
cargo build --release -p sim-cli && node tools/wasm_compare.mjs
```

Oberfläche starten (nach `build_wasm.sh`):

```bash
cd web && npm ci
npm run dev                          # http://localhost:5173
npm run build && npm test            # Prüfung im Browser, braucht Playwright und das native Programm
```

Die ORC-Tabellen sind nicht im Build. Die Seite lädt sie beim Start von der Quelle
auf GitHub, lokal aus `data/orc/`. Der Bordserver des Törnplaners liefert die Seite unter `/sailsim/`
und die Tabellen unter `/sailsim/orc/`, damit sie auf See ohne Internet läuft.

Der Törnplaner verlinkt jeden Abschnitt einer Route hierher (`?boot=obrigado#titel=…&i=0&route=…`, Aufbau in
`web/src/route.ts`): Wind, Wellen, Strom und Segel aus dem Plan, daneben Fahrt und Krängung aus Plan und Simulation.
Ist Motor geplant, sind die Segel geborgen und ein Schub hält die geplante Fahrt.
Alles hinter der Raute bleibt im Browser.

Referenzwerte neu erzeugen:

```bash
pip install -r validation/requirements.txt
python validation/generate_reference.py
```

Strahlung und Beugung neu rechnen (nur nach Änderungen an der Rumpfform, je Boot 1 min):

```bash
pip install capytaine==3.1.0 scipy
python tools/seakeeping.py yd41 obrigado
python tools/seakeeping.py --high obrigado                   # Dämpfung für kurze Wellen
python tools/seakeeping.py --waterline obrigado              # Höhe der eigenen Wellen am Rumpf (3 min)
python tools/seakeeping.py --speed obrigado                  # Beugung mit Fahrt (1 min)
cargo run --release -p sim-cli -- wave-drag                  # Zusatzwiderstand für die Polaren (6 min)
```

- [docs/m1_bericht.md](docs/m1_bericht.md): Vergleichsbericht, automatisch erzeugt
- [docs/m2_bericht.md](docs/m2_bericht.md): Rumpfnetz, GZ, Empfindlichkeit
- [docs/m3_bericht.md](docs/m3_bericht.md): 6 DOF, Ruderdruck, Manöver
- [docs/m4_bericht.md](docs/m4_bericht.md): Segelstreifen gegen ORC, Wende, Halse
- [docs/m6_bericht.md](docs/m6_bericht.md): Dehler 37 gegen Messung und ORC, Obrigado mit Fehlerband
- [docs/m7_bericht.md](docs/m7_bericht.md): Seegang
- [docs/validierung.md](docs/validierung.md): Befunde und Setzungen
- [docs/physik.md](docs/physik.md): Gleichungen und Vorzeichen
