//! Cœur du bot : types, trait [`Strategy`] et traits d'adaptateurs.
//!
//! Le cœur est synchrone et n'a aucune dépendance : aucun client RPC, aucun
//! runtime `async`. Les accès à la chaîne passent par [`ChainAdapter`],
//! [`DexAdapter`] et [`Submitter`], implémentés dans la crate `adapters`.
//! Le module [`doubles`] fournit un double de test par trait.

pub mod doubles;
pub mod pricer;

use std::fmt;

/// Hash de transaction (32 octets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TxHash(pub [u8; 32]);

impl fmt::Display for TxHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("0x")?;
        for b in self.0 {
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

/// Adresse d'une pool (20 octets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PoolAddress(pub [u8; 20]);

/// Transaction en attente vue par le [`ChainAdapter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingTx {
    /// Hash de la transaction.
    pub hash: TxHash,
    /// Pool visée par le swap.
    pub pool: PoolAddress,
}

/// Réserves d'une pool à produit constant, dans le sens du swap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reserves {
    /// Réserve du jeton vendu par la victime.
    pub reserve_in: u128,
    /// Réserve du jeton acheté par la victime.
    pub reserve_out: u128,
}

/// Opportunité de sandwich sur une transaction victime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opportunity {
    /// Transaction victime.
    pub victim: TxHash,
    /// Pool où a lieu le swap.
    pub pool: PoolAddress,
    /// Profit attendu, en wei. Vaut 0 tant que le pricer (T1.11) n'existe pas.
    pub expected_profit_wei: u128,
    /// Capital à engager, en wei.
    pub capital_wei: u128,
}

/// Budget disponible pour l'étape `rank`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capacity {
    /// Capital libre, en wei.
    pub capital_wei: u128,
    /// Nombre maximal d'opportunités à garder.
    pub max_opportunities: usize,
}

/// Liste blanche des pools autorisées. Vide aujourd'hui : aucune pool inventée.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Whitelist(Vec<PoolAddress>);

impl Whitelist {
    /// Liste blanche vide.
    pub fn empty() -> Self {
        Self(Vec::new())
    }

    /// Liste blanche à partir d'adresses données.
    pub fn new(pools: Vec<PoolAddress>) -> Self {
        Self(pools)
    }

    /// Vrai si `pool` est autorisée.
    pub fn contains(&self, pool: &PoolAddress) -> bool {
        self.0.contains(pool)
    }
}

/// Résultat de l'étape `execute`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecResult {
    /// Bundle envoyé.
    Sent(TxHash),
    /// Envoi refusé avant soumission.
    Refused(RefusalReason),
}

/// Raison d'un refus d'exécution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    /// Le capital est déjà engagé sur une autre opportunité.
    CapitalEngaged,
    /// La pool n'est pas dans la liste blanche.
    PoolNotWhitelisted,
    /// Le coupe-circuit est armé.
    KillSwitchArmed,
}

/// Erreur renvoyée par un [`Submitter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmitError(pub String);

impl fmt::Display for SubmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "soumission refusée : {}", self.0)
    }
}

impl std::error::Error for SubmitError {}

/// Vue de la chaîne : bloc courant, mempool, DEX.
pub trait ChainAdapter {
    /// Numéro du dernier bloc connu.
    fn block_number(&self) -> u64;
    /// Transactions en attente.
    fn pending_txs(&self) -> Vec<PendingTx>;
    /// Accès au DEX.
    fn dex(&self) -> &dyn DexAdapter;
}

/// Accès à un DEX à produit constant.
pub trait DexAdapter {
    /// Réserves de `pool`, ou `None` si la pool est inconnue.
    fn reserves(&self, pool: &PoolAddress) -> Option<Reserves>;
}

/// Envoi d'un bundle pour une opportunité.
pub trait Submitter {
    /// Soumet le bundle de `opp` et renvoie le hash de la transaction de tête.
    fn submit(&self, opp: &Opportunity) -> Result<TxHash, SubmitError>;
}

/// Stratégie : `detect() -> rank() -> execute()`.
pub trait Strategy {
    /// Repère les opportunités dans l'état de la chaîne.
    fn detect(&self, state: &dyn ChainAdapter) -> Vec<Opportunity>;
    /// Filtre et trie les opportunités selon le budget.
    fn rank(&self, opps: Vec<Opportunity>, budget: &Capacity) -> Vec<Opportunity>;
    /// Exécute une opportunité via `sub`.
    fn execute(&self, opp: &Opportunity, sub: &dyn Submitter) -> ExecResult;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tx_hash_displays_as_lowercase_hex() {
        let mut bytes = [0u8; 32];
        bytes[0] = 0xab;
        bytes[31] = 0x01;
        assert_eq!(
            TxHash(bytes).to_string(),
            "0xab00000000000000000000000000000000000000000000000000000000000001"
        );
    }

    #[test]
    fn empty_whitelist_accepts_no_pool() {
        assert!(!Whitelist::empty().contains(&PoolAddress([0; 20])));
        assert!(!Whitelist::empty().contains(&PoolAddress([0xff; 20])));
    }

    #[test]
    fn whitelist_accepts_only_listed_pools() {
        let wl = Whitelist::new(vec![PoolAddress([1; 20])]);
        assert!(wl.contains(&PoolAddress([1; 20])));
        assert!(!wl.contains(&PoolAddress([2; 20])));
    }
}
