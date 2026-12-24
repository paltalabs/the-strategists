//! State. `Config` never changes after construction. Everything read by `balance` is read
//! without writing, so `balance` stays a pure view.
use crate::constants::{TTL_BUMP, TTL_THRESHOLD};
use defindex_strategy_core::StrategyError;
use sep_40_oracle::Asset;
use soroban_sdk::{contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PoolKind {
    ConstantProduct = 0,
    Stable = 1,
}

/// One SEP-40 contract that quotes both pool tokens in the same base.
#[contracttype]
#[derive(Clone)]
pub struct Oracle {
    pub feed: Address,
    /// How the feed names the underlying asset and the pair token.
    pub asset: Asset,
    pub pair: Asset,
    /// Oldest price accepted, in seconds.
    pub max_age: u64,
}

/// Where AQUA (or any pool reward token) is sold for the underlying asset.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewardRoute {
    pub token: Address,
    pub pool: Address,
}

/// Safety parameters. `max_slippage_bps` and `max_deviation_bps` can only be lowered after
/// deployment, `exit_cost_bps` never changes, the two caps move freely under their hard caps.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Risk {
    /// Most the LP position may be worth after an `invest`, in underlying units.
    pub max_invested: i128,
    /// Most of the pool's LP shares the strategy may own after an `invest`.
    pub max_pool_share_bps: u32,
    /// Most value one swap, `invest` or `divest` may lose against the oracle, and the most of
    /// the NAV that all keeper trades of one day may lose together.
    pub max_slippage_bps: u32,
    /// Widest gap between the pool price and the oracle price at which the keeper may trade.
    pub max_deviation_bps: u32,
    /// Deducted from the LP value in `balance`: what leaving the pool is expected to cost.
    pub exit_cost_bps: u32,
}

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub asset: Address,
    pub pair: Address,
    pub pool: Address,
    pub lp_token: Address,
    pub kind: PoolKind,
    pub asset_idx: u32,
    pub pair_idx: u32,
    /// Amount used to read the pool price: one whole unit of the asset.
    pub unit: i128,
    /// The only address besides the vault itself that a withdrawal may be sent to.
    pub exit_gate: Address,
    pub oracle: Oracle,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Roles {
    pub admin: Address,
    pub pending_admin: Option<Address>,
    pub keeper: Address,
    pub paused: bool,
}

/// Strategy-wide totals.
#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Totals {
    /// Strategy shares held by all vaults.
    pub shares: i128,
    /// Pool LP shares bought and not yet redeemed. LP tokens sent in by a third party are not
    /// counted, so nobody can create a position (and its price dependency) from outside.
    pub lp: i128,
    /// Pool growth index at the last operation. See `pool::PoolState::growth`.
    pub growth: i128,
    /// Trading fees earned since deployment, in underlying units.
    pub fees: i128,
    /// Rewards sold since deployment, in underlying units. Never mixed with `fees`.
    pub emissions: i128,
    /// Day (ledger time / 86,400) that `keeper_cost` belongs to.
    pub cost_day: u64,
    /// Value lost to keeper trades that day. See `charge_keeper`.
    pub keeper_cost: i128,
}

#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VaultPosition {
    pub shares: i128,
    /// Net deposits: grows by each deposit, shrinks pro rata on each withdrawal.
    pub principal: i128,
}

#[contracttype]
enum DataKey {
    Config,
    Reward,
    Risk,
    Roles,
    Totals,
    Allowed(Address),
    Position(Address),
}

fn get<T: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(e: &Env, key: &DataKey) -> Result<T, StrategyError> {
    e.storage().instance().get(key).ok_or(StrategyError::NotInitialized)
}

pub fn bump(e: &Env) {
    e.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_BUMP);
}

pub fn config(e: &Env) -> Result<Config, StrategyError> {
    get(e, &DataKey::Config)
}
pub fn set_config(e: &Env, v: &Config) {
    e.storage().instance().set(&DataKey::Config, v);
}
pub fn reward(e: &Env) -> Option<RewardRoute> {
    e.storage().instance().get(&DataKey::Reward)
}
pub fn set_reward(e: &Env, v: &RewardRoute) {
    e.storage().instance().set(&DataKey::Reward, v);
}
pub fn risk(e: &Env) -> Result<Risk, StrategyError> {
    get(e, &DataKey::Risk)
}
pub fn set_risk(e: &Env, v: &Risk) {
    e.storage().instance().set(&DataKey::Risk, v);
}
pub fn roles(e: &Env) -> Result<Roles, StrategyError> {
    get(e, &DataKey::Roles)
}
pub fn set_roles(e: &Env, v: &Roles) {
    e.storage().instance().set(&DataKey::Roles, v);
}
pub fn totals(e: &Env) -> Result<Totals, StrategyError> {
    get(e, &DataKey::Totals)
}
pub fn set_totals(e: &Env, v: &Totals) {
    e.storage().instance().set(&DataKey::Totals, v);
}
pub fn is_allowed(e: &Env, vault: &Address) -> bool {
    e.storage().instance().has(&DataKey::Allowed(vault.clone()))
}
pub fn set_allowed(e: &Env, vault: &Address, allowed: bool) {
    let key = DataKey::Allowed(vault.clone());
    if allowed {
        e.storage().instance().set(&key, &());
    } else {
        e.storage().instance().remove(&key);
    }
}
pub fn position(e: &Env, vault: &Address) -> VaultPosition {
    e.storage().persistent().get(&DataKey::Position(vault.clone())).unwrap_or_default()
}
pub fn set_position(e: &Env, vault: &Address, v: &VaultPosition) {
    let key = DataKey::Position(vault.clone());
    if v.shares == 0 {
        e.storage().persistent().remove(&key);
    } else {
        e.storage().persistent().set(&key, v);
        e.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_BUMP);
    }
}
