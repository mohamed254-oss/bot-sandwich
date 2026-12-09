# bot-sandwich

Bot MEV en Rust, développé et testé sur un nœud [Anvil](https://book.getfoundry.sh/anvil/)
local. Le cœur est un pipeline en trois étapes : `detect() → rank() → execute()`.

> État actuel : les trois étapes sont des stubs qui compilent et sont testés. Aucune
> transaction n'est envoyée.

## Prérequis

- Rust stable (installé via [rustup](https://rustup.rs)). Le fichier `rust-toolchain.toml`
  sélectionne la bonne version et installe `rustfmt` et `clippy`.
- [Foundry](https://book.getfoundry.sh/getting-started/installation) pour `anvil` et `cast` :
  ```sh
  curl -L https://foundry.paradigm.xyz | bash
  foundryup
  ```
- [pre-commit](https://pre-commit.com) (Python) pour les hooks :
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
scripts/check-tests.sh   # vérifie qu'aucune crate n'est sans test
```

## Lancer

```sh
cargo run -p sandwich-bot
```

## Anvil en local

```sh
anvil                              # nœud local sur http://127.0.0.1:8545
cast block-number                  # 0
cast rpc anvil_mine 1              # mine un bloc
cast block-number                  # 1
```

Ou en une commande : `scripts/anvil-smoke.sh` (démarre Anvil, mine un bloc, vérifie, arrête).

## Arborescence

```
.
├── Cargo.toml              # workspace
├── crates/
│   ├── core/               # types, traits, run_pipeline()
│   ├── detect/             # detect()
│   ├── rank/               # rank()
│   ├── execute/            # execute()
│   └── bot/                # binaire `bot`
├── scripts/
│   ├── check-tests.sh      # une crate sans test = CI rouge
│   └── anvil-smoke.sh      # Anvil démarre et mine un bloc
├── .github/workflows/ci.yml
├── .pre-commit-config.yaml
├── CLAUDE.md               # conventions (commits, branches, tests)
└── README.md
```

## Contribuer

Voir [CLAUDE.md](CLAUDE.md) : conventions de commit, nommage des branches, test obligatoire
par module. `main` est protégée, tout passe par une pull request avec CI verte.
