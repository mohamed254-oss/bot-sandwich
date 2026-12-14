//! Simulation revm du banc `oracle/SandwichLab.sol` sur une vraie paire Uniswap v2.
//!
//! Aucune formule ici : chaque valeur vient de l'exécution du bytecode.

use revm::context::TxEnv;
use revm::context_interface::result::{ExecutionResult, Output};
use revm::database::{CacheDB, EmptyDB};
use revm::handler::{MainnetContext, MainnetEvm};
use revm::primitives::{keccak256, Address, Bytes, TxKind, U256};
use revm::{Context, ExecuteCommitEvm, ExecuteEvm, MainBuilder, MainContext};

type Evm = MainnetEvm<MainnetContext<CacheDB<EmptyDB>>>;

const CALLER: Address = Address::new([0x11; 20]);
const GAS: u64 = 16_000_000;

/// Erreur de simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimError(pub String);

impl std::fmt::Display for SimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "simulation : {}", self.0)
    }
}

impl std::error::Error for SimError {}

/// Résultat d'un triplet achat / victime / vente, mesuré par le banc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Played {
    /// Π en unités du jeton X (négatif si perte).
    pub profit: i128,
    /// Y reçu par l'achat de tête.
    pub front_out: U256,
    /// Y reçu par la victime (0 si elle a reverté).
    pub victim_out: U256,
    /// X reçu par la vente de queue.
    pub back_out: U256,
    /// Vrai si la victime a reverté (slippage dépassé).
    pub victim_reverted: bool,
}

/// Paramètres d'un triplet, en entiers bruts (wei).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triplet {
    /// Réserve X de la pool.
    pub x: U256,
    /// Réserve Y de la pool.
    pub y: U256,
    /// Achat de tête, en X.
    pub a: U256,
    /// Vente de la victime, en X.
    pub dx: U256,
    /// Minimum de Y accepté par la victime.
    pub min_out: U256,
}

/// Banc déployé dans une EVM revm en mémoire.
pub struct Lab {
    evm: Evm,
    lab: Address,
}

impl std::fmt::Debug for Lab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lab").field("lab", &self.lab).finish()
    }
}

fn tx(kind: TxKind, data: Bytes) -> Result<TxEnv, SimError> {
    TxEnv::builder()
        .caller(CALLER)
        .kind(kind)
        .data(data)
        .gas_limit(GAS)
        .gas_price(0)
        .build()
        .map_err(|e| SimError(format!("{e:?}")))
}

fn word(v: U256) -> [u8; 32] {
    v.to_be_bytes::<32>()
}

fn abi_bytes_pair(a: &[u8], b: &[u8]) -> Vec<u8> {
    fn padded(n: usize) -> usize {
        n.div_ceil(32) * 32
    }
    let mut out = Vec::new();
    let off_a = 64usize;
    let off_b = off_a + 32 + padded(a.len());
    out.extend_from_slice(&word(U256::from(off_a)));
    out.extend_from_slice(&word(U256::from(off_b)));
    for bytes in [a, b] {
        out.extend_from_slice(&word(U256::from(bytes.len())));
        out.extend_from_slice(bytes);
        out.resize(out.len() + padded(bytes.len()) - bytes.len(), 0);
    }
    out
}

fn decode_hex(hex: &str) -> Result<Vec<u8>, SimError> {
    let hex = hex.trim().trim_start_matches("0x");
    if hex.len() % 2 != 0 {
        return Err(SimError("hex de longueur impaire".into()));
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
                .ok_or_else(|| SimError(format!("hex invalide à l'octet {}", i / 2)))
        })
        .collect()
}

fn to_i128(v: U256) -> Result<i128, SimError> {
    let neg = v.bit(255);
    let mag = if neg {
        (!v).wrapping_add(U256::from(1))
    } else {
        v
    };
    let m: i128 = i128::try_from(mag).map_err(|_| SimError("profit hors i128".into()))?;
    Ok(if neg { -m } else { m })
}

impl Lab {
    /// Déploie le banc. Arguments : bytecodes hex de `SandwichLab`,
    /// `UniswapV2Factory` et `ERC20` (sorties de solc).
    pub fn deploy(lab_hex: &str, factory_hex: &str, erc20_hex: &str) -> Result<Self, SimError> {
        let ctx = Context::mainnet()
            .with_db(CacheDB::<EmptyDB>::default())
            .modify_cfg_chained(|cfg| {
                cfg.disable_nonce_check = true;
                cfg.limit_contract_code_size = Some(usize::MAX);
            })
            .modify_block_chained(|b| {
                b.gas_limit = GAS;
                b.basefee = 0;
            });
        let mut evm = ctx.build_mainnet();

        let mut init = decode_hex(lab_hex)?;
        init.extend(abi_bytes_pair(
            &decode_hex(factory_hex)?,
            &decode_hex(erc20_hex)?,
        ));
        let res = evm
            .transact_commit(tx(TxKind::Create, init.into())?)
            .map_err(|e| SimError(format!("{e:?}")))?;
        let lab = match res {
            ExecutionResult::Success {
                output: Output::Create(_, Some(addr)),
                ..
            } => addr,
            other => return Err(SimError(format!("déploiement du banc : {other:?}"))),
        };
        Ok(Self { evm, lab })
    }

    /// Joue un triplet sur une pool neuve, sans modifier l'état du banc.
    pub fn play(&mut self, t: &Triplet) -> Result<Played, SimError> {
        let selector = keccak256(b"play(uint256,uint256,uint256,uint256,uint256)");
        let mut data = selector[..4].to_vec();
        for v in [t.x, t.y, t.a, t.dx, t.min_out] {
            data.extend_from_slice(&word(v));
        }
        let res = self
            .evm
            .transact(tx(TxKind::Call(self.lab), data.into())?)
            .map_err(|e| SimError(format!("{e:?}")))?
            .result;
        let out = match res {
            ExecutionResult::Success {
                output: Output::Call(bytes),
                ..
            } => bytes,
            other => return Err(SimError(format!("play a échoué : {other:?}"))),
        };
        let w = |i: usize| -> Result<U256, SimError> {
            out.get(i * 32..(i + 1) * 32)
                .map(U256::from_be_slice)
                .ok_or_else(|| SimError("retour de play trop court".into()))
        };
        Ok(Played {
            profit: to_i128(w(0)?)?,
            front_out: w(1)?,
            victim_out: w(2)?,
            back_out: w(3)?,
            victim_reverted: w(4)? != U256::ZERO,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_int256_decodes_to_negative_i128() {
        let minus_five = (!U256::from(5)).wrapping_add(U256::from(1));
        assert_eq!(to_i128(minus_five).unwrap(), -5);
        assert_eq!(to_i128(U256::from(7)).unwrap(), 7);
    }

    #[test]
    fn abi_encoding_of_two_bytes_matches_hand_layout() {
        // abi.encode(bytes(0xaa), bytes(0xbbcc)) : offsets 0x40 et 0x80.
        let enc = abi_bytes_pair(&[0xaa], &[0xbb, 0xcc]);
        assert_eq!(enc.len(), 6 * 32);
        assert_eq!(enc[31], 0x40);
        assert_eq!(enc[63], 0x80);
        assert_eq!(enc[95], 1);
        assert_eq!(enc[96], 0xaa);
        assert_eq!(enc[159], 2);
        assert_eq!(&enc[160..162], &[0xbb, 0xcc]);
    }

    #[test]
    fn decode_hex_rejects_odd_length() {
        assert!(decode_hex("abc").is_err());
        assert_eq!(decode_hex("0x0aff").unwrap(), vec![0x0a, 0xff]);
    }
}
