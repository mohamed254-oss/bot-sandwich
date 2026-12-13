# oracle

Banc d'essai de l'oracle (bloc 2). `SandwichLab.sol` crée une paire Uniswap v2 neuve
(bytecode officiel v2-core compilé par `scripts/build-uniswap-v2.sh`, solc 0.5.16), joue
achat de tête / victime / vente de queue, et mesure Π par différence de soldes.

```sh
scripts/oracle-lab.sh fixtures/lab/controle.json --check
```

Le code Uniswap (GPL-3.0) n'est pas copié dans le dépôt : il est téléchargé à un commit
figé dans `.cache/`.

Reste à faire, en attente de l'ADR qui définit `(x, y, a, Δx, s)`, `r` et `u` :
le générateur des 200 cas (T1.9) et la conversion d'un cas en appel `play`.
