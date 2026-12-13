# fixtures

Données de test figées, utilisées comme oracles indépendants du code testé.

- `anvil/bloc-1.json` : hash attendus du rejeu Anvil (`scripts/anvil-replay.sh`).
- `oracle/` : cas `(x, y, a, Δx, s)` générés par simulation (bloc 2, T1.9). Vide pour l'instant.
- `lab/controle.json` : deux cas du banc Uniswap v2 (`scripts/oracle-lab.sh`) dont les
  valeurs attendues ont été calculées à la main avec `getAmountOut` (997/1000).
