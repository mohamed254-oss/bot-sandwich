#!/usr/bin/env bash
# Règle du dépôt : un test par module.
# Tout fichier de crates/*/src qui contient du code (`fn`) doit contenir un #[test],
# sauf les points d'entrée de binaires (main.rs) ; un test d'intégration dans
# crates/<crate>/tests/ ne dispense pas un module de ses tests unitaires.
set -euo pipefail
missing=0
while IFS= read -r f; do
  case "$f" in */main.rs) continue ;; esac
  grep -qE '^\s*(pub(\([a-z]+\))? )?(const )?fn ' "$f" || continue
  if ! grep -qE '#\[(tokio::)?test\]' "$f"; then
    echo "Module sans test : $f" >&2
    missing=1
  fi
done < <(find crates -path '*/src/*' -name '*.rs' | sort)
for crate in crates/*/; do
  if ! grep -rqE '#\[(tokio::)?test\]' "$crate"; then
    echo "Crate sans test : $crate" >&2
    missing=1
  fi
done
exit "$missing"
