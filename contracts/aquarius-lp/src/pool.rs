//! Everything that touches an Aquarius pool. The pool is called directly, not through the
//! router: a pool removed from the router keeps working, and the strategy must be able to leave.
use crate::abi::PoolClient;
use crate::constants::{BPS, SCALAR_12, VIRTUAL_PRICE_ONE};
use crate::math::{
    asset_to_pair, isqrt, less_bps, pair_to_asset, single_sided_swap, to_i128, to_u128,
};
use crate::storage::{Config, PoolKind, Risk};
use defindex_strategy_core::StrategyError;
use soroban_fixed_point_math::SorobanFixedPoint;
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    vec, Address, Env, IntoVal, Symbol, Val, Vec,
};

/// The invariant-based view of a pool. None of it moves when someone swaps, except upwards by
/// the fee that swap leaves behind.
pub struct PoolState {
    pub total_lp: i128,
    /// Constant product: `sqrt(reserve_0 * reserve_1)`. Unused for stable pools.
    root_k: i128,
    /// Invariant per LP share, 1e12 scale. Only trading fees (and donations) raise it.
    pub growth: i128,
}

pub fn read(e: &Env, config: &Config) -> Result<PoolState, StrategyError> {
    let pool = PoolClient::new(e, &config.pool);
    let total_lp = to_i128(pool.get_total_shares())?;
    if total_lp <= 0 {
        return Err(StrategyError::ExternalError);
    }
    match config.kind {
        PoolKind::ConstantProduct => {
            let (a, b) = reserves(e, config)?;
            let k = to_u128(a)?.checked_mul(to_u128(b)?).ok_or(StrategyError::ArithmeticError)?;
            let root_k = to_i128(isqrt(k))?;
            Ok(PoolState { total_lp, root_k, growth: root_k.fixed_mul_floor(e, &SCALAR_12, &total_lp) })
        }
        PoolKind::Stable => {
            let price = to_i128(pool.get_virtual_price())?;
            Ok(PoolState { total_lp, root_k: 0, growth: price * (SCALAR_12 / VIRTUAL_PRICE_ONE) })
        }
    }
}

/// `(asset, pair)` reserves, protocol fees excluded by the pool itself.
pub fn reserves(e: &Env, config: &Config) -> Result<(i128, i128), StrategyError> {
    let r = PoolClient::new(e, &config.pool).get_reserves();
    let at = |i: u32| r.get(i).ok_or(StrategyError::ExternalError).and_then(to_i128);
    Ok((at(config.asset_idx)?, at(config.pair_idx)?))
}

/// What `lp` shares are worth in the underlying asset at the oracle price, before exit costs.
///
/// Constant product: `2 * sqrt(k * price)` per pool, the value the pool would have if its own
/// price matched the oracle. Any other reserve split with the same `k` is worth more at that
/// price, so a swap cannot raise this number and redeeming never yields less at oracle prices.
///
/// Stable: `invariant * min(1, price)`, a lower bound: the invariant counts tokens at par, and
/// every one of them is worth at least the cheaper of the two.
pub fn lp_value(e: &Env, config: &Config, state: &PoolState, lp: i128, price: i128) -> Result<i128, StrategyError> {
    match config.kind {
        PoolKind::ConstantProduct => {
            let scaled = to_u128(price)?.checked_mul(SCALAR_12 as u128).ok_or(StrategyError::ArithmeticError)?;
            let root_price = to_i128(isqrt(scaled))?;
            let whole = (2 * state.root_k).fixed_mul_floor(e, &root_price, &SCALAR_12);
            Ok(whole.fixed_mul_floor(e, &lp, &state.total_lp))
        }
        PoolKind::Stable => {
            let at_par = lp.fixed_mul_floor(e, &state.growth, &SCALAR_12);
            Ok(pair_to_asset(e, at_par, price.min(SCALAR_12)))
        }
    }
}

/// Refuses to trade while the pool price is further from the oracle than allowed. Two
/// independent sources have to agree, so this stops both a pushed pool and a bad feed.
pub fn check_deviation(e: &Env, config: &Config, risk: &Risk, price: i128) -> Result<(), StrategyError> {
    let pool = PoolClient::new(e, &config.pool);
    let out = to_i128(pool.estimate_swap(&config.asset_idx, &config.pair_idx, &to_u128(config.unit)?))?;
    let fair = less_bps(e, asset_to_pair(e, config.unit, price), pool.get_fee_fraction());
    if fair <= 0 || (out - fair).abs() > fair.fixed_mul_floor(e, &(risk.max_deviation_bps as i128), &BPS) {
        return Err(StrategyError::ExternalError);
    }
    Ok(())
}

/// Lets the pool pull exactly this call from the strategy, one level down.
fn grant(e: &Env, token: &Address, fn_name: &str, args: Vec<Val>) -> InvokerContractAuthEntry {
    InvokerContractAuthEntry::Contract(SubContractInvocation {
        context: ContractContext { contract: token.clone(), fn_name: Symbol::new(e, fn_name), args },
        sub_invocations: vec![e],
    })
}

fn grant_transfer(e: &Env, token: &Address, pool: &Address, amount: i128) -> InvokerContractAuthEntry {
    grant(e, token, "transfer", (e.current_contract_address(), pool.clone(), amount).into_val(e))
}

/// Exact-in swap on any two-token Aquarius pool.
pub fn swap(e: &Env, pool: &Address, token_in: &Address, in_idx: u32, amount: i128, min_out: i128) -> Result<i128, StrategyError> {
    e.authorize_as_current_contract(vec![e, grant_transfer(e, token_in, pool, amount)]);
    let out = PoolClient::new(e, pool)
        .try_swap(&e.current_contract_address(), &in_idx, &(1 - in_idx), &to_u128(amount)?, &to_u128(min_out)?)
        .map_err(|_| StrategyError::InternalSwapError)?
        .map_err(|_| StrategyError::InternalSwapError)?;
    let out = to_i128(out)?;
    if out < min_out {
        return Err(StrategyError::InternalSwapError);
    }
    Ok(out)
}

/// Swaps part of `amount` to the pair token and provides both. Returns the LP shares received.
/// `pair_idle` is pair token left over from an earlier rounding, used up here.
pub fn enter(e: &Env, config: &Config, risk: &Risk, amount: i128, pair_idle: i128, price: i128) -> Result<i128, StrategyError> {
    let pool = PoolClient::new(e, &config.pool);
    let (reserve, pair_reserve) = reserves(e, config)?;
    let to_swap = match config.kind {
        PoolKind::ConstantProduct => single_sided_swap(amount, reserve, pool.get_fee_fraction())?,
        // Near par a swap barely moves a stable pool, so the current ratio is the target.
        PoolKind::Stable => amount.fixed_mul_floor(e, &pair_reserve, &(reserve + pair_reserve)),
    };
    let min_out = less_bps(e, asset_to_pair(e, to_swap, price), risk.max_slippage_bps);
    if to_swap <= 0 || min_out <= 0 {
        return Err(StrategyError::AmountBelowMinDust);
    }
    let bought = swap(e, &config.pool, &config.asset, config.asset_idx, to_swap, min_out)?;

    let (asset_in, pair_in) = (amount - to_swap, bought + pair_idle);
    let this = e.current_contract_address();
    let mut desired = vec![e, 0u128, 0u128];
    desired.set(config.asset_idx, to_u128(asset_in)?);
    desired.set(config.pair_idx, to_u128(pair_in)?);
    e.authorize_as_current_contract(vec![
        e,
        grant_transfer(e, &config.asset, &config.pool, asset_in),
        grant_transfer(e, &config.pair, &config.pool, pair_in),
    ]);
    // No minimum here: the caller compares what was spent with the value of what came back.
    let (_, minted) = pool.deposit(&this, &desired, &0);
    to_i128(minted)
}

/// Redeems `lp` shares. Returns `(asset, pair)` received.
pub fn redeem(e: &Env, config: &Config, lp: i128) -> Result<(i128, i128), StrategyError> {
    let this = e.current_contract_address();
    e.authorize_as_current_contract(vec![
        e,
        grant(e, &config.lp_token, "burn", (this.clone(), lp).into_val(e)),
    ]);
    let out = PoolClient::new(e, &config.pool).withdraw(&this, &to_u128(lp)?, &vec![e, 0, 0]);
    let at = |i: u32| out.get(i).ok_or(StrategyError::ExternalError).and_then(to_i128);
    Ok((at(config.asset_idx)?, at(config.pair_idx)?))
}

/// Redeems `lp` shares and sells the pair token at no worse than the oracle price minus
/// `max_slippage_bps`. Returns the underlying received.
pub fn exit(e: &Env, config: &Config, risk: &Risk, lp: i128, price: i128) -> Result<i128, StrategyError> {
    let (asset, pair) = redeem(e, config, lp)?;
    if pair == 0 {
        return Ok(asset);
    }
    let min_out = less_bps(e, pair_to_asset(e, pair, price), risk.max_slippage_bps);
    Ok(asset + swap(e, &config.pool, &config.pair, config.pair_idx, pair, min_out)?)
}
