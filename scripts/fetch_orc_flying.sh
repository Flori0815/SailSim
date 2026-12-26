#!/usr/bin/env bash
# Beiwerte fliegender Vorsegel (Code 0): ORC VPP Documentation 2025, Tab. 5.10, nach
# data/orc/flying.csv. Nur für `sailsim polars` nötig. Nicht einchecken, siehe fetch_orc.sh.
# Braucht pdftotext (poppler-utils).
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p data/orc
PDF=data/orc/vpp2025.pdf
[ -s "$PDF" ] || curl -sSf -o "$PDF" https://orc.org/uploads/files/ORCsy/2025/2025-VPP-Documentation.pdf
{
  echo "# awa, dann cl und cd0 je HHW/HLP 0.500 0.523 0.572 0.675 0.800 0.850, kcl, kcd"
  pdftotext -layout "$PDF" - | awk '/cl_500 cd0_500/ {on=1; next} /TABLE 5.10/ {on=0} on && NF==15 {
    s=$1; for (i=2; i<=NF; i++) s=s "," $i; print s}'
} > data/orc/flying.csv
[ "$(grep -vc '^#' data/orc/flying.csv)" = 22 ] || { echo "Tabelle 5.10 nicht erkannt" >&2; exit 1; }
echo "data/orc/flying.csv geschrieben"
