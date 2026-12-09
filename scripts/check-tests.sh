#!/usr/bin/env bash
# Vérifie que chaque crate du workspace contient au moins un test.
# Règle du projet : un module sans test ne passe pas la CI.
set -euo pipefail
missing=0
for crate in crates/*/; do
  if ! grep -rqE '#\[(tokio::)?test\]' "$crate"; then
    echo "Aucun test dans $crate" >&2
    missing=1
  fi
done
exit "$missing"
