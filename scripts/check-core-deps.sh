#!/usr/bin/env bash
# Le crate `core` ne doit dépendre d'aucun crate (donc d'aucun client RPC).
# `cargo tree -p core` doit afficher une seule ligne : `core` lui-même.
set -euo pipefail
tree=$(cargo tree -p core -e normal,build --prefix none)
echo "$tree"
if [ "$(printf '%s\n' "$tree" | grep -c .)" -ne 1 ]; then
  echo "core a des dépendances : interdit (aucun client RPC dans core)." >&2
  exit 1
fi
