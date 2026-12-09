//! Étape `rank()` : note et trie les opportunités.
//!
//! Stub : score = profit estimé, tri décroissant.

use sandwich_core::{Opportunity, RankedOpportunity, Ranker, Result};

/// Classeur par défaut (stub).
#[derive(Debug, Default, Clone, Copy)]
pub struct StubRanker;

impl Ranker for StubRanker {
    fn rank(&self, opps: Vec<Opportunity>) -> Result<Vec<RankedOpportunity>> {
        let mut ranked: Vec<_> = opps
            .into_iter()
            .map(|o| RankedOpportunity {
                score: o.estimated_profit_wei,
                opportunity: o,
            })
            .collect();
        ranked.sort_by_key(|r| std::cmp::Reverse(r.score));
        Ok(ranked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandwich_core::PendingTx;

    fn opp(hash: &str, profit: u128) -> Opportunity {
        Opportunity {
            target: PendingTx { hash: hash.into() },
            estimated_profit_wei: profit,
        }
    }

    #[test]
    fn empty_input_gives_empty_output() {
        assert!(StubRanker.rank(Vec::new()).unwrap().is_empty());
    }

    #[test]
    fn sorts_by_score_descending() {
        let ranked = StubRanker.rank(vec![opp("0xa", 1), opp("0xb", 5)]).unwrap();
        assert_eq!(ranked[0].opportunity.target.hash, "0xb");
        assert_eq!(ranked[0].score, 5);
    }
}
