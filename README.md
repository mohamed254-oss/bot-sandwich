# bot-sandwich

Bot MEV en Rust, développé et testé sur un nœud [Anvil](https://book.getfoundry.sh/anvil/)
local. Une stratégie implémente le trait `Strategy` : `detect() → rank() → execute()`.

> État actuel : interface et stubs. La liste blanche des pools est vide, le pricer
> n'existe pas encore, aucune transaction n'est envoyée.

## Prérequis

- Rust stable via [rustup](https://rustup.rs). `rust-toolchain.toml` installe `rustfmt`
  et `clippy`.
- Foundry (`anvil`, `cast`) **v1.5.1**, version figée pour que le rejeu soit identique :
  ```sh
  scripts/install-foundry.sh            # installe dans ~/.foundry/bin
  export PATH="$HOME/.foundry/bin:$PATH"
  anvil --version                       # anvil Version: 1.5.1-...
  ```
- [pre-commit](https://pre-commit.com) pour les hooks :
  ```sh
  pip install pre-commit
  pre-commit install
  ```

## Build

```sh
cargo build --workspace
```

## Tests

```sh
cargo test --workspace
scripts/check-tests.sh        # un test par module
scripts/check-core-deps.sh    # `cargo tree -p core` = core seul, aucun client RPC
```

## Lancer

```sh
cargo run -p strategies --bin bot
```

Hors ligne et liste blanche vide : le binaire affiche `opportunités retenues : 0`.

## Anvil en local

Lancer un nœud et miner un bloc à la main :

```sh
anvil --chain-id 31337 --timestamp 1700000000     # nœud sur http://127.0.0.1:8545
cast block-number                                 # 0
cast rpc evm_setNextBlockTimestamp 1700000012
cast rpc anvil_mine 1                             # mine un bloc
cast block 1 -f hash                              # 0x72f7809d…cadd31
```

Rejeu reproductible en une commande :

```sh
scripts/anvil-replay.sh
```

Le script démarre Anvil avec une genèse et un horodatage figés, mine un bloc, compare les
hash des blocs 0 et 1 à `fixtures/anvil/bloc-1.json`, puis arrête Anvil. Mêmes hash à
chaque exécution, sur toute machine avec Anvil v1.5.1. La CI le lance (job `anvil replay`).

## Arborescence

```
.
├── crates/
│   ├── core/          # types, trait Strategy, traits d'adaptateurs, doubles de test
│   ├── adapters/      # implémentations des adaptateurs (async/RPC autorisés ici seulement)
│   └── strategies/    # implémentations de Strategy, binaire `bot`
├── research/          # notes, hors build
├── fixtures/          # données figées (anvil/, oracle/)
├── docs/
├── adr/               # décisions d'architecture
├── scripts/           # check-tests, check-core-deps, install-foundry, anvil-replay
├── .github/workflows/ci.yml
├── .pre-commit-config.yaml
└── CLAUDE.md          # conventions
```

## Contribuer

Voir [CLAUDE.md](CLAUDE.md). Tout passe par une pull request avec CI verte, pas de push
direct sur `main`.
