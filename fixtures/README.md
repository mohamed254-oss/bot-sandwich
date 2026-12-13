# fixtures

Données de test figées, utilisées comme oracles indépendants du code testé.

- `anvil/bloc-1.json` : hash attendus du rejeu Anvil (`scripts/anvil-replay.sh`).
- `lab/controle.json` : deux cas du banc Uniswap v2 (`scripts/oracle-lab.sh`) dont les
  valeurs attendues ont été calculées à la main avec `getAmountOut` (997/1000).
- `oracle/cas-000.json` … `cas-199.json` (T1.9) : cas `(x, y, a, Δx, s)` générés par
  simulation revm (`scripts/gen-oracle-cases.sh`, seed 20261213), jamais par la formule.
  Schéma : struct `Case` de `crates/oracle/src/cases.rs` (champs inconnus refusés),
  invariants vérifiés par `cargo test -p oracle --test fixtures`.
  - 180 cas `normal` et 20 cas limites : 7 `r_half_s` (r = s/2 exact), 7 `large_u`,
    6 `small_x` (x < 100 000 wei). Tout tirage où `r > s/2` est rejeté.
  - Définitions : `u = Δx/x`, `r = 1 − (out_sans_sandwich/Δx)/(y/x)`,
    `min_out = (1 − s) × out_sans_sandwich`, `a` tiré dans `[1, a_max]`.
- `oracle/pi-anvil.jsonl` (T1.10) : les 200 Π mesurés sur une paire Uniswap v2 déployée
  sur Anvil. Identiques au wei près aux valeurs `revm` des cas.
