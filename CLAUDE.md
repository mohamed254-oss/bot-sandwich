# CLAUDE.md

Règles pour toute personne (ou agent) qui travaille dans ce dépôt.

## Architecture

| Chemin | Rôle |
|---|---|
| `crates/core` | Cœur synchrone : types, trait `Strategy`, traits `ChainAdapter` / `DexAdapter` / `Submitter`, doubles de test (`core::doubles`). **Aucune dépendance**, donc aucun client RPC. |
| `crates/adapters` | Implémentations des traits d'adaptateurs. Seul endroit où `async` et un client RPC sont permis. |
| `crates/strategies` | Implémentations de `Strategy` et binaire `bot`. |
| `crates/oracle` | Outillage de l'oracle : simulation revm du banc et générateur des cas (`gen-cases`). Hors chemin d'exécution du bot. |
| `oracle/` | Banc Solidity de l'oracle : rejoue achat / victime / vente sur une vraie paire Uniswap v2 (`scripts/oracle-lab.sh`). |
| `research/` | Notes et notebooks, hors build. |
| `fixtures/` | Données de test figées (`fixtures/anvil/`, `fixtures/oracle/`). |
| `docs/` | Documentation. |
| `adr/` | Décisions d'architecture. Une formule du pricer s'implémente telle qu'écrite dans son ADR. |

Le paquet du cœur s'appelle `core` (`cargo tree -p core`) et s'importe sous le nom
`sandwich_core` pour ne pas masquer la bibliothèque standard.

## Avant chaque commit

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/check-tests.sh
scripts/check-core-deps.sh
```

Le hook pre-commit lance tout ça (`pre-commit install`). Ne jamais le contourner
avec `--no-verify`.

## Règles de code

- **Aucun `unwrap()` hors tests.** Appliqué par clippy (`unwrap_used = "deny"`,
  `allow-unwrap-in-tests` dans `clippy.toml`). Pas de `expect()` pour le contourner
  dans le chemin d'exécution : propager l'erreur ou la transformer en refus.
- **`core` n'a aucune dépendance.** `scripts/check-core-deps.sh` échoue sinon.
- **`async` uniquement dans `adapters`.**
- **Aucune dépendance ajoutée sans justification** dans la description de la PR : pourquoi
  elle est nécessaire maintenant, et pourquoi pas la bibliothèque standard. Pas de
  dépendance « au cas où ».
- **Aucune pool inventée.** La liste blanche est vide tant qu'une pool n'a pas été validée.

## Tests : un test par module, obligatoire

- Chaque module (fichier de `src/` qui contient du code, hors `main.rs`) contient un
  `#[cfg(test)] mod tests` avec au moins un `#[test]`. `scripts/check-tests.sh` fait
  échouer la CI sinon.
- Un test compare à un oracle indépendant : valeur calculée à la main, fixture, simulation.
  Un test dont l'oracle est la fonction testée ne vaut rien.
- Une correction de bug arrive avec un test qui échouait avant la correction.
- Les tests qui ont besoin d'Anvil sont marqués `#[ignore]` et lancés avec
  `cargo test -- --ignored` quand Anvil tourne.

## Branches

Trois préfixes seulement :

```
feat/<description-en-kebab-case>   nouvelle fonctionnalité, outillage, doc
fix/<description-en-kebab-case>    correction de bug
test/<description-en-kebab-case>   tests seuls
```

Une branche par tâche, partie de `main` à jour.

## Commits

- Résumé **à l'impératif, en français**, ≤ 72 caractères. Ex. : `Ajouter le double de test du Submitter`.
- Corps facultatif : le pourquoi, pas le quoi.
- Un commit = un changement cohérent qui compile et passe les tests.

## Règles de `main`

- Pas de push direct sur `main` : merge uniquement via pull request.
- La CI (`rustfmt`, `clippy`, `build + tests`, `anvil replay`) doit être verte pour merger.
- Squash merge, branche supprimée après merge.
- État au 2026-12-13 : GitHub refuse la protection de branche sur ce dépôt privé en plan
  gratuit (HTTP 403). Tant que ce n'est pas réglé, ces règles sont une discipline, pas un
  blocage technique.

## Sécurité

- Jamais de clé privée, de mnémonique ou d'URL RPC payante dans le dépôt. Utiliser
  `.env` (ignoré par git).
- Le développement se fait sur Anvil en local. Toute connexion à un réseau réel passe
  par une revue explicite.
