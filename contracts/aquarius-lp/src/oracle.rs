//! Live prices or an error. There is no cached price anywhere in this contract: a caller that
//! manages to make a read fail gets a failed call, never an old price.
use crate::constants::{MAX_PRICE, SCALAR_12};
use crate::storage::Oracle;
use defindex_strategy_core::StrategyError;
use sep_40_oracle::{Asset, PriceFeedClient};
use soroban_fixed_point_math::SorobanFixedPoint;
use soroban_sdk::Env;

fn live(e: &Env, oracle: &Oracle, asset: &Asset) -> Result<i128, StrategyError> {
    let quote = PriceFeedClient::new(e, &oracle.feed)
        .try_lastprice(asset)
        .map_err(|_| StrategyError::ExternalError)?
        .map_err(|_| StrategyError::ExternalError)?
        .ok_or(StrategyError::ExternalError)?;
    let age = e.ledger().timestamp().saturating_sub(quote.timestamp);
    if quote.price <= 0 || age > oracle.max_age {
        return Err(StrategyError::ExternalError);
    }
    Ok(quote.price)
}

/// Units of the underlying asset one unit of the pair token is worth, scaled by 1e12.
pub fn pair_price(e: &Env, oracle: &Oracle) -> Result<i128, StrategyError> {
    let asset = live(e, oracle, &oracle.asset)?;
    let pair = live(e, oracle, &oracle.pair)?;
    let price = pair.fixed_mul_floor(e, &SCALAR_12, &asset);
    if price <= 0 || price > MAX_PRICE {
        return Err(StrategyError::ExternalError);
    }
    Ok(price)
}
