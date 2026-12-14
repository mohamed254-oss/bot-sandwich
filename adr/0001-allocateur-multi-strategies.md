# ADR-001 — Allocateur multi-stratégies à interface unique

> Texte fourni par le gestionnaire le 2026-12-14, recopié tel quel (mise en forme
> Markdown seulement). L'annexe A est normative pour le pricer.

| Champ | Valeur |
|---|---|
| Numéro | 001 |
| Titre | Allocateur multi-stratégies à interface unique detect() → rank() → execute() |
| Statut | Proposé |
| Date | 2026-12-09 |
| Décideur | Gestionnaire (propriétaire du capital et des seuils) |
| Annexe | A — spécification mathématique du pricer (normative) |

## 2. Contexte

Bot MEV sur Monad (EVM, gas ~0,0007 /tx, blocs sub-seconde). Cible : sandwich sur pools peu profonds, puis arbitrage et liquidations. Équipe : 1 gestionnaire, 1 développeur assisté par IA. Capital : 200 de test, puis 2 000 $ en trois tranches dès la semaine 3. Live fixé à la semaine 3.

## 3. Décision

Construire un allocateur multi-stratégies à interface unique. Exposer trois points d'entrée : detect(), rank() (ordre par EV marginale par dollar déployé, sous contrainte de capacité), execute() (exécution du premier candidat retenu). execute() retourne un refus explicite si le capital est déjà engagé, si le pool est hors liste blanche ou si le kill-switch est armé. Sandwich est la seule stratégie autorisée jusqu'au M7. Isoler chaîne, DEX et soumission derrière ChainAdapter, DexAdapter, Submitter. Interdire au cœur toute dépendance à un client RPC concret.

Le calcul de profit du pricer est normé par l'annexe A.

## 4. Alternatives rejetées

Script mono-stratégie. Rejeté : aucun point d'insertion pour l'arbitrage et les liquidations planifiés. Préférable si la cible restait le sandwich seul, à 200 $ de capital.

Conception couplée à une chaîne. Rejeté : RPC, format de tx et mempool contaminent le cœur ; ajouter une chaîne rouvre chaque stratégie. Préférable si Monad restait la seule chaîne et le délai sous deux semaines.

Notebooks. Rejeté : ni état, ni concurrence, ni rejeu déterministe. Préférable pour trancher une hypothèse de pool en une journée.

## 5. Conséquences positives

- Ajouter une stratégie ou une chaîne ne touche pas le cœur.
- detect(), rank(), execute() se testent isolément ; chaque adaptateur se remplace par un double.

## 6. Conséquences négatives

- L'interface se paie avant le premier revenu. 15 h sur les 50-62 h de capacité développeur avant la semaine 3, soit 24-30 % de cette capacité, sans qu'une transaction ne parte. À 55 /h (hypothèse de valorisation) : 825 investis contre 11 000 $ économisés si réécriture au M12. Seuil de rentabilité : 24-30 % de probabilité de réécriture. L'argument est donc « c'est rentable parce que la réécriture est quasi certaine (~80 %) dès que l'arbitrage arrive au M7 », pas « le coût est marginal ».
- Les trois signatures seront dessinées par une seule stratégie et devront probablement être reprises à l'arrivée de l'arbitrage. L'économie nette est réelle, pas intacte.
- Un seul branchement réel : rank() n'est jamais éprouvé en concurrence avant l'arbitrage.
- Indirection à chaque appel : débogage plus lent.

## 7. Contraintes d'implémentation

- Cœur en Rust, sans async imposé par un client RPC.
- Recherche et calibration des seuils en Python ; le cœur consomme les sorties, jamais l'inverse.
- ChainAdapter (état, envoi brut), DexAdapter (réserves, calldata de swap), Submitter (construction, signature, stratégie de gas).
- Simulation via revm, rejeu local via Anvil, encodage et signatures via alloy.
- Le pricer implémente l'annexe A telle quelle. Aucune dérivation alternative, aucune constante ajoutée sans mise à jour de l'annexe.
- Les fixtures d'oracle utilisent un pool à frais nuls. Le traitement des frais est testé séparément, pas dans l'oracle de formule.
- La définition de « capital engagé » appartient au Risk Engine ; le cœur la consomme, il ne la calcule pas.
- Acceptation : un double satisfait les trois traits et le cœur compile contre lui ; cargo tree -p core n'expose aucun crate RPC en CI ; rank() vérifié sur 10 opportunités dont les rendements marginaux sont inversés à leur profit absolu ; test que execute() refuse dans les trois cas (capital engagé, pool hors liste blanche, kill-switch armé) ; pricer conforme à l'annexe A à 1e-9 sur 200 fixtures.

## 8. Critères de révision

Rouvrir si : (a) l'arbitrage ou les liquidations ne sont pas branchés au M7 ; (b) l'interface change plus de deux fois par mois ; (c) la réécriture du M12 est abandonnée, invalidant l'économie de 200 h ; (d) une deuxième chaîne entre au périmètre et ChainAdapter fuit ; (e) le coût réel de l'interface dépasse 30 h ; (f) les signatures des traits sont refondues pour l'arbitrage, avec coût mesuré.

## Annexe A — Spécification mathématique du pricer (normative)

**Périmètre.** Pools à produit constant, deux actifs, frais nuls. Un actif de cotation x, un actif de base y.

**Notations.** a = montant engagé par le searcher en x. Δx = montant vendu par la victime en x. s = tolérance de slippage de la victime. r = a/x. u = Δx/x.

**Séquence.** Achat du searcher, vente de la victime, revente du searcher.

**Contrainte de non-revert.** La victime doit recevoir au moins (1−s)·y·u/(1+u) :

$$(1+r)(1+r+u) \le \frac{1+u}{1-s}$$

**Profit.** Différence entre la sortie de la revente et l'entrée de l'achat :

$$\boxed{\;\Pi = x\,r\,u\;\frac{2+r+u}{(1+r)^2+ru}\;}$$

**Domaine de validité.** r ≤ r_max(s,u), où r_max est la racine de l'inégalité ci-dessus prise à l'égalité. Pour s et u petits, r_max ≈ s/2. Hors domaine, le pricer retourne None : la victime reverterait.

**Relation de contrôle.** Pour u → 0 et r ≤ 0,1 % :

$$\frac{\Pi}{u} \approx 2xr, \qquad \text{écart relatif} < 0,2\ \%$$

Cette relation sert de test de cohérence interne. Elle se dégrade quand r grandit : à r = 1 %, l'écart atteint 1,5 %.

**Unités.** USD, six décimales, comparaison à 1e-9. Aucun arrondi intermédiaire.

**Hors périmètre, à tester ailleurs.** Frais de swap (0,3 % en v2, couverts par les tests d'intégration), gas, liquidité concentrée v3, routes multi-sauts, rebase de tokens.

**Cas limites normés.** a = 0 → Π = 0. Δx = 0 → Π = 0. r > r_max → None. x ≤ 0 → None.
