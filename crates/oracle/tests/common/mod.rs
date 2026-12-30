//! Chargement des bytecodes et des fixtures, partagé par les tests qui exécutent revm.

#![allow(clippy::unwrap_used, dead_code)] // tests uniquement ; chaque fichier n'en utilise qu'une partie

use std::path::PathBuf;

use oracle::cases::{Case, Outcome};
use oracle::sim::{Lab, Played, Triplet};
use revm::primitives::U256;
use serde::Deserialize;

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn bin(path: &str) -> String {
    std::fs::read_to_string(root().join(".cache").join(path))
        .unwrap_or_else(|e| panic!("{path} : {e} (lancer scripts/build-uniswap-v2.sh)"))
}

/// Banc `lab` sur la paire compilée dans `.cache/uniswap-v2/<v2>`.
pub fn deploy(lab: &str, v2: &str) -> Lab {
    Lab::deploy(
        &bin(&format!("oracle/{lab}.bin")),
        &bin(&format!("uniswap-v2/{v2}/UniswapV2Factory.bin")),
        &bin(&format!("uniswap-v2/{v2}/ERC20.bin")),
    )
    .unwrap()
}

pub fn u256(s: &str) -> U256 {
    s.parse().unwrap()
}

pub fn outcome(p: &Played) -> Outcome {
    Outcome {
        profit: p.profit.to_string(),
        front_out: p.front_out.to_string(),
        victim_out: p.victim_out.to_string(),
        back_out: p.back_out.to_string(),
        victim_reverted: p.victim_reverted,
    }
}

/// Les 200 fixtures `fixtures/oracle/cas-NNN.json`.
pub fn cases() -> Vec<Case> {
    (0..oracle::cases::TOTAL)
        .map(|i| {
            let path = root().join(format!("fixtures/oracle/cas-{i:03}.json"));
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        })
        .collect()
}

/// Cas de contrôle calculé à la main, swap par swap.
#[derive(Deserialize)]
pub struct Control {
    pub note: String,
    pub x: String,
    pub y: String,
    pub a: String,
    pub dx: String,
    pub min_out: String,
    pub expect: Outcome,
}

/// Rejoue un fichier de cas de contrôle et compare chaque sortie au wei près.
pub fn check_controls(lab: &mut Lab, file: &str) {
    let text = std::fs::read_to_string(root().join("fixtures").join(file)).unwrap();
    let controls: Vec<Control> = serde_json::from_str(&text).unwrap();
    assert!(!controls.is_empty());
    for c in controls {
        let played = lab
            .play(&Triplet {
                x: u256(&c.x),
                y: u256(&c.y),
                a: u256(&c.a),
                dx: u256(&c.dx),
                min_out: u256(&c.min_out),
            })
            .unwrap();
        assert_eq!(outcome(&played), c.expect, "{}", c.note);
    }
}

/// Cas de contrôle du gate J2, fourni par le gestionnaire (USD, Π arrondi à 9 décimales).
#[derive(Deserialize)]
pub struct Manual {
    pub id: usize,
    pub x: f64,
    pub a: f64,
    pub dx: f64,
    pub s: f64,
    pub profit: f64,
}

/// Demi-unité de la 9e décimale (arrondi des attendus), plus une marge flottante.
pub const MANUAL_TOL: f64 = 5e-10 + 1e-12;

pub fn manual_cases() -> Vec<Manual> {
    let path = root().join("fixtures/controle-manuel.json");
    let cases: Vec<Manual> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(cases.len(), 10);
    cases
}
