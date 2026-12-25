#!/usr/bin/env bash
# Baut sim-wasm für Node nach tools/pkg. wasm-bindgen-cli muss exakt zur
# Crate-Version in Cargo.lock passen und wird sonst installiert.
set -euo pipefail
cd "$(dirname "$0")/.."
WANT=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"/\1/p')
if [ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $WANT" ]; then
  cargo install wasm-bindgen-cli --version "$WANT" --locked
fi
cargo build --release -p sim-wasm --target wasm32-unknown-unknown
wasm-bindgen --target nodejs --out-dir tools/pkg \
  target/wasm32-unknown-unknown/release/sim_wasm.wasm
