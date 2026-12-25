# SailSim

6-DOF-Simulation einer Segelyacht in Rust, nativ und als WASM.
Stand: **M1**, Kern gegen Python-VPP verifiziert (YD-41, Groß + Fock).
Noch nicht enthalten: Rumpfnetz, Kielstreifen, Ruder, Segelstreifen, Seegang, Oberfläche.

```bash
scripts/fetch_orc.sh                 # ORC-Tabellen laden (nicht im Repo, siehe THIRD_PARTY.md)
cargo test --workspace
cargo run --release -p sim-cli -- report                    # Vergleich aller 24 Punkte
cargo run --release -p sim-cli -- balance 14 52 0.80 2      # Kraftbilanz: TWS TWA flat RED
cargo run --release -p sim-cli -- series 14 52 0.80 2 120   # Zeitreihe als CSV
```

WASM bauen und gegen die native Zeitreihe prüfen:

```bash
rustup target add wasm32-unknown-unknown
scripts/build_wasm.sh
cargo build --release -p sim-cli && node tools/wasm_compare.mjs
```

Referenzwerte neu erzeugen:

```bash
pip install -r validation/requirements.txt
python validation/generate_reference.py
```

- [docs/m1_bericht.md](docs/m1_bericht.md): Vergleichsbericht, automatisch erzeugt
- [docs/validierung.md](docs/validierung.md): Befunde und Setzungen
- [docs/physik.md](docs/physik.md): Gleichungen und Vorzeichen
