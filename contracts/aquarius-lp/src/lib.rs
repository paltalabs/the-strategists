#![no_std]
//! Aquarius liquidity strategy for DeFindex vaults.
//!
//! The vault deposits one asset (XLM or a stablecoin). A keeper swaps part of it and provides
//! liquidity to one fixed Aquarius pool, constant product or stable. The position earns the
//! pool's trading fees, which show up as growth of `balance` in the deposited asset.
//!
//! Three rules hold everywhere:
//! - The position is valued from the pool invariant and a live oracle price, never from the
//!   pool's current price. A price that cannot be read fails the call.
//! - The keeper decides when to trade, never to whom, and every trade of principal is checked
//!   against the oracle. Reward tokens have no price feed: the keeper sets the least their sale
//!   may return, so a bad keeper can waste unsold rewards but not principal.
//! - Money leaves to the vault, or to the exit cooldown contract on a user's exit. Nowhere else.
use defindex_strategy_core::{event, DeFindexStrategyTrait, StrategyError};
use sep_40_oracle::PriceFeedClient;
use soroban_fixed_point_math::SorobanFixedPoint;
use soroban_sdk::{
    contract, contractimpl, contracttype, token::TokenClient, Address, Bytes, Env, IntoVal, String, Symbol, Val, Vec,
};

mod abi;
mod constants;
mod events;
mod math;
mod oracle;
mod pool;
mod storage;

use constants::*;
use math::{assets_for_shares, less_bps, pair_to_asset, shares_for_deposit, shares_for_withdraw};
use storage::{Config, Oracle, PoolKind, RewardRoute, Risk, Roles, Totals, VaultPosition};

/// The strategy's books at the current ledger, all amounts in underlying units.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    /// Underlying held by the strategy itself.
    pub idle: i128,
    /// Pool LP shares owned.
    pub lp: i128,
    /// Value of those shares at the oracle price, before exit costs.
    pub lp_value: i128,
    /// `idle + lp_value - exit costs`: what `balance` splits between the vaults.
    pub nav: i128,
    /// Trading fees earned since deployment.
    pub fees: i128,
    /// Pool rewards sold since deployment. Not included in `fees`.
    pub emissions: i128,
    pub total_shares: i128,
}

/// The books at one moment, with the live price they were computed from.
struct Books {
    idle: i128,
    lp_value: i128,
    nav: i128,
    /// 0 when nothing is in the pool: then no price is needed or read.
    price: i128,
    growth: i128,
}

fn name(e: &Env) -> String {
    String::from_str(e, STRATEGY_NAME)
}

fn balance_of(e: &Env, token: &Address) -> i128 {
    TokenClient::new(e, token).balance(&e.current_contract_address())
}

fn books(e: &Env, config: &Config, risk: &Risk, totals: &Totals) -> Result<Books, StrategyError> {
    let idle = balance_of(e, &config.asset);
    if totals.lp == 0 {
        return Ok(Books { idle, lp_value: 0, nav: idle, price: 0, growth: 0 });
    }
    let price = oracle::pair_price(e, &config.oracle)?;
    let state = pool::read(e, config)?;
    let lp_value = pool::lp_value(e, config, &state, totals.lp, price)?;
    Ok(Books { idle, lp_value, nav: idle + less_bps(e, lp_value, risk.exit_cost_bps), price, growth: state.growth })
}

/// Credits the fees the pool earned since the last operation: the share of today's value that
/// comes from invariant growth. Price moves and impermanent loss never enter this number.
fn accrue_fees(e: &Env, totals: &mut Totals, books: &Books) {
    if totals.lp == 0 || books.growth <= totals.growth {
        return;
    }
    let earned = books.lp_value.fixed_mul_floor(e, &(books.growth - totals.growth), &books.growth);
    totals.growth = books.growth;
    if earned > 0 {
        totals.fees += earned;
        events::FeesAccrued { amount: earned, total: totals.fees }.publish(e);
    }
}

/// Moves the growth mark past the fee the strategy's own swap just paid into the pool.
fn mark_growth(e: &Env, config: &Config, totals: &mut Totals) -> Result<(), StrategyError> {
    totals.growth = if totals.lp == 0 { 0 } else { pool::read(e, config)?.growth };
    Ok(())
}

/// Adds the cost of one keeper trade, measured at the oracle price, to the day's total. The
/// per-call limit alone would let a stolen keeper key trade back and forth until little is left.
fn charge_keeper(e: &Env, risk: &Risk, totals: &mut Totals, nav: i128, cost: i128) -> Result<(), StrategyError> {
    let day = e.ledger().timestamp() / 86_400;
    if day != totals.cost_day {
        totals.cost_day = day;
        totals.keeper_cost = 0;
    }
    totals.keeper_cost += cost.max(0);
    if totals.keeper_cost > nav.fixed_mul_floor(e, &(risk.max_slippage_bps as i128), &BPS) {
        return Err(StrategyError::NotAuthorized);
    }
    Ok(())
}

fn keeper(e: &Env) -> Result<Roles, StrategyError> {
    storage::bump(e);
    let roles = storage::roles(e)?;
    roles.keeper.require_auth();
    Ok(roles)
}

fn admin(e: &Env) -> Result<Roles, StrategyError> {
    storage::bump(e);
    let roles = storage::roles(e)?;
    roles.admin.require_auth();
    Ok(roles)
}

fn positive(amount: i128) -> Result<(), StrategyError> {
    if amount <= 0 {
        return Err(StrategyError::OnlyPositiveAmountAllowed);
    }
    Ok(())
}

fn valid_risk(risk: &Risk, pool_fee_bps: u32) -> bool {
    risk.max_invested > 0
        && risk.max_slippage_bps >= pool_fee_bps.saturating_add(MIN_SLIPPAGE_ROOM_BPS)
        && risk.max_pool_share_bps <= MAX_POOL_SHARE_BPS
        && risk.max_slippage_bps <= MAX_SLIPPAGE_BPS
        && risk.max_deviation_bps <= MAX_DEVIATION_BPS
        && risk.exit_cost_bps <= MAX_EXIT_COST_BPS
}

#[contract]
pub struct AquariusLpStrategy;

#[contractimpl]
impl DeFindexStrategyTrait for AquariusLpStrategy {
    /// `asset`: the deposited token. `init_args`, in order:
    /// 0. `admin: Address`
    /// 1. `keeper: Address`
    /// 2. `exit_gate: Address`, the exit cooldown contract
    /// 3. `pool: Address`, an Aquarius constant-product or stable pool of two tokens
    /// 4. `oracle: Oracle`
    /// 5. `reward: Option<RewardRoute>`
    /// 6. `risk: Risk`
    ///
    /// Checks every dependency live and panics on anything unexpected, so a wrong deployment
    /// stores nothing.
    fn __constructor(e: Env, asset: Address, init_args: Vec<Val>) {
        let admin: Address = init_args.get(0).expect("admin").into_val(&e);
        let keeper: Address = init_args.get(1).expect("keeper").into_val(&e);
        let exit_gate: Address = init_args.get(2).expect("exit_gate").into_val(&e);
        let pool: Address = init_args.get(3).expect("pool").into_val(&e);
        let oracle: Oracle = init_args.get(4).expect("oracle").into_val(&e);
        let reward: Option<RewardRoute> = init_args.get(5).expect("reward").into_val(&e);
        let risk: Risk = init_args.get(6).expect("risk").into_val(&e);

        let client = abi::PoolClient::new(&e, &pool);
        let kind = match client.pool_type() {
            t if t == Symbol::new(&e, "constant_product") => PoolKind::ConstantProduct,
            t if t == Symbol::new(&e, "stable") => PoolKind::Stable,
            _ => panic!("unsupported pool type"),
        };
        let tokens = client.get_tokens();
        assert!(tokens.len() == 2, "pool must hold two tokens");
        let asset_idx = tokens.first_index_of(&asset).expect("pool does not hold the asset");
        let pair_idx = 1 - asset_idx;
        let pair = tokens.get_unchecked(pair_idx);

        // The value formulas compare raw amounts of both tokens, so their decimals must match.
        let decimals = TokenClient::new(&e, &asset).decimals();
        assert!(decimals == TokenClient::new(&e, &pair).decimals(), "token decimals differ");
        assert!(decimals <= MAX_TOKEN_DECIMALS, "too many token decimals");

        assert!(oracle.max_age > 0 && oracle.max_age <= MAX_PRICE_AGE, "oracle max_age out of range");
        assert!(PriceFeedClient::new(&e, &oracle.feed).decimals() <= MAX_ORACLE_DECIMALS, "too many oracle decimals");
        oracle::pair_price(&e, &oracle).expect("oracle has no live price");

        let pool_fee = client.get_fee_fraction();
        assert!(valid_risk(&risk, pool_fee), "risk parameters out of range");
        assert!(risk.exit_cost_bps >= pool_fee, "exit cost below the pool fee");

        if let Some(route) = &reward {
            assert!(route.token != asset && route.token != pair, "reward token must not be a pool token");
            let tokens = abi::PoolClient::new(&e, &route.pool).get_tokens();
            assert!(tokens.len() == 2 && tokens.contains(&asset) && tokens.contains(&route.token), "bad reward route");
            storage::set_reward(&e, route);
        }

        let config = Config {
            lp_token: client.share_id(),
            unit: 10i128.pow(decimals),
            asset, pair, pool, kind, asset_idx, pair_idx, exit_gate, oracle,
        };
        storage::set_config(&e, &config);
        storage::set_risk(&e, &risk);
        storage::set_roles(&e, &Roles { admin, pending_admin: None, keeper, paused: false });
        storage::set_totals(&e, &Totals::default());
        storage::bump(&e);
    }

    fn asset(e: Env) -> Result<Address, StrategyError> {
        Ok(storage::config(&e)?.asset)
    }

    /// Takes exactly `amount` and keeps it idle until the keeper invests it, so a deposit never
    /// trades and never reports a loss. Allowlisted vaults only, and one at a time: entry costs are
    /// shared by all shares, so a second vault could pass its costs on to the first. Returns the
    /// vault's new balance.
    fn deposit(e: Env, amount: i128, from: Address) -> Result<i128, StrategyError> {
        storage::bump(&e);
        positive(amount)?;
        from.require_auth();
        if !storage::is_allowed(&e, &from) || storage::roles(&e)?.paused {
            return Err(StrategyError::NotAuthorized);
        }
        let (config, risk, mut totals) = (storage::config(&e)?, storage::risk(&e)?, storage::totals(&e)?);
        let mut position = storage::position(&e, &from);
        if totals.shares != position.shares {
            return Err(StrategyError::NotAuthorized);
        }
        let before = books(&e, &config, &risk, &totals)?;
        accrue_fees(&e, &mut totals, &before);

        TokenClient::new(&e, &config.asset).transfer(&from, e.current_contract_address(), &amount);
        let minted = shares_for_deposit(&e, amount, totals.shares, before.nav);
        if minted <= 0 {
            return Err(StrategyError::InvalidSharesMinted);
        }
        position.shares += minted;
        position.principal += amount;
        totals.shares += minted;
        storage::set_position(&e, &from, &position);
        storage::set_totals(&e, &totals);
        event::emit_deposit(&e, name(&e), amount, from);
        Ok(assets_for_shares(&e, position.shares, totals.shares, before.nav + amount))
    }

    /// Sends exactly `amount` to `to`, from idle first and then by redeeming just enough
    /// liquidity. `to` is the vault itself (rebalance, rescue, fees: never delayed) or the exit
    /// cooldown contract (a user's exit). Any other recipient is refused. Never paused.
    /// Returns the vault's remaining balance.
    fn withdraw(e: Env, amount: i128, from: Address, to: Address) -> Result<i128, StrategyError> {
        storage::bump(&e);
        positive(amount)?;
        from.require_auth();
        let (config, risk, mut totals) = (storage::config(&e)?, storage::risk(&e)?, storage::totals(&e)?);
        if to != from && to != config.exit_gate {
            return Err(StrategyError::NotAuthorized);
        }
        let before = books(&e, &config, &risk, &totals)?;
        accrue_fees(&e, &mut totals, &before);

        let mut position = storage::position(&e, &from);
        if amount > assets_for_shares(&e, position.shares, totals.shares, before.nav) {
            return Err(StrategyError::InsufficientBalance);
        }
        let missing = amount - before.idle;
        let mut reserve = 0;
        if missing > 0 {
            // Redeem LP worth `missing` after exit costs. What leaving really cost is lower, or
            // the call fails.
            let net = less_bps(&e, before.lp_value, risk.exit_cost_bps);
            if net <= 0 {
                return Err(StrategyError::InsufficientBalance);
            }
            // Vaults do ask for a single unit. A redemption that small is all rounding, so the
            // least redeemed is a tenth of a token (more when the pair token is so expensive that
            // this is only a few of its units), and no position smaller than that is left.
            let dust = (config.unit / 10).max(pair_to_asset(&e, 2 * MIN_PAIR_UNITS, before.price));
            let mut lp = totals.lp.fixed_mul_ceil(&e, &missing.max(dust), &net).min(totals.lp);
            if before.lp_value.fixed_mul_floor(&e, &(totals.lp - lp), &totals.lp) < dust {
                lp = totals.lp;
            }
            if pool::exit(&e, &config, &risk, lp, before.price)? < missing {
                return Err(StrategyError::UnderlyingAmountBelowMin);
            }
            let redeemed = before.lp_value.fixed_mul_floor(&e, &lp, &totals.lp);
            reserve = redeemed - less_bps(&e, redeemed, risk.exit_cost_bps);
            totals.lp -= lp;
            mark_growth(&e, &config, &mut totals)?;
        }
        TokenClient::new(&e, &config.asset).transfer(&e.current_contract_address(), &to, &amount);

        // Burn by how much the NAV fell, not by the amount: the part of the exit-cost reserve
        // that was not needed stays with the vault that left. It can keep no more than its own
        // reserve, so a windfall from a mispriced pool is shared by everyone.
        let after = books(&e, &config, &risk, &totals)?;
        let fell = (before.nav - after.nav).max(amount - reserve);
        let burned = shares_for_withdraw(&e, fell, totals.shares, before.nav).min(position.shares);
        position.principal -= position.principal.fixed_mul_ceil(&e, &burned, &position.shares);
        position.shares -= burned;
        totals.shares -= burned;
        storage::set_position(&e, &from, &position);
        storage::set_totals(&e, &totals);
        event::emit_withdraw(&e, name(&e), amount, from);
        if position.shares == 0 {
            return Ok(0);
        }
        Ok(assets_for_shares(&e, position.shares, totals.shares, after.nav))
    }

    /// Value of the vault's shares, after exit costs. A pure read. Fails when liquidity is held
    /// and its price cannot be read: an unknown value is never reported as a known one.
    fn balance(e: Env, from: Address) -> Result<i128, StrategyError> {
        let shares = storage::position(&e, &from).shares;
        if shares == 0 {
            return Ok(0);
        }
        let totals = storage::totals(&e)?;
        let now = books(&e, &storage::config(&e)?, &storage::risk(&e)?, &totals)?;
        Ok(assets_for_shares(&e, shares, totals.shares, now.nav))
    }

    /// Keeper only. Books trading fees and, when a reward route is configured and something is
    /// claimable, claims the pool rewards and sells them for the underlying asset. `data` is the
    /// least the sale may return, an `i128` as 16 big-endian bytes; without it nothing is sold.
    fn harvest(e: Env, from: Address, data: Option<Bytes>) -> Result<(), StrategyError> {
        if keeper(&e)?.keeper != from {
            return Err(StrategyError::NotAuthorized);
        }
        let (config, risk, mut totals) = (storage::config(&e)?, storage::risk(&e)?, storage::totals(&e)?);
        let before = books(&e, &config, &risk, &totals)?;
        accrue_fees(&e, &mut totals, &before);

        let mut sold = 0;
        if let (Some(route), Some(data)) = (storage::reward(&e), data) {
            let bytes: [u8; 16] = soroban_sdk::BytesN::<16>::try_from(data)
                .map_err(|_| StrategyError::InvalidArgument)?
                .to_array();
            let min_out = i128::from_be_bytes(bytes);
            positive(min_out)?;
            abi::PoolClient::new(&e, &config.pool).claim(&e.current_contract_address());
            let claimed = balance_of(&e, &route.token);
            if claimed > 0 {
                let tokens = abi::PoolClient::new(&e, &route.pool).get_tokens();
                let in_idx = tokens.first_index_of(&route.token).ok_or(StrategyError::ExternalError)?;
                sold = pool::swap(&e, &route.pool, &route.token, in_idx, claimed, min_out)?;
                totals.emissions += sold;
                events::RewardsSold { claimed, amount: sold, total: totals.emissions }.publish(&e);
            }
        }
        storage::set_totals(&e, &totals);
        let after = books(&e, &config, &risk, &totals)?;
        let price_per_share = assets_for_shares(&e, SCALAR_12, totals.shares, after.nav);
        event::emit_harvest(&e, name(&e), sold, from, price_per_share);
        Ok(())
    }
}

#[contractimpl]
impl AquariusLpStrategy {
    // --- Keeper -----------------------------------------------------------------------------

    /// Moves `amount` of idle asset into the pool: checks the pool price against the oracle,
    /// swaps the part the pool ratio needs, provides both tokens, then checks that the value
    /// received is within `max_slippage_bps` of the value spent. At least one whole token, so
    /// that rounding stays negligible. Returns the LP shares bought.
    pub fn invest(e: Env, amount: i128) -> Result<i128, StrategyError> {
        if keeper(&e)?.paused {
            return Err(StrategyError::NotAuthorized);
        }
        positive(amount)?;
        let (config, risk, mut totals) = (storage::config(&e)?, storage::risk(&e)?, storage::totals(&e)?);
        let before = books(&e, &config, &risk, &totals)?;
        accrue_fees(&e, &mut totals, &before);
        if amount > before.idle {
            return Err(StrategyError::InsufficientBalance);
        }
        if amount < config.unit {
            return Err(StrategyError::AmountBelowMinDust);
        }
        let price = oracle::pair_price(&e, &config.oracle)?;
        pool::check_deviation(&e, &config, &risk, price)?;

        let lp = pool::enter(&e, &config, &risk, amount, balance_of(&e, &config.pair), price)?;
        totals.lp += lp;

        let spent = before.idle - balance_of(&e, &config.asset);
        let state = pool::read(&e, &config)?;
        let lp_value = pool::lp_value(&e, &config, &state, totals.lp, price)?;
        let gained = lp_value - before.lp_value;
        if gained < less_bps(&e, spent, risk.max_slippage_bps) {
            return Err(StrategyError::InternalSwapError);
        }
        charge_keeper(&e, &risk, &mut totals, before.nav, spent - gained)?;
        let pool_share_cap = state.total_lp.fixed_mul_floor(&e, &(risk.max_pool_share_bps as i128), &BPS);
        if lp_value > risk.max_invested || totals.lp > pool_share_cap {
            return Err(StrategyError::InvalidArgument);
        }
        totals.growth = state.growth;
        storage::set_totals(&e, &totals);
        events::Invested { amount: spent, lp, value: gained }.publish(&e);
        Ok(lp)
    }

    /// Redeems `lp` LP shares back to idle under the same price checks as `invest`. Works while
    /// paused. Large positions leave in steps, so that one exit never empties the pool.
    pub fn divest(e: Env, lp: i128) -> Result<i128, StrategyError> {
        keeper(&e)?;
        positive(lp)?;
        let (config, risk, mut totals) = (storage::config(&e)?, storage::risk(&e)?, storage::totals(&e)?);
        if lp > totals.lp {
            return Err(StrategyError::InsufficientBalance);
        }
        let before = books(&e, &config, &risk, &totals)?;
        accrue_fees(&e, &mut totals, &before);
        pool::check_deviation(&e, &config, &risk, before.price)?;

        let received = pool::exit(&e, &config, &risk, lp, before.price)?;
        let given = before.lp_value.fixed_mul_floor(&e, &lp, &totals.lp);
        if received < less_bps(&e, given, risk.max_slippage_bps) {
            return Err(StrategyError::InternalSwapError);
        }
        charge_keeper(&e, &risk, &mut totals, before.nav, given - received)?;
        totals.lp -= lp;
        mark_growth(&e, &config, &mut totals)?;
        storage::set_totals(&e, &totals);
        events::Divested { lp, amount: received }.publish(&e);
        Ok(received)
    }

    // --- Admin ------------------------------------------------------------------------------

    /// The way out when the oracle is gone and `balance` therefore fails: redeems everything and
    /// sells the pair token for at least `min_out`. Refused while a live price exists. Once the
    /// strategy holds only idle asset it needs no price, and vaults work again.
    pub fn emergency_unwind(e: Env, min_out: i128) -> Result<i128, StrategyError> {
        admin(&e)?;
        positive(min_out)?;
        let (config, mut totals) = (storage::config(&e)?, storage::totals(&e)?);
        if totals.lp == 0 {
            return Err(StrategyError::InsufficientBalance);
        }
        if oracle::pair_price(&e, &config.oracle).is_ok() {
            return Err(StrategyError::NotAuthorized);
        }
        let (asset, pair) = pool::redeem(&e, &config, totals.lp)?;
        let sold = pool::swap(&e, &config.pool, &config.pair, config.pair_idx, pair, 1)?;
        let received = asset + sold;
        if received < min_out {
            return Err(StrategyError::UnderlyingAmountBelowMin);
        }
        let lp = totals.lp;
        totals.lp = 0;
        totals.growth = 0;
        storage::set_totals(&e, &totals);
        events::EmergencyUnwound { lp, amount: received }.publish(&e);
        Ok(received)
    }

    pub fn set_vault(e: Env, vault: Address, allowed: bool) -> Result<(), StrategyError> {
        admin(&e)?;
        storage::set_allowed(&e, &vault, allowed);
        events::VaultAllowed { vault, allowed }.publish(&e);
        Ok(())
    }

    pub fn set_keeper(e: Env, keeper: Address) -> Result<(), StrategyError> {
        let mut roles = admin(&e)?;
        roles.keeper = keeper.clone();
        storage::set_roles(&e, &roles);
        events::KeeperSet { keeper }.publish(&e);
        Ok(())
    }

    /// Replaces the two caps, and lowers (never raises) the slippage and deviation limits.
    /// `exit_cost_bps` must repeat the stored value: it is part of every balance.
    pub fn set_risk(e: Env, risk: Risk) -> Result<(), StrategyError> {
        admin(&e)?;
        let old = storage::risk(&e)?;
        let pool_fee = abi::PoolClient::new(&e, &storage::config(&e)?.pool).get_fee_fraction();
        if !valid_risk(&risk, pool_fee)
            || risk.max_slippage_bps > old.max_slippage_bps
            || risk.max_deviation_bps > old.max_deviation_bps
            || risk.exit_cost_bps != old.exit_cost_bps
        {
            return Err(StrategyError::InvalidArgument);
        }
        storage::set_risk(&e, &risk);
        events::RiskSet {
            max_invested: risk.max_invested,
            max_pool_share_bps: risk.max_pool_share_bps,
            max_slippage_bps: risk.max_slippage_bps,
            max_deviation_bps: risk.max_deviation_bps,
        }
        .publish(&e);
        Ok(())
    }

    pub fn propose_admin(e: Env, new_admin: Address) -> Result<(), StrategyError> {
        let mut roles = admin(&e)?;
        roles.pending_admin = Some(new_admin.clone());
        storage::set_roles(&e, &roles);
        events::AdminProposed { admin: new_admin }.publish(&e);
        Ok(())
    }

    pub fn accept_admin(e: Env) -> Result<(), StrategyError> {
        storage::bump(&e);
        let mut roles = storage::roles(&e)?;
        let new_admin = roles.pending_admin.take().ok_or(StrategyError::NotAuthorized)?;
        new_admin.require_auth();
        roles.admin = new_admin.clone();
        storage::set_roles(&e, &roles);
        events::AdminSet { admin: new_admin }.publish(&e);
        Ok(())
    }

    /// Stops deposits and `invest`. Admin or keeper may pause, only the admin unpauses.
    /// Withdrawals and `divest` are never affected.
    pub fn set_paused(e: Env, caller: Address, paused: bool) -> Result<(), StrategyError> {
        storage::bump(&e);
        caller.require_auth();
        let mut roles = storage::roles(&e)?;
        if caller != roles.admin && !(paused && caller == roles.keeper) {
            return Err(StrategyError::NotAuthorized);
        }
        roles.paused = paused;
        storage::set_roles(&e, &roles);
        events::PausedSet { by: caller, paused }.publish(&e);
        Ok(())
    }

    // --- Anyone -----------------------------------------------------------------------------

    /// Keeps the contract alive on the ledger. Costs the caller only the fee.
    pub fn extend_ttl(e: Env) {
        storage::bump(&e);
    }

    /// The strategy's books now, with trading fees counted up to this ledger.
    pub fn report(e: Env) -> Result<Report, StrategyError> {
        let (config, risk, totals) = (storage::config(&e)?, storage::risk(&e)?, storage::totals(&e)?);
        let now = books(&e, &config, &risk, &totals)?;
        let pending = if now.growth > totals.growth {
            now.lp_value.fixed_mul_floor(&e, &(now.growth - totals.growth), &now.growth)
        } else {
            0
        };
        Ok(Report {
            idle: now.idle,
            lp: totals.lp,
            lp_value: now.lp_value,
            nav: now.nav,
            fees: totals.fees + pending,
            emissions: totals.emissions,
            total_shares: totals.shares,
        })
    }

    /// Shares and net deposits of one vault.
    pub fn position(e: Env, vault: Address) -> VaultPosition {
        storage::position(&e, &vault)
    }

    pub fn config(e: Env) -> Result<Config, StrategyError> {
        storage::config(&e)
    }

    pub fn reward_route(e: Env) -> Option<RewardRoute> {
        storage::reward(&e)
    }

    pub fn risk(e: Env) -> Result<Risk, StrategyError> {
        storage::risk(&e)
    }

    pub fn roles(e: Env) -> Result<Roles, StrategyError> {
        storage::roles(&e)
    }

    pub fn is_allowed(e: Env, vault: Address) -> bool {
        storage::is_allowed(&e, &vault)
    }
}

#[cfg(test)]
mod testutils;
#[cfg(test)]
mod test_admin;
#[cfg(test)]
mod test_attacks;
#[cfg(test)]
mod test_flows;
#[cfg(test)]
mod test_vault;
