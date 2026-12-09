#!/usr/bin/env bash
# Vérifie qu'Anvil démarre et mine un bloc. Usage : scripts/anvil-smoke.sh
set -euo pipefail
PORT="${ANVIL_PORT:-8545}"
anvil --port "$PORT" --silent &
pid=$!
trap 'kill $pid 2>/dev/null' EXIT
for _ in $(seq 1 20); do
  cast block-number --rpc-url "http://127.0.0.1:$PORT" >/dev/null 2>&1 && break
  sleep 0.5
done
before=$(cast block-number --rpc-url "http://127.0.0.1:$PORT")
cast rpc anvil_mine 1 --rpc-url "http://127.0.0.1:$PORT" >/dev/null
after=$(cast block-number --rpc-url "http://127.0.0.1:$PORT")
echo "bloc avant: $before, après: $after"
[ "$after" -eq $((before + 1)) ] && echo "Anvil OK"
