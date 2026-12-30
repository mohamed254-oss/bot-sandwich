//! D2.4 : test d'intégration des frais, sur la paire Uniswap v2 officielle à 0,3 %.
//! Séparé de l'oracle de formule : l'annexe A suppose des frais nuls (ADR-001 §7).
//!
//! `scripts/build-uniswap-v2.sh && cargo test -p oracle --test frais -- --ignored`

#![allow(clippy::unwrap_used)] // fichier de tests uniquement

mod common;

use common::{cases, check_controls, deploy, u256};
use oracle::sim::Triplet;
use revm::primitives::U256;

#[test]
#[ignore = "exécute le bytecode compilé par scripts/build-uniswap-v2.sh"]
fn fee_pool_matches_hand_computed_swaps() {
    check_controls(
        &mut deploy("SandwichLabFrais", "out-frais"),
        "frais/controle.json",
    );
}

/// Preuve que la paire prélève bien des frais : elle refuse (invariant K) les montants
/// calculés à frais nuls, que la paire de l'oracle de formule accepte.
#[test]
#[ignore = "exécute le bytecode compilé par scripts/build-uniswap-v2.sh"]
fn official_pair_rejects_zero_fee_amounts() {
    let unit = U256::from(10u64).pow(U256::from(18));
    let t = Triplet {
        x: unit * U256::from(1000),
        y: unit * U256::from(1000),
        a: unit * U256::from(10),
        dx: unit * U256::from(10),
        min_out: U256::ZERO,
    };
    assert!(deploy("SandwichLab", "out").play(&t).is_ok());
    assert!(deploy("SandwichLab", "out-frais").play(&t).is_err());
}

#[test]
#[ignore = "exécute le bytecode compilé par scripts/build-uniswap-v2.sh"]
fn fees_lower_the_profit_of_every_fixture() {
    let mut lab = deploy("SandwichLabFrais", "out-frais");
    let mut losses = 0;
    for c in cases() {
        let played = lab
            .play(&Triplet {
                x: u256(&c.x),
                y: u256(&c.y),
                a: u256(&c.a),
                dx: u256(&c.dx),
                min_out: U256::ZERO,
            })
            .unwrap();
        let zero_fee: i128 = c.revm.profit.parse().unwrap();
        assert!(played.profit < zero_fee, "cas {}", c.id);
        losses += usize::from(zero_fee > 0 && played.profit <= 0);
    }
    println!("{losses} cas sur 200 rentables à frais nuls sont perdants à 0,3 %");
}
