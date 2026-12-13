#!/usr/bin/env bash
# T1.9 : génère les 200 cas de fixtures/oracle/ par simulation revm, à seed fixe.
# Usage : scripts/gen-oracle-cases.sh [dossier] [seed]
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="${1:-fixtures/oracle}"
scripts/build-uniswap-v2.sh >/dev/null
cargo run -q --release -p oracle --bin gen-cases -- \
  .cache/oracle/SandwichLab.bin \
  .cache/uniswap-v2/out/UniswapV2Factory.bin \
  .cache/uniswap-v2/out/ERC20.bin \
  "$OUT" ${2:+"$2"}
