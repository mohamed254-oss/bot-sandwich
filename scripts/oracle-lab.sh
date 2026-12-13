#!/usr/bin/env bash
# Rejoue des cas sur une vraie paire Uniswap v2 déployée sur Anvil et mesure Π
# par différence de soldes (oracle/SandwichLab.sol).
# Usage : scripts/oracle-lab.sh <cas.json> [--check]
#   <cas.json> : tableau de {x, y, a, dx, min_out} (entiers en chaînes décimales).
#   Sortie : une ligne JSON par cas sur stdout.
#   --check : compare aussi au champ `expect` de chaque cas, code 1 si écart.
set -euo pipefail
cd "$(dirname "$0")/.."
CASES="$1"
CHECK="${2:-}"
PORT="${ANVIL_PORT:-8545}"
RPC="http://127.0.0.1:$PORT"
# Compte 0 d'Anvil, déverrouillé par le nœud : aucune clé privée dans le dépôt.
FROM=0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266
SOLC08=.cache/solc/solc-0.8.28

scripts/build-uniswap-v2.sh >/dev/null
if [ ! -x "$SOLC08" ]; then
  curl -fsSL -o "$SOLC08" \
    https://github.com/ethereum/solidity/releases/download/v0.8.28/solc-static-linux
  chmod +x "$SOLC08"
fi
"$SOLC08" --optimize --via-ir --bin --overwrite -o .cache/oracle oracle/SandwichLab.sol >/dev/null

anvil --port "$PORT" --silent --chain-id 31337 --timestamp 1700000000 \
  --code-size-limit 100000 --gas-limit 100000000 &
pid=$!
trap 'kill $pid 2>/dev/null' EXIT
for _ in $(seq 1 40); do
  cast block-number --rpc-url "$RPC" >/dev/null 2>&1 && break
  sleep 0.25
done

args=$(cast abi-encode "f(bytes,bytes)" \
  "0x$(cat .cache/uniswap-v2/out/UniswapV2Factory.bin)" "0x$(cat .cache/uniswap-v2/out/ERC20.bin)")
lab=$(cast send --rpc-url "$RPC" --unlocked --from "$FROM" --json \
  --create "0x$(cat .cache/oracle/SandwichLab.bin)${args#0x}" | jq -r .contractAddress)

status=0
n=$(jq length "$CASES")
for i in $(seq 0 $((n - 1))); do
  c=$(jq -c ".[$i]" "$CASES")
  get() { jq -r ".$1" <<<"$c"; }
  cast send --rpc-url "$RPC" --unlocked --from "$FROM" "$lab" \
    "play(uint256,uint256,uint256,uint256,uint256)" \
    "$(get x)" "$(get y)" "$(get a)" "$(get dx)" "$(get min_out)" >/dev/null
  mapfile -t r < <(cast call --rpc-url "$RPC" "$lab" "last()(int256,uint256,uint256,uint256,bool)" | awk '{print $1}')
  line=$(jq -nc --arg p "${r[0]}" --arg f "${r[1]}" --arg v "${r[2]}" --arg b "${r[3]}" \
    --argjson rev "${r[4]}" --argjson i "$i" \
    '{case:$i, profit:$p, front_out:$f, victim_out:$v, back_out:$b, victim_reverted:$rev}')
  echo "$line"
  if [ "$CHECK" = "--check" ]; then
    want=$(jq -c '.expect' <<<"$c")
    got=$(jq -c 'del(.case)' <<<"$line")
    if [ "$(jq -S . <<<"$want")" != "$(jq -S . <<<"$got")" ]; then
      echo "cas $i : attendu $want" >&2
      status=1
    fi
  fi
done
exit "$status"
