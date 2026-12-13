#!/usr/bin/env bash
# Rejeu local reproductible : démarre Anvil avec une genèse figée, mine un bloc à un
# horodatage figé et compare les hash obtenus à fixtures/anvil/bloc-1.json.
# Usage : scripts/anvil-replay.sh
set -euo pipefail
cd "$(dirname "$0")/.."
FIXTURE=fixtures/anvil/bloc-1.json
PORT="${ANVIL_PORT:-8545}"
RPC="http://127.0.0.1:$PORT"
field() { sed -n "s/.*\"$1\": *\"\{0,1\}\([^\",]*\)\"\{0,1\},\{0,1\}$/\1/p" "$FIXTURE"; }

anvil --port "$PORT" --silent \
  --chain-id "$(field chain_id)" \
  --timestamp "$(field genesis_timestamp)" &
pid=$!
trap 'kill $pid 2>/dev/null' EXIT
for _ in $(seq 1 40); do
  cast block-number --rpc-url "$RPC" >/dev/null 2>&1 && break
  sleep 0.25
done

cast rpc evm_setNextBlockTimestamp "$(field block_1_timestamp)" --rpc-url "$RPC" >/dev/null
cast rpc anvil_mine 1 --rpc-url "$RPC" >/dev/null

status=0
for n in 0 1; do
  got=$(cast block "$n" -f hash --rpc-url "$RPC")
  want=$(field "block_${n}_hash")
  if [ "$got" = "$want" ]; then
    echo "bloc $n : $got OK"
  else
    echo "bloc $n : obtenu $got, attendu $want" >&2
    status=1
  fi
done
[ "$status" -eq 0 ] && echo "Rejeu Anvil reproductible"
exit "$status"
