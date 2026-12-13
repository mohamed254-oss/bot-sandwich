//! Doubles de test : un par trait d'adaptateur.
//!
//! Ils permettent de compiler et tester le cœur et les stratégies sans RPC.

use std::cell::RefCell;

use crate::{
    ChainAdapter, DexAdapter, Opportunity, PendingTx, PoolAddress, Reserves, SubmitError,
    Submitter, TxHash,
};

/// Double de [`DexAdapter`] : réserves fixées à l'avance.
#[derive(Debug, Clone, Default)]
pub struct FakeDex {
    /// Réserves connues, par pool.
    pub pools: Vec<(PoolAddress, Reserves)>,
}

impl DexAdapter for FakeDex {
    fn reserves(&self, pool: &PoolAddress) -> Option<Reserves> {
        self.pools.iter().find(|(p, _)| p == pool).map(|(_, r)| *r)
    }
}

/// Double de [`ChainAdapter`] : bloc et mempool fixés à l'avance.
#[derive(Debug, Clone, Default)]
pub struct FakeChain {
    /// Numéro de bloc renvoyé.
    pub block: u64,
    /// Mempool renvoyée.
    pub pending: Vec<PendingTx>,
    /// DEX renvoyé.
    pub dex: FakeDex,
}

impl ChainAdapter for FakeChain {
    fn block_number(&self) -> u64 {
        self.block
    }

    fn pending_txs(&self) -> Vec<PendingTx> {
        self.pending.clone()
    }

    fn dex(&self) -> &dyn DexAdapter {
        &self.dex
    }
}

/// Double de [`Submitter`] : enregistre les appels et renvoie une réponse fixée.
#[derive(Debug)]
pub struct RecordingSubmitter {
    /// Réponse renvoyée à chaque appel.
    pub answer: Result<TxHash, SubmitError>,
    /// Opportunités reçues, dans l'ordre.
    pub calls: RefCell<Vec<Opportunity>>,
}

impl RecordingSubmitter {
    /// Submitter qui accepte et renvoie `hash`.
    pub fn accepting(hash: TxHash) -> Self {
        Self {
            answer: Ok(hash),
            calls: RefCell::new(Vec::new()),
        }
    }

    /// Submitter qui refuse avec `reason`.
    pub fn failing(reason: &str) -> Self {
        Self {
            answer: Err(SubmitError(reason.to_owned())),
            calls: RefCell::new(Vec::new()),
        }
    }

    /// Nombre d'appels reçus.
    pub fn call_count(&self) -> usize {
        self.calls.borrow().len()
    }
}

impl Submitter for RecordingSubmitter {
    fn submit(&self, opp: &Opportunity) -> Result<TxHash, SubmitError> {
        self.calls.borrow_mut().push(opp.clone());
        self.answer.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_dex_returns_none_for_unknown_pool() {
        let dex = FakeDex {
            pools: vec![(
                PoolAddress([1; 20]),
                Reserves {
                    reserve_in: 10,
                    reserve_out: 20,
                },
            )],
        };
        assert_eq!(dex.reserves(&PoolAddress([2; 20])), None);
        assert_eq!(
            dex.reserves(&PoolAddress([1; 20])),
            Some(Reserves {
                reserve_in: 10,
                reserve_out: 20
            })
        );
    }

    #[test]
    fn recording_submitter_records_every_call() {
        let sub = RecordingSubmitter::failing("hors ligne");
        let opp = Opportunity {
            victim: TxHash([7; 32]),
            pool: PoolAddress([1; 20]),
            expected_profit_wei: 0,
            capital_wei: 0,
        };
        assert_eq!(sub.submit(&opp), Err(SubmitError("hors ligne".into())));
        assert_eq!(sub.submit(&opp), Err(SubmitError("hors ligne".into())));
        assert_eq!(sub.call_count(), 2);
    }
}
