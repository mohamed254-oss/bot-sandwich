//! Stratégie sandwich sur pools à produit constant (stub).
//!
//! Le profit attendu reste à 0 tant que le pricer (T1.11) n'existe pas : `rank`
//! écarte donc tout aujourd'hui, et la liste blanche est vide.

use std::cell::Cell;

use sandwich_core::{
    Capacity, ChainAdapter, ExecResult, Opportunity, RefusalReason, Strategy, Submitter, Whitelist,
};

/// Stratégie sandwich.
#[derive(Debug)]
pub struct SandwichStrategy {
    whitelist: Whitelist,
    kill_switch: Cell<bool>,
    capital_engaged: Cell<bool>,
}

impl SandwichStrategy {
    /// Nouvelle stratégie, coupe-circuit désarmé, capital libre.
    pub fn new(whitelist: Whitelist) -> Self {
        Self {
            whitelist,
            kill_switch: Cell::new(false),
            capital_engaged: Cell::new(false),
        }
    }

    /// Arme le coupe-circuit : plus aucun envoi.
    pub fn arm_kill_switch(&self) {
        self.kill_switch.set(true);
    }

    /// Libère le capital après dénouement d'une opportunité.
    pub fn release_capital(&self) {
        self.capital_engaged.set(false);
    }
}

impl Strategy for SandwichStrategy {
    fn detect(&self, state: &dyn ChainAdapter) -> Vec<Opportunity> {
        let dex = state.dex();
        state
            .pending_txs()
            .into_iter()
            .filter(|tx| self.whitelist.contains(&tx.pool))
            .filter(|tx| dex.reserves(&tx.pool).is_some())
            .map(|tx| Opportunity {
                victim: tx.hash,
                pool: tx.pool,
                expected_profit_wei: 0,
                capital_wei: 0,
            })
            .collect()
    }

    /// ADR-001 §3 : ordre par EV marginale par dollar déployé (profit / capital),
    /// sous contrainte de capacité : on retient dans cet ordre tant que le capital
    /// cumulé tient dans le budget, au plus `max_opportunities`.
    fn rank(&self, mut opps: Vec<Opportunity>, budget: &Capacity) -> Vec<Opportunity> {
        opps.retain(|o| o.expected_profit_wei > 0);
        let per_dollar = |o: &Opportunity| o.expected_profit_wei as f64 / o.capital_wei as f64;
        opps.sort_by(|a, b| per_dollar(b).total_cmp(&per_dollar(a)));
        let mut left = budget.capital_wei;
        let mut kept = Vec::new();
        for o in opps {
            if kept.len() == budget.max_opportunities {
                break;
            }
            if o.capital_wei <= left {
                left -= o.capital_wei;
                kept.push(o);
            }
        }
        kept
    }

    fn execute(&self, opp: &Opportunity, sub: &dyn Submitter) -> ExecResult {
        if self.kill_switch.get() {
            return ExecResult::Refused(RefusalReason::KillSwitchArmed);
        }
        if !self.whitelist.contains(&opp.pool) {
            return ExecResult::Refused(RefusalReason::PoolNotWhitelisted);
        }
        if self.capital_engaged.get() {
            return ExecResult::Refused(RefusalReason::CapitalEngaged);
        }
        match sub.submit(opp) {
            Ok(hash) => {
                self.capital_engaged.set(true);
                ExecResult::Sent(hash)
            }
            // `ExecResult` n'a pas de variante d'échec d'envoi : par prudence, un
            // échec arme le coupe-circuit. Choix à valider (voir la PR).
            Err(_) => {
                self.arm_kill_switch();
                ExecResult::Refused(RefusalReason::KillSwitchArmed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandwich_core::doubles::{FakeChain, FakeDex, RecordingSubmitter};
    use sandwich_core::{PendingTx, PoolAddress, Reserves, TxHash};

    const POOL_A: PoolAddress = PoolAddress([0xa; 20]);
    const POOL_B: PoolAddress = PoolAddress([0xb; 20]);

    fn opp(id: u8, pool: PoolAddress, profit: u128, capital: u128) -> Opportunity {
        Opportunity {
            victim: TxHash([id; 32]),
            pool,
            expected_profit_wei: profit,
            capital_wei: capital,
        }
    }

    fn chain_with_one_swap_per_pool() -> FakeChain {
        let r = Reserves {
            reserve_in: 1_000,
            reserve_out: 1_000,
        };
        FakeChain {
            block: 1,
            pending: vec![
                PendingTx {
                    hash: TxHash([1; 32]),
                    pool: POOL_A,
                },
                PendingTx {
                    hash: TxHash([2; 32]),
                    pool: POOL_B,
                },
            ],
            dex: FakeDex {
                pools: vec![(POOL_A, r), (POOL_B, r)],
            },
        }
    }

    #[test]
    fn detect_finds_nothing_with_empty_whitelist() {
        let s = SandwichStrategy::new(Whitelist::empty());
        assert!(s.detect(&chain_with_one_swap_per_pool()).is_empty());
    }

    #[test]
    fn detect_keeps_only_whitelisted_pools() {
        let s = SandwichStrategy::new(Whitelist::new(vec![POOL_B]));
        let found = s.detect(&chain_with_one_swap_per_pool());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].victim, TxHash([2; 32]));
    }

    #[test]
    fn detect_skips_pools_unknown_to_the_dex() {
        let s = SandwichStrategy::new(Whitelist::new(vec![POOL_A]));
        let mut chain = chain_with_one_swap_per_pool();
        chain.dex.pools.clear();
        assert!(s.detect(&chain).is_empty());
    }

    #[test]
    fn rank_orders_by_return_per_dollar_not_absolute_profit() {
        // ADR-001 §7 : 10 opportunités dont le rendement marginal est inversé par
        // rapport au profit absolu. Opportunité i : profit 100·i, capital 100·i²,
        // donc rendement 1/i : la plus rentable par dollar est la plus petite en profit.
        let s = SandwichStrategy::new(Whitelist::empty());
        let opps: Vec<_> = (1..=10u8)
            .rev()
            .map(|i| opp(i, POOL_A, 100 * i as u128, 100 * (i as u128).pow(2)))
            .collect();
        let budget = Capacity {
            capital_wei: u128::MAX,
            max_opportunities: 10,
        };
        let victims: Vec<_> = s.rank(opps, &budget).iter().map(|o| o.victim).collect();
        let expected: Vec<_> = (1..=10u8).map(|i| TxHash([i; 32])).collect();
        assert_eq!(victims, expected);
    }

    #[test]
    fn rank_respects_cumulative_capacity_and_count() {
        let s = SandwichStrategy::new(Whitelist::empty());
        let opps = vec![
            opp(1, POOL_A, 50, 100), // 0,5 / $
            opp(2, POOL_A, 90, 100), // 0,9 / $
            opp(3, POOL_A, 0, 1),    // pas de profit : écarté
            opp(4, POOL_A, 70, 100), // 0,7 / $
            opp(5, POOL_A, 60, 50),  // 1,2 / $
        ];
        // Budget 160 : 5 (50) puis 2 (100) ; 4 ne tient plus (reste 10).
        let budget = Capacity {
            capital_wei: 160,
            max_opportunities: 3,
        };
        let victims: Vec<_> = s
            .rank(opps.clone(), &budget)
            .iter()
            .map(|o| o.victim)
            .collect();
        assert_eq!(victims, vec![TxHash([5; 32]), TxHash([2; 32])]);
        // Limite de nombre : une seule.
        let one = Capacity {
            capital_wei: 1_000,
            max_opportunities: 1,
        };
        let victims: Vec<_> = s.rank(opps, &one).iter().map(|o| o.victim).collect();
        assert_eq!(victims, vec![TxHash([5; 32])]);
    }

    #[test]
    fn execute_refuses_pool_not_whitelisted_without_submitting() {
        let s = SandwichStrategy::new(Whitelist::empty());
        let sub = RecordingSubmitter::accepting(TxHash([9; 32]));
        assert_eq!(
            s.execute(&opp(1, POOL_A, 1, 1), &sub),
            ExecResult::Refused(RefusalReason::PoolNotWhitelisted)
        );
        assert_eq!(sub.call_count(), 0);
    }

    #[test]
    fn execute_refuses_when_kill_switch_armed() {
        let s = SandwichStrategy::new(Whitelist::new(vec![POOL_A]));
        s.arm_kill_switch();
        let sub = RecordingSubmitter::accepting(TxHash([9; 32]));
        assert_eq!(
            s.execute(&opp(1, POOL_A, 1, 1), &sub),
            ExecResult::Refused(RefusalReason::KillSwitchArmed)
        );
        assert_eq!(sub.call_count(), 0);
    }

    #[test]
    fn execute_sends_then_refuses_while_capital_engaged() {
        let s = SandwichStrategy::new(Whitelist::new(vec![POOL_A]));
        let sub = RecordingSubmitter::accepting(TxHash([9; 32]));
        assert_eq!(
            s.execute(&opp(1, POOL_A, 1, 1), &sub),
            ExecResult::Sent(TxHash([9; 32]))
        );
        assert_eq!(
            s.execute(&opp(2, POOL_A, 1, 1), &sub),
            ExecResult::Refused(RefusalReason::CapitalEngaged)
        );
        s.release_capital();
        assert_eq!(
            s.execute(&opp(3, POOL_A, 1, 1), &sub),
            ExecResult::Sent(TxHash([9; 32]))
        );
        assert_eq!(sub.call_count(), 2);
    }

    #[test]
    fn execute_arms_kill_switch_when_submit_fails() {
        let s = SandwichStrategy::new(Whitelist::new(vec![POOL_A]));
        let failing = RecordingSubmitter::failing("relais injoignable");
        assert_eq!(
            s.execute(&opp(1, POOL_A, 1, 1), &failing),
            ExecResult::Refused(RefusalReason::KillSwitchArmed)
        );
        let ok = RecordingSubmitter::accepting(TxHash([9; 32]));
        assert_eq!(
            s.execute(&opp(2, POOL_A, 1, 1), &ok),
            ExecResult::Refused(RefusalReason::KillSwitchArmed)
        );
        assert_eq!(ok.call_count(), 0);
    }
}
