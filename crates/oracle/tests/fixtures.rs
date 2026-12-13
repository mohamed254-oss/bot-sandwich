//! Validation du schéma et des invariants des 200 fixtures de `fixtures/oracle/`.

#![allow(clippy::unwrap_used)] // fichier de tests uniquement

use std::path::PathBuf;

use oracle::cases::{Case, Kind};

fn load() -> Vec<Case> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/oracle");
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("cas-") && n.ends_with(".json"))
        })
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).unwrap();
            serde_json::from_str::<Case>(&text)
                .unwrap_or_else(|e| panic!("{} ne respecte pas le schéma : {e}", p.display()))
        })
        .collect()
}

fn big(s: &str) -> u128 {
    s.parse().unwrap()
}

#[test]
fn there_are_200_cases_numbered_0_to_199() {
    let cases = load();
    assert_eq!(cases.len(), 200);
    for (i, c) in cases.iter().enumerate() {
        assert_eq!(c.id, i);
    }
}

#[test]
fn no_case_has_r_above_half_s() {
    for c in load() {
        assert!(
            c.r <= c.s / 2.0,
            "cas {} : r = {} > s/2 = {}",
            c.id,
            c.r,
            c.s / 2.0
        );
        assert!(c.s > 0.0 && c.s < 1.0, "cas {} : s = {}", c.id, c.s);
    }
}

#[test]
fn twenty_limit_cases_including_exact_r_half_s() {
    let cases = load();
    let count = |k: Kind| cases.iter().filter(|c| c.kind == k).count();
    assert_eq!(
        count(Kind::RHalfS) + count(Kind::LargeU) + count(Kind::SmallX),
        20
    );
    assert!(count(Kind::RHalfS) > 0 && count(Kind::LargeU) > 0 && count(Kind::SmallX) > 0);
    for c in cases.iter().filter(|c| c.kind == Kind::RHalfS) {
        assert_eq!(c.r, c.s / 2.0, "cas {} : r ≠ s/2", c.id);
    }
    for c in cases.iter().filter(|c| c.kind == Kind::SmallX) {
        assert!(big(&c.x) < 100_000, "cas {} : x = {}", c.id, c.x);
    }
    let max_u_normal = cases
        .iter()
        .filter(|c| c.kind == Kind::Normal)
        .map(|c| c.u)
        .fold(0.0, f64::max);
    for c in cases.iter().filter(|c| c.kind == Kind::LargeU) {
        assert!(
            c.u > max_u_normal,
            "cas {} : u = {} pas plus grand que les cas normaux",
            c.id,
            c.u
        );
    }
}

#[test]
fn inputs_are_consistent() {
    for c in load() {
        let (x, a, dx) = (big(&c.x), big(&c.a), big(&c.dx));
        assert!(x > 1_000 && dx > 0, "cas {}", c.id);
        assert!(
            a >= 1 && a <= big(&c.a_max),
            "cas {} : a hors [1, a_max]",
            c.id
        );
        assert!(big(&c.min_out) <= big(&c.victim_out_alone), "cas {}", c.id);
        assert!(!c.revm.victim_reverted, "cas {} : la victime reverte", c.id);
        assert!(big(&c.revm.victim_out) >= big(&c.min_out), "cas {}", c.id);
    }
}
