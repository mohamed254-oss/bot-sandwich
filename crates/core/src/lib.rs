//! Types et traits partagés du pipeline `detect() -> rank() -> execute()`.
//!
//! Chaque étape est un trait, implémenté dans sa propre crate
//! (`sandwich-detect`, `sandwich-rank`, `sandwich-execute`). La fonction
//! [`run_pipeline`] les enchaîne.

use std::fmt;

/// Transaction en attente observée dans la mempool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingTx {
    /// Hash de la transaction (hex, `0x...`).
    pub hash: String,
}

/// Opportunité repérée par l'étape de détection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opportunity {
    /// Transaction cible.
    pub target: PendingTx,
    /// Profit brut estimé, en wei.
    pub estimated_profit_wei: u128,
}

/// Opportunité notée par l'étape de classement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedOpportunity {
    /// Opportunité d'origine.
    pub opportunity: Opportunity,
    /// Score : plus il est haut, plus l'opportunité est prioritaire.
    pub score: u128,
}

/// Résultat d'une exécution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionOutcome {
    /// Rien n'a été envoyé (aucune opportunité, ou mode simulation).
    Skipped,
    /// Bundle envoyé, avec les hash des transactions.
    Submitted(Vec<String>),
}

/// Erreur commune aux trois étapes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipelineError {
    /// Échec de la détection.
    Detect(String),
    /// Échec du classement.
    Rank(String),
    /// Échec de l'exécution.
    Execute(String),
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Detect(m) => write!(f, "detect: {m}"),
            Self::Rank(m) => write!(f, "rank: {m}"),
            Self::Execute(m) => write!(f, "execute: {m}"),
        }
    }
}

impl std::error::Error for PipelineError {}

/// Résultat raccourci du pipeline.
pub type Result<T> = std::result::Result<T, PipelineError>;

/// Étape 1 : repérer les opportunités dans un lot de transactions.
pub trait Detector {
    /// Renvoie les opportunités trouvées dans `txs`.
    fn detect(&self, txs: &[PendingTx]) -> Result<Vec<Opportunity>>;
}

/// Étape 2 : noter et trier les opportunités.
pub trait Ranker {
    /// Renvoie les opportunités triées par score décroissant.
    fn rank(&self, opps: Vec<Opportunity>) -> Result<Vec<RankedOpportunity>>;
}

/// Étape 3 : agir sur la meilleure opportunité.
pub trait Executor {
    /// Exécute `best`, ou ne fait rien si `None`.
    fn execute(&self, best: Option<&RankedOpportunity>) -> Result<ExecutionOutcome>;
}

/// Enchaîne `detect() -> rank() -> execute()` sur un lot de transactions.
pub fn run_pipeline(
    detector: &impl Detector,
    ranker: &impl Ranker,
    executor: &impl Executor,
    txs: &[PendingTx],
) -> Result<ExecutionOutcome> {
    let opps = detector.detect(txs)?;
    let ranked = ranker.rank(opps)?;
    executor.execute(ranked.first())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct OneOpp;
    impl Detector for OneOpp {
        fn detect(&self, txs: &[PendingTx]) -> Result<Vec<Opportunity>> {
            Ok(txs
                .iter()
                .map(|t| Opportunity {
                    target: t.clone(),
                    estimated_profit_wei: 1,
                })
                .collect())
        }
    }

    struct Identity;
    impl Ranker for Identity {
        fn rank(&self, opps: Vec<Opportunity>) -> Result<Vec<RankedOpportunity>> {
            Ok(opps
                .into_iter()
                .map(|o| RankedOpportunity {
                    score: o.estimated_profit_wei,
                    opportunity: o,
                })
                .collect())
        }
    }

    struct Echo;
    impl Executor for Echo {
        fn execute(&self, best: Option<&RankedOpportunity>) -> Result<ExecutionOutcome> {
            Ok(match best {
                Some(b) => ExecutionOutcome::Submitted(vec![b.opportunity.target.hash.clone()]),
                None => ExecutionOutcome::Skipped,
            })
        }
    }

    struct Failing;
    impl Detector for Failing {
        fn detect(&self, _: &[PendingTx]) -> Result<Vec<Opportunity>> {
            Err(PipelineError::Detect("boom".into()))
        }
    }

    #[test]
    fn pipeline_passes_best_to_executor() {
        let txs = [PendingTx {
            hash: "0xabc".into(),
        }];
        let out = run_pipeline(&OneOpp, &Identity, &Echo, &txs).unwrap();
        assert_eq!(out, ExecutionOutcome::Submitted(vec!["0xabc".into()]));
    }

    #[test]
    fn pipeline_skips_when_nothing_detected() {
        let out = run_pipeline(&OneOpp, &Identity, &Echo, &[]).unwrap();
        assert_eq!(out, ExecutionOutcome::Skipped);
    }

    #[test]
    fn pipeline_propagates_errors() {
        let err = run_pipeline(&Failing, &Identity, &Echo, &[]).unwrap_err();
        assert_eq!(err.to_string(), "detect: boom");
    }
}
