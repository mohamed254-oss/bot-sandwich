# oracle

Banc d'essai de l'oracle (bloc 2). `SandwichLab.sol` crée une paire Uniswap v2 neuve
(v2-core officiel compilé par `scripts/build-uniswap-v2.sh`, solc 0.5.16, frais ramenés
à zéro par une seule modification documentée, ADR-001 §7), joue
achat de tête / victime / vente de queue, et mesure Π par différence de soldes.

```sh
scripts/oracle-lab.sh fixtures/lab/controle.json --check
```

Le code Uniswap (GPL-3.0) n'est pas copié dans le dépôt : il est téléchargé à un commit
figé dans `.cache/`.


Générer les cas (T1.9) et les rejouer sur Anvil (T1.10) :

```sh
scripts/gen-oracle-cases.sh                       # fixtures/oracle/cas-*.json
scripts/oracle-lab.sh fixtures/oracle --check     # 200 Π, comparés à revm
```

Exécuteur revm (`crates/oracle/tests/executeur.rs`, frais nuls) et test des frais
(`crates/oracle/tests/frais.rs`, paire officielle à 0,3 % via `SandwichLabFrais.sol`) :

```sh
scripts/build-uniswap-v2.sh
cargo test -p oracle --release -- --ignored
```
