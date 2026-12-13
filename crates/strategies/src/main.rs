//! Binaire `bot` : un tour de stratégie, hors ligne, liste blanche vide.

use adapters::{DryRunSubmitter, OfflineChain};
use sandwich_core::{Capacity, Whitelist};
use strategies::{SandwichStrategy, Strategy};

fn main() {
    let strategy = SandwichStrategy::new(Whitelist::empty());
    let chain = OfflineChain::default();
    let budget = Capacity {
        capital_wei: 0,
        max_opportunities: 1,
    };

    let opps = strategy.rank(strategy.detect(&chain), &budget);
    println!("opportunités retenues : {}", opps.len());
    for opp in &opps {
        println!("{:?}", strategy.execute(opp, &DryRunSubmitter));
    }
}
