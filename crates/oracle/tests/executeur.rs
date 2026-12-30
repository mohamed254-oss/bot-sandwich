//! D2.3 : exécuteur d'oracle revm sur pool factice **à frais nuls**.
//! Les frais ont leur propre fichier (`frais.rs`) et n'entrent pas ici (ADR-001 §7).
//!
//! `scripts/build-uniswap-v2.sh && cargo test -p oracle -- --ignored`

#![allow(clippy::unwrap_used)] // fichier de tests uniquement

mod common;

use common::{cases, check_controls, deploy, manual_cases, u256, MANUAL_TOL};
use oracle::cases::{generate, DEFAULT_SEED};
use oracle::sim::Triplet;
use revm::primitives::U256;
use sandwich_core::pricer::profit;

const USD: f64 = 1e18;

#[test]
#[ignore = "exécute le bytecode compilé par scripts/build-uniswap-v2.sh"]
fn zero_fee_lab_matches_hand_computed_swaps() {
    check_controls(&mut deploy("SandwichLab", "out"), "lab/controle.json");
}

/// Gate J2. Le tableau ne donne pas y ; Π n'en dépend pas à frais nuls, donc y = x.
#[test]
#[ignore = "exécute le bytecode compilé par scripts/build-uniswap-v2.sh"]
fn revm_matches_the_ten_manual_control_cases() {
    let mut lab = deploy("SandwichLab", "out");
    let wei = |usd: f64| U256::from(usd as u128) * U256::from(USD as u128);
    for c in manual_cases() {
        let mut t = Triplet {
            x: wei(c.x),
            y: wei(c.x),
            a: U256::ZERO,
            dx: wei(c.dx),
            min_out: U256::ZERO,
        };
        let alone = lab.play(&t).unwrap().victim_out;
        let keep_ppm = ((1.0 - c.s) * 1e6).round() as u64;
        t.a = wei(c.a);
        t.min_out = alone * U256::from(keep_ppm) / U256::from(1_000_000u64);
        let played = lab.play(&t).unwrap();
        assert!(!played.victim_reverted, "cas {}", c.id);
        let gap = (played.profit as f64 / USD - c.profit).abs();
        assert!(gap <= MANUAL_TOL, "cas {} : écart {gap:e}", c.id);
    }
}

#[test]
#[ignore = "exécute le bytecode compilé par scripts/build-uniswap-v2.sh"]
fn fixed_seed_reproduces_the_200_fixtures() {
    let (regenerated, _) = generate(&mut deploy("SandwichLab", "out"), DEFAULT_SEED).unwrap();
    assert_eq!(regenerated.len(), 200);
    assert_eq!(regenerated, cases());
}

/// Les fixtures s'arrêtent à `r = s/2` et ne contiennent aucun refus. Ici, revm dit si la
/// victime reverte de part et d'autre de r_max, et le pricer doit rendre le même verdict.
#[test]
#[ignore = "exécute le bytecode compilé par scripts/build-uniswap-v2.sh"]
fn victim_reverts_exactly_where_pricer_returns_none() {
    let mut lab = deploy("SandwichLab", "out");
    for c in cases() {
        // Racine positive de q² + u·q − (1+u)/(1−s) = 0, avec q = 1 + r (annexe A).
        let k = (1.0 + c.u) / (1.0 - c.s);
        let r_max = 2.0 * k / (c.u + (c.u * c.u + 4.0 * k).sqrt()) - 1.0;
        let x: f64 = c.x.parse().unwrap();
        for (factor, reverts) in [(1.0 - 1e-6, false), (1.0 + 1e-6, true)] {
            let a = (x * r_max * factor) as u128;
            let played = lab
                .play(&Triplet {
                    x: u256(&c.x),
                    y: u256(&c.y),
                    a: U256::from(a),
                    dx: u256(&c.dx),
                    min_out: u256(&c.min_out),
                })
                .unwrap();
            let id = c.id;
            assert_eq!(
                played.victim_reverted, reverts,
                "cas {id}, r_max × {factor}"
            );
            let dx: f64 = c.dx.parse().unwrap();
            let got = profit(x / USD, a as f64 / USD, dx / USD, c.s);
            assert_eq!(got.is_none(), reverts, "cas {id}, r_max × {factor}");
            if let Some(got) = got {
                let want = played.profit as f64 / USD;
                let gap = (got - want).abs();
                assert!(
                    gap <= 1e-9 || gap <= 1e-9 * want.abs(),
                    "cas {id} à r_max : pricer {got}, revm {want}"
                );
            }
        }
    }
}
