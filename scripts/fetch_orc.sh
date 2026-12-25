#!/usr/bin/env bash
# Lädt die ORC-Tabellen aus Python-VPP (fester Commit) nach data/orc/.
# Sie werden bewusst nicht eingecheckt: Rechte an den ORC-Daten sind unklar.
set -euo pipefail
cd "$(dirname "$0")/.."
COMMIT=9b9fe8f3f63d902a1df207691109e42932d0a9bb
SRC=third_party/Python-VPP
if [ ! -d "$SRC/.git" ]; then
  git clone --quiet https://github.com/marinlauber/Python-VPP "$SRC"
fi
git -C "$SRC" checkout --quiet "$COMMIT"
mkdir -p data/orc
D="$SRC/src/python_vpp/dat"
cp "$D/orc/main.dat" "$D/orc/jib.dat" "$D/fcdmult.dat" "$D/kheff.dat" "$D/rrk.dat" \
   "$D/ORCi_Drag_Surfaces.csv" data/orc/
echo "ORC-Tabellen liegen in data/orc/ (Commit $COMMIT)"
