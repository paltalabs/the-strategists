//! What an attacker, a broken feed or an empty pool can do to the strategy.
use crate::testutils::*;
use defindex_strategy_core::StrategyError as E;
use soroban_sdk::{testutils::{Address as _, Ledger as _}, token::TokenClient, vec, Address};

fn invested(kind: Kind, amount: i128) -> (Fx, Address) {
    let f = setup_with(kind, if amount > 10_000 * ONE { wide_risk() } else { default_risk() });
    let v = f.direct(amount);
    f.s().deposit(&amount, &v);
    f.s().invest(&amount);
    (f, v)
}

#[test]
fn swapping_in_the_pool_cannot_move_the_balance() {
    for kind in [Kind::Volatile, Kind::Stable] {
        for sell_asset in [true, false] {
            let (f, v) = invested(kind, 50_000 * ONE);
            let before = f.s().report();
            // Half the pool's depth in one swap.
            let token = if sell_asset { f.asset.clone() } else { f.pair.clone() };
            let depth = if kind == Kind::Volatile && !sell_asset { POOL_DEPTH / 16 } else { POOL_DEPTH / 2 };
            f.trade(&token, depth);
            let during = f.s().report();
            // The only change is the fee the attacker paid: never down, and up by no more than
            // the strategy's part of a 0.1% fee.
            assert!(during.nav >= before.nav - 1, "{kind:?} {} -> {}", before.nav, during.nav);
            let paid = 1_000 * ONE;
            assert!(during.nav - before.nav < paid / 10, "{kind:?} rose {}", during.nav - before.nav);
            assert_eq!(during.nav - before.nav, f.s().balance(&v) - before.nav);
        }
    }
}

#[test]
fn a_sandwich_around_deposit_and_withdraw_loses_money() {
    for kind in [Kind::Volatile, Kind::Stable] {
        for sell_asset in [true, false] {
            let f = setup_with(kind, wide_risk());
            let (owner, attacker) = (f.user(50_000 * ONE), f.user(200_000 * ONE));
            f.user_deposit(&owner, 50_000 * ONE);
            f.allocate(50_000 * ONE);
            let swapper = Address::generate(&f.e);
            let (token, amount) = match (kind, sell_asset) {
                (_, true) => (f.asset.clone(), 300_000 * ONE),
                (Kind::Volatile, false) => (f.pair.clone(), 300_000 * ONE / 8),
                (Kind::Stable, false) => (f.pair.clone(), 300_000 * ONE),
            };
            mint(&f.e, &token, &swapper, amount);
            let i = f.idx(&token);
            // Push the pool, deposit, push it back, leave.
            let out = f.p().swap(&swapper, &i, &(1 - i), &(amount as u128), &0);
            f.user_deposit(&attacker, 200_000 * ONE);
            f.p().swap(&swapper, &(1 - i), &i, &out, &0);
            // The vault pays from its idle funds. A sliver may need the strategy: leave it out.
            let shares = f.bal(&f.vault, &attacker);
            let kept = shares / 1_000;
            f.v().withdraw(&(shares - kept), &vec![&f.e, 0], &attacker);
            let total = f.s().balance(&f.vault) + f.bal(&f.asset, &f.vault);
            let kept_value = kept * total / f.v().total_supply();
            let deposit_gain = f.bal(&f.asset, &attacker) + kept_value - 200_000 * ONE;
            let swap_loss = amount - f.bal(&token, &swapper);
            let swap_loss = if token == f.pair && kind == Kind::Volatile { swap_loss * 8 } else { swap_loss };
            assert!(deposit_gain < swap_loss, "{kind:?} gained {deposit_gain}, paid {swap_loss}");
        }
    }
}

#[test]
fn the_keeper_cannot_trade_against_a_pushed_pool() {
    for kind in [Kind::Volatile, Kind::Stable] {
        let f = setup(kind);
        let v = f.direct(20_000 * ONE);
        f.s().deposit(&(20_000 * ONE), &v);
        let lp = f.s().invest(&(10_000 * ONE));
        // Someone dumps the pair token: the pool now pays far too little for it.
        f.trade(&f.pair, if kind == Kind::Volatile { POOL_DEPTH / 32 } else { POOL_DEPTH * 95 / 100 });
        assert_eq!(f.s().try_invest(&(10_000 * ONE)), Err(Ok(E::ExternalError)), "{kind:?}");
        assert_eq!(f.s().try_divest(&lp), Err(Ok(E::ExternalError)), "{kind:?}");
        // The balance did not move, and idle money still leaves.
        f.s().withdraw(&(10_000 * ONE), &v, &v);
        assert_eq!(f.bal(&f.asset, &v), 10_000 * ONE);
        // Money in the pool waits for a fair price instead of selling at a bad one.
        assert!(f.s().try_withdraw(&(5_000 * ONE), &v, &v).is_err());
    }
}

#[test]
fn a_wrong_feed_that_disagrees_with_the_pool_stops_trading() {
    let (f, v) = invested(Kind::Volatile, 10_000 * ONE);
    mint(&f.e, &f.asset, &v, 10_000 * ONE);
    f.s().deposit(&(10_000 * ONE), &v);
    f.set_pair_price(E14 * 103 / 100);
    assert_eq!(f.s().try_invest(&(10_000 * ONE)), Err(Ok(E::ExternalError)));
    assert_eq!(f.s().try_divest(&1_000), Err(Ok(E::ExternalError)));
}

#[test]
fn a_dead_or_stale_feed_fails_every_priced_call() {
    for kill in 0..4 {
        let (f, v) = invested(Kind::Volatile, 10_000 * ONE);
        let u = f.direct(ONE);
        match kill {
            0 => f.f().set_down(&true),
            1 => f.e.ledger().set_timestamp(START + 901),
            2 => f.set_pair_price(0),
            _ => f.set_pair_price(-1),
        }
        let err = Err(Ok(E::ExternalError));
        assert_eq!(f.s().try_balance(&v), err, "case {kill}");
        assert_eq!(f.s().try_deposit(&ONE, &v), err);
        assert_eq!(f.s().try_withdraw(&ONE, &v, &v), err);
        assert_eq!(f.s().try_harvest(&f.keeper, &None), Err(Ok(E::ExternalError)));
        assert_eq!(f.s().try_divest(&1), err);
        assert!(f.s().try_report().is_err());
        // An address without shares needs no price.
        assert_eq!(f.s().balance(&u), 0);
    }
    // One second earlier the price is still good.
    let (f, v) = invested(Kind::Volatile, 10_000 * ONE);
    f.e.ledger().set_timestamp(START + 900);
    assert!(f.s().balance(&v) > 0);
}

#[test]
fn emergency_unwind_is_only_for_a_dead_feed() {
    for kind in [Kind::Volatile, Kind::Stable] {
        let (f, v) = invested(kind, 10_000 * ONE);
        assert_eq!(f.s().try_emergency_unwind(&ONE), Err(Ok(E::NotAuthorized)));
        f.f().set_down(&true);
        assert_eq!(f.s().try_emergency_unwind(&(10_000 * ONE)), Err(Ok(E::UnderlyingAmountBelowMin)));
        let got = f.s().emergency_unwind(&(9_900 * ONE));
        assert!(got >= 9_900 * ONE);
        assert!(f.s().balance(&v) >= got);
        f.s().withdraw(&f.s().balance(&v), &v, &v);
        assert_eq!(f.s().try_emergency_unwind(&1), Err(Ok(E::InsufficientBalance)));
    }
}

#[test]
fn the_first_depositor_cannot_inflate_the_share_price() {
    let f = setup(Kind::Stable);
    let (attacker, v) = (f.user(50_000 * ONE), f.direct(20_000 * ONE));
    f.s().deposit(&1, &v);
    TokenClient::new(&f.e, &f.asset).transfer(&attacker, &f.strategy, &(50_000 * ONE));
    // The next deposit still mints shares worth what was paid in.
    let before = f.s().balance(&v);
    f.s().deposit(&(10_000 * ONE), &v);
    let added = f.s().balance(&v) - before;
    assert!(added >= 10_000 * ONE * 99 / 100, "{added}");
}

#[test]
fn tokens_sent_by_strangers_create_no_position_and_no_price_dependency() {
    let f = setup(Kind::Volatile);
    let v = f.direct(1_000 * ONE);
    f.s().deposit(&(1_000 * ONE), &v);
    let stranger = Address::generate(&f.e);
    mint(&f.e, &f.pair, &stranger, 100 * ONE);
    TokenClient::new(&f.e, &f.pair).transfer(&stranger, &f.strategy, &(10 * ONE));
    mint(&f.e, &f.asset, &stranger, 800 * ONE);
    let mut amounts = vec![&f.e, 0u128, 0u128];
    amounts.set(f.idx(&f.asset), 720 * ONE as u128);
    amounts.set(f.idx(&f.pair), 90 * ONE as u128);
    let (_, lp) = f.p().deposit(&stranger, &amounts, &0);
    TokenClient::new(&f.e, &f.p().share_id()).transfer(&stranger, &f.strategy, &(lp as i128));
    f.f().set_down(&true);
    assert_eq!(f.s().balance(&v), 1_000 * ONE);
    f.s().withdraw(&(1_000 * ONE), &v, &v);
}

#[test]
fn a_depleted_pool_never_pays_out_less_than_asked() {
    for kind in [Kind::Volatile, Kind::Stable] {
        let (f, v) = invested(kind, 50_000 * ONE);
        // Everyone else leaves: the strategy is now practically the whole pool.
        let deep = f.s().balance(&v);
        f.drain_other_liquidity();
        let b = f.s().balance(&v);
        assert!(close(b, deep, deep / 1_000_000 + 1), "{kind:?} value must not depend on depth: {deep} {b}");
        // One full exit would sell half the pool to itself: refused, not underpaid.
        assert!(f.s().try_withdraw(&b, &v, &v).is_err(), "{kind:?}");
        assert_eq!(f.bal(&f.asset, &v), 0);
        // Liquidity returns, and so does the exit.
        f.refill();
        f.s().withdraw(&f.s().balance(&v), &v, &v);
        assert!(f.bal(&f.asset, &v) >= b - 1);
    }
}

#[test]
fn keeper_trades_cannot_lose_more_than_the_daily_limit() {
    let f = setup(Kind::Volatile);
    let v = f.direct(50_000 * ONE);
    f.s().deposit(&(50_000 * ONE), &v);
    let start = f.s().report().nav;
    let mut rounds = 0;
    loop {
        let idle = f.s().report().idle;
        let Ok(Ok(lp)) = f.s().try_invest(&idle) else { break };
        if f.s().try_divest(&lp).is_err() {
            break;
        }
        rounds += 1;
        assert!(rounds < 100, "no daily limit");
    }
    let r = f.s().report();
    assert!(start - r.nav <= start * 150 / 10_000, "lost {}", start - r.nav);
    // Users are not affected by the keeper's limit, and the next day trading resumes.
    f.s().withdraw(&(1_000 * ONE), &v, &v);
    f.pass(DAY);
    if f.s().report().lp > 0 {
        f.s().divest(&(f.s().report().lp / 2));
    } else {
        f.s().invest(&(10_000 * ONE));
    }
}
