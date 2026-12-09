//! Étape `detect()` : repère les opportunités dans la mempool.
//!
//! Stub : ne détecte encore rien.

use sandwich_core::{Detector, Opportunity, PendingTx, Result};

/// Détecteur par défaut (stub).
#[derive(Debug, Default, Clone, Copy)]
pub struct StubDetector;

impl Detector for StubDetector {
    fn detect(&self, _txs: &[PendingTx]) -> Result<Vec<Opportunity>> {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_detects_nothing() {
        let txs = [PendingTx {
            hash: "0x01".into(),
        }];
        assert!(StubDetector.detect(&txs).unwrap().is_empty());
    }
}
