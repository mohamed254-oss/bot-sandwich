//! Adaptateurs vers la chaîne. Seule crate où `async` et un client RPC sont permis.
//!
//! Aujourd'hui : uniquement des adaptateurs hors ligne, sans dépendance. Le client
//! Anvil arrivera avec sa dépendance, justifiée dans la PR qui l'ajoute.

use sandwich_core::{
    ChainAdapter, DexAdapter, Opportunity, PendingTx, PoolAddress, Reserves, SubmitError,
    Submitter, TxHash,
};

/// DEX hors ligne : ne connaît aucune pool.
#[derive(Debug, Default, Clone, Copy)]
pub struct OfflineDex;

impl DexAdapter for OfflineDex {
    fn reserves(&self, _pool: &PoolAddress) -> Option<Reserves> {
        None
    }
}

/// Chaîne hors ligne : bloc 0, mempool vide.
#[derive(Debug, Default, Clone, Copy)]
pub struct OfflineChain {
    dex: OfflineDex,
}

impl ChainAdapter for OfflineChain {
    fn block_number(&self) -> u64 {
        0
    }

    fn pending_txs(&self) -> Vec<PendingTx> {
        Vec::new()
    }

    fn dex(&self) -> &dyn DexAdapter {
        &self.dex
    }
}

/// Submitter à blanc : refuse toujours, n'envoie jamais rien.
#[derive(Debug, Default, Clone, Copy)]
pub struct DryRunSubmitter;

impl Submitter for DryRunSubmitter {
    fn submit(&self, _opp: &Opportunity) -> Result<TxHash, SubmitError> {
        Err(SubmitError("mode à blanc".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_chain_has_no_pending_tx_and_no_pool() {
        let chain = OfflineChain::default();
        assert_eq!(chain.block_number(), 0);
        assert!(chain.pending_txs().is_empty());
        assert_eq!(chain.dex().reserves(&PoolAddress([1; 20])), None);
    }

    #[test]
    fn dry_run_never_sends() {
        let opp = Opportunity {
            victim: TxHash([1; 32]),
            pool: PoolAddress([1; 20]),
            expected_profit_wei: 1,
            capital_wei: 1,
        };
        assert!(DryRunSubmitter.submit(&opp).is_err());
    }
}

/// Preuve T1.2 : ce code ne compile pas, la CI doit être rouge.
pub fn ne_compile_pas() {
    let x: u8 = "a";
    let _ = x;
}
