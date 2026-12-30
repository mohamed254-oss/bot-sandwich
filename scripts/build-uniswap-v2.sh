#!/usr/bin/env bash
# Compile Uniswap v2-core (commit figé) avec solc 0.5.16, comme en production
# (optimiseur, 999999 runs). Le code Uniswap (GPL-3.0) n'est pas copié dans le
# dépôt : il est téléchargé dans .cache/.
#
# ADR-001 §7 : les fixtures d'oracle utilisent un pool à FRAIS NULS. Seule
# modification du code officiel : `amountIn.mul(3)` devient `amountIn.mul(0)` dans
# UniswapV2Pair.swap (les deux lignes du calcul de k). Rien d'autre ne change.
# Le code officiel non modifié (0,3 %) est compilé à part, pour le test des frais.
# Compile aussi les bancs oracle/SandwichLab{,Frais}.sol avec solc 0.8.28.
# Sorties : .cache/uniswap-v2/{out,out-frais}/{UniswapV2Factory,ERC20}.bin,
# .cache/oracle/{SandwichLab,SandwichLabFrais}.bin
set -euo pipefail
cd "$(dirname "$0")/.."
COMMIT=6a9e7c97860676e0992f22a49665760444c1cdf5
CACHE=.cache/uniswap-v2
SOLC=.cache/solc/solc-0.5.16
mkdir -p "$CACHE" .cache/solc

if [ ! -x "$SOLC" ]; then
  curl -fsSL -o "$SOLC" \
    https://github.com/ethereum/solidity/releases/download/v0.5.16/solc-static-linux
  chmod +x "$SOLC"
fi

if [ ! -d "$CACHE/v2-core/.git" ]; then
  git clone -q https://github.com/Uniswap/v2-core.git "$CACHE/v2-core"
fi
git -C "$CACHE/v2-core" checkout -q -f "$COMMIT"

rm -rf "$CACHE/out" "$CACHE/out-frais"
compile_v2() {
  "$SOLC" --optimize --optimize-runs 999999 --evm-version istanbul --bin \
    --overwrite -o "$1" \
    "$CACHE/v2-core/contracts/UniswapV2Factory.sol" \
    "$CACHE/v2-core/contracts/test/ERC20.sol" >/dev/null
}
# Code officiel non modifié (0,3 %), pour le seul test d'intégration des frais.
compile_v2 "$CACHE/out-frais"

PAIR="$CACHE/v2-core/contracts/UniswapV2Pair.sol"
sed -i 's/amount0In\.mul(3)/amount0In.mul(0)/; s/amount1In\.mul(3)/amount1In.mul(0)/' "$PAIR"
[ "$(grep -c 'In\.mul(0)' "$PAIR")" -eq 2 ] || { echo "patch frais nuls non appliqué" >&2; exit 1; }

compile_v2 "$CACHE/out"

SOLC08=.cache/solc/solc-0.8.28
if [ ! -x "$SOLC08" ]; then
  curl -fsSL -o "$SOLC08" \
    https://github.com/ethereum/solidity/releases/download/v0.8.28/solc-static-linux
  chmod +x "$SOLC08"
fi
"$SOLC08" --optimize --via-ir --bin --overwrite -o .cache/oracle \
  oracle/SandwichLab.sol oracle/SandwichLabFrais.sol >/dev/null
ls "$CACHE/out/UniswapV2Factory.bin" "$CACHE/out/ERC20.bin" .cache/oracle/SandwichLab.bin \
  "$CACHE/out-frais/UniswapV2Factory.bin" .cache/oracle/SandwichLabFrais.bin
