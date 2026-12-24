//! Pure integer helpers. Every rounding favours the strategy, that is, whoever stays.
use crate::constants::{BPS, SCALAR_12, VIRTUAL_SHARES};
use defindex_strategy_core::StrategyError;
use soroban_fixed_point_math::SorobanFixedPoint;
use soroban_sdk::Env;

/// Integer square root, rounded down.
pub fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    // A power of two at or above the root, then Newton from above.
    let mut x = 1u128 << ((128 - n.leading_zeros()).div_ceil(2));
    loop {
        let y = (x + n / x) >> 1;
        if y >= x {
            return x;
        }
        x = y;
    }
}

pub fn to_u128(v: i128) -> Result<u128, StrategyError> {
    u128::try_from(v).map_err(|_| StrategyError::ArithmeticError)
}

pub fn to_i128(v: u128) -> Result<i128, StrategyError> {
    i128::try_from(v).map_err(|_| StrategyError::ArithmeticError)
}

/// `v * (1 - bps)`, rounded down.
pub fn less_bps(e: &Env, v: i128, bps: u32) -> i128 {
    v.fixed_mul_floor(e, &(BPS - bps as i128), &BPS)
}

/// Units of `pair` worth `amount` of the asset at `price`, rounded down.
pub fn asset_to_pair(e: &Env, amount: i128, price: i128) -> i128 {
    amount.fixed_mul_floor(e, &SCALAR_12, &price)
}

/// Units of the asset `amount` of `pair` is worth at `price`, rounded down.
pub fn pair_to_asset(e: &Env, amount: i128, price: i128) -> i128 {
    amount.fixed_mul_floor(e, &price, &SCALAR_12)
}

/// How much of `amount` to swap into a constant-product pool holding `reserve` of the same
/// token so that what is left matches the pool's ratio after the swap:
/// `(sqrt(r * (r*(2-f)^2 + 4*(1-f)*a)) - r*(2-f)) / (2*(1-f))`.
/// Inputs are scaled down together when large; 12 significant digits are far more than needed,
/// since any small excess just stays out of the pool.
pub fn single_sided_swap(amount: i128, reserve: i128, fee_bps: u32) -> Result<i128, StrategyError> {
    let (a, r, f) = (to_u128(amount)?, to_u128(reserve)?, fee_bps as u128);
    let bits = 128 - a.max(r).leading_zeros();
    let shift = bits.saturating_sub(42);
    let (a, r) = (a >> shift, r >> shift);
    let two_less = 20_000 - f;
    let one_less = 10_000 - f;
    let root = isqrt(r * (r * two_less * two_less + 40_000 * one_less * a));
    to_i128(((root - r * two_less) / (2 * one_less)) << shift)
}

/// Shares minted for `assets` against the NAV before the deposit, rounded down.
pub fn shares_for_deposit(e: &Env, assets: i128, total_shares: i128, nav: i128) -> i128 {
    assets.fixed_mul_floor(e, &(total_shares + VIRTUAL_SHARES), &(nav + 1))
}

/// Shares burned for `assets`, rounded up.
pub fn shares_for_withdraw(e: &Env, assets: i128, total_shares: i128, nav: i128) -> i128 {
    assets.fixed_mul_ceil(e, &(total_shares + VIRTUAL_SHARES), &(nav + 1))
}

/// Assets `shares` are worth, rounded down.
pub fn assets_for_shares(e: &Env, shares: i128, total_shares: i128, nav: i128) -> i128 {
    shares.fixed_mul_floor(e, &(nav + 1), &(total_shares + VIRTUAL_SHARES))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isqrt_is_exact_floor() {
        for n in [0u128, 1, 2, 3, 4, 15, 16, 17, 99, 100, 1 << 64, (1 << 64) - 1, u128::MAX, u128::MAX - 1] {
            let r = isqrt(n);
            assert!(r.checked_mul(r).unwrap() <= n);
            assert!((r + 1).checked_mul(r + 1).is_none_or(|s| s > n), "{n}");
        }
        for i in 0..2_000u128 {
            let r = isqrt(i * i + i);
            assert_eq!(r, i);
        }
    }

    #[test]
    fn single_sided_swap_balances_the_deposit() {
        for (a, r, fee) in [(1_000_0000000i128, 100_000_0000000i128, 30u32), (5_0000000, 9_000_000_0000000, 10), (700_000_0000000, 100_000_0000000, 100), (3, 1_0000000, 30)] {
            let s = single_sided_swap(a, r, fee).unwrap();
            assert!(s >= 0 && s <= a / 2 + a / 50 + 1, "{s} of {a}");
            // Other side normalised to the same reserve: out = r*s' / (r+s').
            let net = s * (10_000 - fee as i128) / 10_000;
            let out = r * net / (r + net);
            let want = (a - s) * (r - out) / (r + s);
            assert!((out - want).abs() <= a / 1_000_000 + 2, "out {out} want {want}");
        }
    }

    #[test]
    fn single_sided_swap_handles_the_largest_amounts() {
        // 922 billion whole tokens at 7 decimals, the classic-asset maximum.
        let max = i64::MAX as i128;
        let s = single_sided_swap(max, max, 30).unwrap();
        assert!(s > 0 && s < max / 2 + max / 50);
        assert_eq!(single_sided_swap(0, max, 30).unwrap(), 0);
        assert!(single_sided_swap(-1, max, 30).is_err());
    }

    #[test]
    fn share_rounding_favours_the_strategy() {
        let e = Env::default();
        let (shares, nav) = (3_000_000i128, 10_000_000i128);
        let minted = shares_for_deposit(&e, 7, shares, nav);
        assert!(assets_for_shares(&e, minted, shares + minted, nav + 7) <= 7);
        let burned = shares_for_withdraw(&e, 7, shares, nav);
        assert!(burned >= minted);
    }
}
