//! Cas de l'oracle : schéma des fixtures `fixtures/oracle/cas-NNN.json` et générateur.
//!
//! Notations de l'ADR-001, annexe A : `x`, `y` réserves (x = actif de cotation) ;
//! `a` achat du searcher ; `dx` (Δx) vente de la victime ; `s` tolérance de slippage ;
//! `r = a/x` ; `u = Δx/x`. Pool à produit constant **à frais nuls** (ADR-001 §7).
//!
//! La victime exige `min_out = (1 − s) × out_sans_sandwich`, où `out_sans_sandwich` est
//! simulé. Toutes les sorties (Π compris) viennent de la simulation revm, jamais de la
//! formule. Un tirage est rejeté si `r > s/2` (T1.9) ou si la victime reverte.
//!
//! Montants : entiers bruts, 1 unité = 1e-18 USD pour l'actif x.

use revm::primitives::U256;
use serde::{Deserialize, Serialize};

use crate::sim::{Lab, SimError, Triplet};

/// Nombre total de cas.
pub const TOTAL: usize = 200;
/// Seed par défaut du générateur.
pub const DEFAULT_SEED: u64 = 20_261_213;

/// Catégorie d'un cas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Cas courant.
    Normal,
    /// Cas limite : `r = s/2` exactement.
    RHalfS,
    /// Cas limite : `u = Δx/x` très grand (10 à 10 000).
    LargeU,
    /// Cas limite : réserve `x` très petite (1e-3 à 1 USD).
    SmallX,
}

/// Résultat simulé du triplet achat / victime / vente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    /// Π en wei de X (entier signé, en chaîne décimale).
    pub profit: String,
    /// Y reçu par l'achat de tête.
    pub front_out: String,
    /// Y reçu par la victime.
    pub victim_out: String,
    /// X reçu par la vente de queue.
    pub back_out: String,
    /// La victime a-t-elle reverté ?
    pub victim_reverted: bool,
}

/// Un cas de l'oracle, tel qu'écrit dans `fixtures/oracle/`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// Numéro du cas, de 0 à 199.
    pub id: usize,
    /// Catégorie.
    pub kind: Kind,
    /// Seed du générateur.
    pub seed: u64,
    /// Réserve X (wei, chaîne décimale).
    pub x: String,
    /// Réserve Y (wei).
    pub y: String,
    /// Achat de tête (wei de X).
    pub a: String,
    /// Vente de la victime Δx (wei de X).
    pub dx: String,
    /// Tolérance de slippage.
    pub s: f64,
    /// Minimum de Y exigé par la victime.
    pub min_out: String,
    /// `Δx / x`.
    pub u: f64,
    /// `a / x`.
    pub r: f64,
    /// Y que la victime reçoit sans sandwich (simulé).
    pub victim_out_alone: String,
    /// Résultat simulé par revm.
    pub revm: Outcome,
}

/// SplitMix64 : générateur pseudo-aléatoire minimal et reproductible.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// Générateur initialisé par `seed`.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Prochain entier sur 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Flottant uniforme dans [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Flottant uniforme dans [lo, hi).
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// Flottant log-uniforme dans [10^lo, 10^hi).
    pub fn log10(&mut self, lo: f64, hi: f64) -> f64 {
        10f64.powf(self.range(lo, hi))
    }
}

fn u256_f64(v: U256) -> f64 {
    v.to_string().parse::<f64>().unwrap_or(f64::NAN)
}

fn f64_u256(v: f64) -> U256 {
    U256::from(v.max(0.0).floor() as u128)
}

const PPB: u64 = 1_000_000_000;
/// 1 USD en unités brutes.
const USD: f64 = 1e18;

/// Paramètres tirés avant simulation.
struct Draw {
    kind: Kind,
    x: U256,
    y: U256,
    a: U256,
    dx: U256,
    /// `s` en milliardièmes ; `None` pour `RHalfS`, où `s = 2a/x` exactement.
    s_ppb: Option<u64>,
}

fn draw(kind: Kind, rng: &mut Rng) -> Draw {
    // (x en USD, y, u, s) ; r est tiré ensuite dans (0, s/2].
    let (x_usd, y_usd, u, s) = match kind {
        Kind::Normal => (
            rng.log10(3.0, 7.0),
            rng.log10(3.0, 7.0),
            rng.log10(-5.0, -0.3),
            Some(rng.range(0.001, 0.2)),
        ),
        Kind::RHalfS => (
            rng.log10(3.0, 7.0),
            rng.log10(3.0, 7.0),
            rng.log10(-4.0, -1.0),
            None,
        ),
        Kind::LargeU => (
            rng.log10(3.0, 5.0),
            rng.log10(3.0, 7.0),
            rng.log10(1.0, 4.0),
            Some(rng.range(0.001, 0.2)),
        ),
        Kind::SmallX => (
            rng.log10(-3.0, 0.0),
            rng.log10(-3.0, 0.0),
            rng.log10(-4.0, -1.0),
            Some(rng.range(0.001, 0.2)),
        ),
    };
    let x = f64_u256(x_usd * USD);
    let xf = u256_f64(x);
    let r = match s {
        Some(s) => rng.range(0.0, s / 2.0),
        None => rng.log10(-4.0, -1.3),
    };
    Draw {
        kind,
        x,
        y: f64_u256(y_usd * USD),
        a: f64_u256(xf * r).max(U256::from(1)),
        dx: f64_u256(xf * u).max(U256::from(1)),
        s_ppb: s.map(|s| (s * PPB as f64).round() as u64),
    }
}

/// Simule un tirage ; `None` si le cas est rejeté.
fn simulate(lab: &mut Lab, d: Draw, id: usize, seed: u64) -> Result<Option<Case>, SimError> {
    let alone = lab
        .play(&Triplet {
            x: d.x,
            y: d.y,
            a: U256::ZERO,
            dx: d.dx,
            min_out: U256::ZERO,
        })?
        .victim_out;
    if alone.is_zero() {
        return Ok(None);
    }
    let (xf, af, dxf) = (u256_f64(d.x), u256_f64(d.a), u256_f64(d.dx));
    let r = af / xf;
    let u = dxf / xf;

    let (s, min_out) = match d.s_ppb {
        Some(ppb) => {
            let s = ppb as f64 / PPB as f64;
            (s, alone * U256::from(PPB - ppb.min(PPB)) / U256::from(PPB))
        }
        None => {
            // r = s/2 exactement : s = 2a/x, donc 1 − s = (x − 2a)/x, en entiers exacts.
            let two_a = U256::from(2) * d.a;
            if two_a >= d.x {
                return Ok(None);
            }
            (2.0 * r, alone * (d.x - two_a) / d.x)
        }
    };
    // Règle de rejet de T1.9, en flottants.
    if r.is_nan() || r <= 0.0 || r > s / 2.0 || s >= 1.0 {
        return Ok(None);
    }

    let played = lab.play(&Triplet {
        x: d.x,
        y: d.y,
        a: d.a,
        dx: d.dx,
        min_out,
    })?;
    if played.victim_reverted {
        return Ok(None);
    }
    Ok(Some(Case {
        id,
        kind: d.kind,
        seed,
        x: d.x.to_string(),
        y: d.y.to_string(),
        a: d.a.to_string(),
        dx: d.dx.to_string(),
        s,
        min_out: min_out.to_string(),
        u,
        r,
        victim_out_alone: alone.to_string(),
        revm: Outcome {
            profit: played.profit.to_string(),
            front_out: played.front_out.to_string(),
            victim_out: played.victim_out.to_string(),
            back_out: played.back_out.to_string(),
            victim_reverted: played.victim_reverted,
        },
    }))
}

/// Plan des catégories : 180 cas normaux et 20 cas limites.
pub const PLAN: [(Kind, usize); 4] = [
    (Kind::Normal, 180),
    (Kind::RHalfS, 7),
    (Kind::LargeU, 7),
    (Kind::SmallX, 6),
];

/// Génère les 200 cas à partir de `seed`. Renvoie aussi le nombre de tirages rejetés.
pub fn generate(lab: &mut Lab, seed: u64) -> Result<(Vec<Case>, usize), SimError> {
    let mut rng = Rng::new(seed);
    let mut cases = Vec::with_capacity(TOTAL);
    let mut rejected = 0;
    for (kind, n) in PLAN {
        let target = cases.len() + n;
        let mut tries = 0;
        while cases.len() < target {
            tries += 1;
            if tries > 100_000 {
                return Err(SimError(format!("trop de rejets pour {kind:?}")));
            }
            let d = draw(kind, &mut rng);
            match simulate(lab, d, cases.len(), seed)? {
                Some(c) => cases.push(c),
                None => rejected += 1,
            }
        }
    }
    Ok((cases, rejected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_matches_reference_vector() {
        // Vecteur de référence de SplitMix64 pour la graine 0 (Vigna, splitmix64.c).
        let mut rng = Rng::new(0);
        assert_eq!(rng.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(rng.next_u64(), 0x6e78_9e6a_a1b9_65f4);
    }

    #[test]
    fn plan_has_180_normal_and_20_limit_cases() {
        let total: usize = PLAN.iter().map(|(_, n)| n).sum();
        let limits: usize = PLAN
            .iter()
            .filter(|(k, _)| *k != Kind::Normal)
            .map(|(_, n)| n)
            .sum();
        assert_eq!(total, 200);
        assert_eq!(limits, 20);
    }

    #[test]
    fn case_schema_rejects_unknown_fields() {
        let json = r#"{"profit":"1","front_out":"1","victim_out":"1","back_out":"1","victim_reverted":false,"extra":1}"#;
        assert!(serde_json::from_str::<Outcome>(json).is_err());
    }
}
