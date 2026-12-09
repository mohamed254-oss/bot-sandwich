# CLAUDE.md

Règles pour toute personne (ou agent) qui travaille dans ce dépôt.

## Architecture

Workspace Rust, pipeline en trois étapes, une crate par étape :

| Crate | Rôle |
|---|---|
| `crates/core` | Types partagés, traits `Detector` / `Ranker` / `Executor`, `run_pipeline()` |
| `crates/detect` | `detect()` : repère les opportunités dans la mempool |
| `crates/rank` | `rank()` : note et trie les opportunités |
| `crates/execute` | `execute()` : construit et envoie le bundle |
| `crates/bot` | Binaire `bot` qui assemble le pipeline |

Une nouvelle étape ou un nouveau domaine = une nouvelle crate dans `crates/`.

## Avant chaque commit

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/check-tests.sh
```

Le hook pre-commit lance tout ça (`pre-commit install`). Ne jamais le contourner
avec `--no-verify`.

## Tests : obligatoires par module

- Chaque crate contient au moins un `#[test]`. La CI échoue sinon (`scripts/check-tests.sh`).
- Chaque nouveau module (`mod foo;`) arrive avec son bloc `#[cfg(test)] mod tests` dans
  le même fichier, ou des tests d'intégration dans `crates/<crate>/tests/`.
- Une correction de bug arrive avec un test qui échouait avant la correction.
- Les tests qui ont besoin d'Anvil sont marqués `#[ignore]` et lancés avec
  `cargo test -- --ignored` quand Anvil tourne.

## Conventions de commit

Format [Conventional Commits](https://www.conventionalcommits.org/fr/) :

```
<type>(<portée>): <résumé à l'impératif, ≤ 72 caractères>
```

- Types : `feat`, `fix`, `refactor`, `test`, `docs`, `ci`, `chore`, `perf`.
- Portée : le nom de la crate sans préfixe (`core`, `detect`, `rank`, `execute`, `bot`)
  ou `repo` pour ce qui touche tout le dépôt.
- Exemple : `feat(detect): décoder les swaps Uniswap V2`.
- Un commit = un changement cohérent qui compile et passe les tests.

## Nommage des branches

```
<type>/<description-courte-en-kebab-case>
```

- Mêmes types que les commits : `feat/detect-uniswap-v2`, `fix/rank-overflow`,
  `ci/cache-cargo`, `docs/readme-anvil`.
- Une branche par tâche. On part toujours de `main` à jour.

## Règles de `main`

- `main` est protégée : pas de push direct, merge uniquement via pull request.
- La CI (`rustfmt`, `clippy`, `build + tests`) doit être verte pour merger.
- Squash merge, branche supprimée après merge.

## Sécurité

- Jamais de clé privée, de mnémonique ou d'URL RPC payante dans le dépôt. Utiliser
  `.env` (ignoré par git).
- Le développement se fait sur Anvil en local. Toute connexion à un réseau réel passe
  par une revue explicite.
