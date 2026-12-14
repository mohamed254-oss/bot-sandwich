//! T1.11 : le pricer (ADR-001, annexe A) contre les 200 fixtures simulées par revm.
//! Lancer avec `cargo test pricer_oracle`.

#![allow(clippy::unwrap_used)] // fichier de tests uniquement

use std::path::PathBuf;

use oracle::cases::Case;
use sandwich_core::pricer::profit;

/// 1 USD = 1e18 unités brutes dans les fixtures.
const USD: f64 = 1e18;
const TOL: f64 = 1e-9;

#[test]
fn pricer_oracle() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/oracle");
    let mut checked = 0;
    let mut worst_rel: f64 = 0.0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !(name.starts_with("cas-") && name.ends_with(".json")) {
            continue;
        }
        let c: Case = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let num = |s: &str| s.parse::<f64>().unwrap() / USD;
        let expected = num(&c.revm.profit);
        let got = profit(num(&c.x), num(&c.a), num(&c.dx), c.s)
            .unwrap_or_else(|| panic!("cas {} : le pricer renvoie None", c.id));
        let abs = (got - expected).abs();
        let rel = abs / expected.abs().max(f64::MIN_POSITIVE);
        worst_rel = worst_rel.max(rel);
        assert!(
            abs <= TOL || rel <= TOL,
            "cas {} ({:?}) : pricer {got} USD, oracle {expected} USD, écart {abs:e} USD, relatif {rel:e}",
            c.id,
            c.kind
        );
        checked += 1;
    }
    assert_eq!(checked, 200);
    println!("200 cas conformes, pire écart relatif {worst_rel:e}");
}
