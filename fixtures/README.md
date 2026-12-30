# fixtures

Données de test figées, utilisées comme oracles indépendants du code testé.

- `anvil/bloc-1.json` : hash attendus du rejeu Anvil (`scripts/anvil-replay.sh`).
- `lab/controle.json` : deux cas du banc Uniswap v2 (`scripts/oracle-lab.sh`) dont les
  valeurs attendues ont été calculées à la main avec `out = in·R_out / (R_in + in)` (frais nuls).
- `controle-manuel.json` : les 10 cas de contrôle du gate J2, calculés swap par swap par le
  gestionnaire (USD, Π arrondi à 9 décimales). En cas d'écart, ne pas ajuster le pricer.
- `frais/controle.json` : deux cas sur la paire officielle à 0,3 %, calculés à la main avec
  `out = in·997·R_out / (R_in·1000 + in·997)`. Hors oracle de formule (ADR-001 §7).
- `oracle/cas-000.json` … `cas-199.json` (T1.9) : cas `(x, y, a, Δx, s)` générés par
  simulation revm (`scripts/gen-oracle-cases.sh`, seed 20261213), jamais par la formule.
  Pool à produit constant **à frais nuls** (ADR-001 §7). Notations de l'annexe A :
  `r = a/x`, `u = Δx/x`. La victime exige `min_out = (1 − s) × out_sans_sandwich`.
  Montants entiers bruts : 1 USD = 1e18 unités.
  Schéma : struct `Case` de `crates/oracle/src/cases.rs` (champs inconnus refusés),
  invariants vérifiés par `cargo test -p oracle --test fixtures`.
  - 180 cas `normal` et 20 cas limites : 7 `r_half_s` (r = s/2 exact), 7 `large_u`
    (u de 10 à 10 000), 6 `small_x` (x de 0,001 à 1 USD). Tout tirage où `r > s/2` est rejeté.
- `oracle/pi-anvil.jsonl` (T1.10) : les 200 Π mesurés sur la paire Uniswap v2 à frais nuls
  déployée sur Anvil. Identiques au wei près aux valeurs `revm` des cas.
- Le pricer (T1.11) est comparé à ces fixtures par `cargo test pricer_oracle`.
