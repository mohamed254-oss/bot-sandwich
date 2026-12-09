//! Étape `execute()` : agit sur la meilleure opportunité.
//!
//! Stub : n'envoie jamais rien.

use sandwich_core::{ExecutionOutcome, Executor, RankedOpportunity, Result};

/// Exécuteur par défaut (stub, aucune transaction envoyée).
#[derive(Debug, Default, Clone, Copy)]
pub struct StubExecutor;

impl Executor for StubExecutor {
    fn execute(&self, _best: Option<&RankedOpportunity>) -> Result<ExecutionOutcome> {
        Ok(ExecutionOutcome::Skipped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandwich_core::{Opportunity, PendingTx};

    #[test]
    fn skips_without_opportunity() {
        assert_eq!(
            StubExecutor.execute(None).unwrap(),
            ExecutionOutcome::Skipped
        );
    }

    #[test]
    fn stub_never_submits() {
        let best = RankedOpportunity {
            opportunity: Opportunity {
                target: PendingTx {
                    hash: "0x01".into(),
                },
                estimated_profit_wei: 10,
            },
            score: 10,
        };
        assert_eq!(
            StubExecutor.execute(Some(&best)).unwrap(),
            ExecutionOutcome::Skipped
        );
    }
}
