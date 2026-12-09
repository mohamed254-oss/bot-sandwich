//! Assemblage du pipeline avec les implémentations par défaut.

use sandwich_core::{run_pipeline, ExecutionOutcome, PendingTx, Result};
use sandwich_detect::StubDetector;
use sandwich_execute::StubExecutor;
use sandwich_rank::StubRanker;

/// Lance un tour du pipeline `detect() -> rank() -> execute()`.
pub fn tick(txs: &[PendingTx]) -> Result<ExecutionOutcome> {
    run_pipeline(&StubDetector, &StubRanker, &StubExecutor, txs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_with_stubs_is_skipped() {
        let txs = [PendingTx {
            hash: "0x01".into(),
        }];
        assert_eq!(tick(&txs).unwrap(), ExecutionOutcome::Skipped);
    }
}
