//! Money flows of the strategy alone, against the real pools.
use crate::storage::Risk;
use crate::testutils::*;
use defindex_strategy_core::StrategyError as E;
use soroban_sdk::{testutils::Address as _, Address, Bytes};

const BOTH: [Kind; 2] = [Kind::Volatile, Kind::Stable];

#[test]
fn deposit_takes_the_exact_amount_and_reports_no_gain_or_loss() {
    for kind in BOTH {
        let f = setup(kind);
        let v = f.direct(1_000 * ONE);
        assert_eq!(f.s().deposit(&(600 * ONE), &v), 600 * ONE);
        assert_eq!(f.s().deposit(&(400 * ONE), &v), 1_000 * ONE);
        assert_eq!(f.bal(&f.asset, &v), 0);
        assert_eq!(f.bal(&f.asset, &f.strategy), 1_000 * ONE);
        assert_eq!(f.s().position(&v).principal, 1_000 * ONE);
        assert_eq!(f.s().report().lp, 0);
    }
}

#[test]
fn invest_swaps_to_the_pool_ratio_and_provides_both_tokens() {
    for kind in BOTH {
        let f = setup(kind);
        let v = f.direct(10_000 * ONE);
        f.s().deposit(&(10_000 * ONE), &v);
        let lp = f.s().invest(&(10_000 * ONE));
        let r = f.s().report();
        assert_eq!(r.lp, lp);
        assert_eq!(f.bal(&f.p().share_id(), &f.strategy), lp);
        // Practically everything is in the pool: the leftovers are rounding.
        assert!(r.idle < ONE, "{kind:?} idle {}", r.idle);
        assert!(f.bal(&f.pair, &f.strategy) < ONE / 10);
        // Half of it paid a 0.1% fee and moved the pool about 1% of half the depth.
        assert!(r.lp_value > 9_940 * ONE && r.lp_value < 10_000 * ONE, "{kind:?} value {}", r.lp_value);
        assert_eq!(r.nav, r.idle + r.lp_value * 9_950 / 10_000);
        assert_eq!(r.fees, 0, "own swap is not income");
    }
}

#[test]
fn trading_fees_grow_the_balance_and_are_counted_apart() {
    for kind in BOTH {
        let f = setup_with(kind, wide_risk());
        let v = f.direct(100_000 * ONE);
        f.s().deposit(&(100_000 * ONE), &v);
        f.s().invest(&(100_000 * ONE));
        let before = f.s().report();
        f.volume(50_000 * ONE, 10);
        let after = f.s().report();
        assert!(after.nav > before.nav, "{kind:?}");
        assert!(after.fees > 0 && after.emissions == 0);
        // 1M of volume at 0.1%, half of it for LPs, and the strategy owns about a twentieth of
        // the volatile pool's 2M (a twentieth of the stable pool's too).
        let gain = after.lp_value - before.lp_value;
        assert!(close(gain, after.fees, after.fees / 100 + 2 * ONE / 10), "{kind:?} gain {gain} fees {}", after.fees);
        // Booking the fees changes nothing but where they are recorded.
        f.s().harvest(&f.keeper, &None);
        assert!(close(f.s().report().fees, after.fees, 1));
        assert_eq!(f.s().report().nav, after.nav);
    }
}

#[test]
fn fees_match_the_pool_to_the_stroop() {
    let f = setup_with(Kind::Volatile, wide_risk());
    let v = f.direct(100_000 * ONE);
    f.s().deposit(&(100_000 * ONE), &v);
    f.s().invest(&(100_000 * ONE));
    let k = |f: &Fx| {
        let r = f.p().get_reserves();
        crate::math::isqrt(r.get(0).unwrap() * r.get(1).unwrap()) as i128
    };
    let (lp, total) = (f.s().report().lp, f.p().get_total_shares() as i128);
    let k0 = k(&f);
    f.volume(20_000 * ONE, 5);
    let k1 = k(&f);
    // The same quantity computed from raw reserves: 2 * dk * sqrt(price) * lp / total.
    let sqrt_price = crate::math::isqrt(8 * 1_000_000_000_000_000_000_000_000) as i128;
    let expected = soroban_sdk::I256::from_i128(&f.e, 2 * (k1 - k0) * lp)
        .mul(&soroban_sdk::I256::from_i128(&f.e, sqrt_price))
        .div(&soroban_sdk::I256::from_i128(&f.e, total))
        .div(&soroban_sdk::I256::from_i128(&f.e, 1_000_000_000_000))
        .to_i128()
        .unwrap();
    assert!(close(f.s().report().fees, expected, 2), "{} vs {expected}", f.s().report().fees);
}

#[test]
fn withdraw_pays_from_idle_first_and_then_from_the_pool() {
    for kind in BOTH {
        let f = setup(kind);
        let v = f.direct(10_000 * ONE);
        f.s().deposit(&(10_000 * ONE), &v);
        f.s().invest(&(9_000 * ONE));
        let lp = f.s().report().lp;
        f.s().withdraw(&(500 * ONE), &v, &v);
        assert_eq!(f.s().report().lp, lp, "idle was enough");
        let left = f.s().withdraw(&(2_000 * ONE), &v, &v);
        assert_eq!(f.bal(&f.asset, &v), 2_500 * ONE);
        assert!(f.s().report().lp < lp);
        assert_eq!(left, f.s().balance(&v));
    }
}

#[test]
fn a_full_exit_always_delivers_the_reported_balance() {
    for kind in BOTH {
        for amount in [1, 7, ONE, 10_000 * ONE, 50_000 * ONE] {
            let f = setup_with(kind, wide_risk());
            let v = f.direct(amount);
            f.s().deposit(&amount, &v);
            let _ = f.s().try_invest(&amount);
            f.volume(10_000 * ONE, 2);
            let b = f.s().balance(&v);
            let left = f.s().withdraw(&b, &v, &v);
            assert_eq!(f.bal(&f.asset, &v), b, "{kind:?} {amount}");
            assert_eq!(left, f.s().balance(&v));
            // The unused part of the exit-cost reserve is still the vault's, and now idle.
            assert_eq!(f.s().report().lp, 0);
            assert!(left >= f.s().report().nav * 99 / 100 - 1);
            if left > 0 {
                f.s().withdraw(&left, &v, &v);
            }
            assert!(f.s().balance(&v) <= 1);
        }
    }
}

#[test]
fn exits_never_take_from_whoever_stays() {
    for kind in BOTH {
        let f = setup_with(kind, wide_risk());
        let (a, b) = (f.user(20_000 * ONE), f.user(20_000 * ONE));
        f.user_deposit(&a, 20_000 * ONE);
        f.user_deposit(&b, 20_000 * ONE);
        for _ in 0..4 {
            f.allocate(10_000 * ONE);
        }
        // What one of b's shares is worth, with 12 decimals.
        let per_share = || f.s().balance(&f.vault) * 1_000_000_000_000 / f.v().total_supply();
        for shares in [1_000, 12_345_678, 5_000 * ONE, f.bal(&f.vault, &a) - 5_000 * ONE - 12_346_678] {
            let stays = per_share();
            f.g().request(&f.vault, &a, &shares);
            f.pass(DAY);
            f.g().claim(&f.vault, &a, &0);
            assert!(per_share() >= stays, "{kind:?} {shares}");
        }
        assert_eq!(f.bal(&f.vault, &a), 0);
    }
}

#[test]
fn a_second_vault_waits_until_the_first_has_left() {
    let f = setup(Kind::Stable);
    let (a, b) = (f.direct(100 * ONE), f.direct(100 * ONE));
    f.s().deposit(&(100 * ONE), &a);
    assert_eq!(f.s().try_deposit(&ONE, &b), Err(Ok(E::NotAuthorized)));
    f.s().withdraw(&(100 * ONE), &a, &a);
    f.s().deposit(&(100 * ONE), &b);
    assert_eq!(f.s().try_deposit(&ONE, &a), Err(Ok(E::NotAuthorized)));
}

#[test]
fn a_full_exit_tolerates_an_ordinary_gap_between_pool_and_oracle() {
    // The deployment limits of the XLM market: 2% slippage, 1.5% held back for the exit.
    let risk = Risk { max_slippage_bps: 200, max_deviation_bps: 200, exit_cost_bps: 150, ..default_risk() };
    // The pair token is worth `gap` bps more at the oracle than the pool pays for it.
    for (gap, leaves) in [(0, true), (50, true), (100, true), (300, false)] {
        let f = setup_with(Kind::Volatile, risk.clone());
        let v = f.direct(10_000 * ONE);
        f.s().deposit(&(10_000 * ONE), &v);
        f.s().invest(&(10_000 * ONE));
        f.arbitrage();
        let price = f.f().lastprice(&sep_40_oracle::Asset::Stellar(f.pair.clone())).unwrap().price;
        f.set_pair_price(price * (10_000 + gap) / 10_000);
        let all = f.s().balance(&v);
        assert_eq!(f.s().try_withdraw(&all, &v, &v).is_ok(), leaves, "gap {gap}");
        // Refused, not lost: it works again once the pool has caught up.
        if !leaves {
            f.arbitrage();
            f.s().withdraw(&f.s().balance(&v), &v, &v);
        }
    }
}

#[test]
fn dust_withdrawals_work_and_leave_no_unusable_position() {
    for kind in BOTH {
        let f = setup(kind);
        let v = f.direct(ONE);
        f.s().deposit(&ONE, &v);
        f.s().invest(&ONE);
        let mut paid = 0;
        for amount in [1, 2, 3, 10, 1_000, ONE / 2, ONE / 4] {
            f.s().withdraw(&amount, &v, &v);
            paid += amount;
            assert_eq!(f.bal(&f.asset, &v), paid, "{kind:?} {amount}");
        }
        f.s().withdraw(&f.s().balance(&v), &v, &v);
        assert_eq!(f.s().report().lp, 0);
        assert!(f.bal(&f.asset, &v) > ONE * 98 / 100);
    }
}

#[test]
fn a_new_deposit_does_not_dilute_earlier_fees() {
    let f = setup_with(Kind::Volatile, wide_risk());
    let a = f.direct(100_000 * ONE);
    f.s().deposit(&(50_000 * ONE), &a);
    f.s().invest(&(50_000 * ONE));
    f.volume(50_000 * ONE, 10);
    let earned = f.s().balance(&a);
    let fees = f.s().report().fees;
    f.s().deposit(&(50_000 * ONE), &a);
    assert!(close(f.s().balance(&a), earned + 50_000 * ONE, 1));
    assert_eq!(f.s().report().fees, fees);
}

#[test]
fn a_price_move_shows_up_as_impermanent_loss_not_as_fees() {
    let f = setup(Kind::Volatile);
    let v = f.direct(10_000 * ONE);
    f.s().deposit(&(10_000 * ONE), &v);
    f.s().invest(&(10_000 * ONE));
    let before = f.s().report();
    // The pair doubles against the asset: value * sqrt(2), whether or not the pool followed yet.
    f.set_pair_price(2 * E14);
    let after = f.s().report();
    assert!(close(after.lp_value * 1_000_000 / before.lp_value, 1_414_213, 2));
    assert_eq!(after.fees, before.fees);
    // Holding 50/50 would be worth 1.5x: the loss against holding is 5.72%.
    let loss_bps = 10_000 - after.lp_value * 10_000 / (before.lp_value * 3 / 2);
    assert!((571..=573).contains(&loss_bps), "{loss_bps}");
}

#[test]
fn a_depeg_lowers_a_stable_position_and_a_premium_does_not_raise_it() {
    let f = setup(Kind::Stable);
    let v = f.direct(10_000 * ONE);
    f.s().deposit(&(10_000 * ONE), &v);
    f.s().invest(&(10_000 * ONE));
    let par = f.s().report().lp_value;
    f.set_pair_price(E14 * 105 / 100);
    assert_eq!(f.s().report().lp_value, par);
    f.set_pair_price(E14 * 95 / 100);
    assert!(close(f.s().report().lp_value, par * 95 / 100, 1));
}

#[test]
fn divest_returns_the_position_to_idle_even_when_paused() {
    for kind in BOTH {
        let f = setup(kind);
        let v = f.direct(10_000 * ONE);
        f.s().deposit(&(10_000 * ONE), &v);
        let lp = f.s().invest(&(10_000 * ONE));
        f.s().set_paused(&f.admin, &true);
        let got = f.s().divest(&(lp / 2)) + f.s().divest(&(lp - lp / 2));
        assert!(got > 9_900 * ONE);
        let r = f.s().report();
        assert_eq!((r.lp, r.lp_value), (0, 0));
        assert_eq!(r.nav, r.idle);
        // Nothing in the pool, so a dead feed no longer matters.
        f.f().set_down(&true);
        f.s().withdraw(&f.s().balance(&v), &v, &v);
        assert!(f.bal(&f.asset, &v) > 9_900 * ONE);
    }
}

#[test]
fn rewards_are_claimed_sold_and_reported_apart_from_fees() {
    let f = setup(Kind::Volatile);
    let v = f.direct(10_000 * ONE);
    mint(&f.e, &f.reward, &f.pool, 10_000_000 * ONE);
    f.reward_rate(ONE as u128 * 10);
    f.s().deposit(&(10_000 * ONE), &v);
    f.s().invest(&(10_000 * ONE));
    f.pass(DAY);
    let before = f.s().report();
    let min = |n: i128| Some(Bytes::from_array(&f.e, &n.to_be_bytes()));

    f.s().harvest(&f.keeper, &None);
    assert_eq!(f.s().report().emissions, 0, "no minimum, no sale");
    assert!(f.s().try_harvest(&f.keeper, &min(0)).is_err());
    assert!(f.s().try_harvest(&f.keeper, &min(1_000_000 * ONE)).is_err(), "minimum enforced");
    assert_eq!(f.s().try_harvest(&f.keeper, &Some(Bytes::from_array(&f.e, &[1; 3]))), Err(Ok(E::InvalidArgument)));

    f.s().harvest(&f.keeper, &min(ONE / 100));
    let after = f.s().report();
    assert!(after.emissions > 0);
    assert_eq!(after.fees, before.fees);
    assert_eq!(after.idle, before.idle + after.emissions);
    assert_eq!(f.bal(&f.reward, &f.strategy), 0);
    // Nothing left to claim: a no-op, not an error.
    f.s().harvest(&f.keeper, &min(1));
    assert_eq!(f.s().report().emissions, after.emissions);
}

#[test]
fn amounts_that_make_no_sense_are_refused() {
    let f = setup(Kind::Volatile);
    let v = f.direct(100 * ONE);
    for bad in [0, -1, i128::MIN] {
        assert_eq!(f.s().try_deposit(&bad, &v), Err(Ok(E::OnlyPositiveAmountAllowed)));
        assert_eq!(f.s().try_withdraw(&bad, &v, &v), Err(Ok(E::OnlyPositiveAmountAllowed)));
        assert_eq!(f.s().try_invest(&bad), Err(Ok(E::OnlyPositiveAmountAllowed)));
        assert_eq!(f.s().try_divest(&bad), Err(Ok(E::OnlyPositiveAmountAllowed)));
        assert_eq!(f.s().try_emergency_unwind(&bad), Err(Ok(E::OnlyPositiveAmountAllowed)));
    }
    assert!(f.s().try_deposit(&i128::MAX, &v).is_err());
    f.s().deposit(&(100 * ONE), &v);
    assert_eq!(f.s().try_withdraw(&(100 * ONE + 1), &v, &v), Err(Ok(E::InsufficientBalance)));
    assert_eq!(f.s().try_withdraw(&i128::MAX, &v, &v), Err(Ok(E::InsufficientBalance)));
    assert_eq!(f.s().try_invest(&(100 * ONE + 1)), Err(Ok(E::InsufficientBalance)));
    assert_eq!(f.s().try_divest(&1), Err(Ok(E::InsufficientBalance)));
    assert_eq!(f.s().try_invest(&(ONE - 1)), Err(Ok(E::AmountBelowMinDust)));
    assert_eq!(f.s().balance(&Address::generate(&f.e)), 0);
}

#[test]
fn large_amounts_do_not_overflow() {
    // The deepest pool a classic asset allows: 10% of the i64 supply on each side.
    let f = setup_with(Kind::Stable, Risk { max_invested: i64::MAX as i128, ..default_risk() });
    let huge = i64::MAX as i128 / 10;
    let lp = Address::generate(&f.e);
    mint(&f.e, &f.asset, &lp, huge);
    mint(&f.e, &f.pair, &lp, huge);
    f.p().deposit(&lp, &soroban_sdk::vec![&f.e, huge as u128, huge as u128], &0);
    let v = f.direct(huge / 10);
    f.s().deposit(&(huge / 10), &v);
    f.s().invest(&(huge / 10));
    let b = f.s().balance(&v);
    assert!(b > huge / 10 * 99 / 100);
    f.s().withdraw(&b, &v, &v);
    assert_eq!(f.bal(&f.asset, &v), b);
}

#[test]
fn caps_limit_what_the_keeper_can_put_in_the_pool() {
    let f = setup_with(Kind::Stable, Risk { max_invested: 5_000 * ONE, ..default_risk() });
    let v = f.direct(10_000 * ONE);
    f.s().deposit(&(10_000 * ONE), &v);
    assert_eq!(f.s().try_invest(&(6_000 * ONE)), Err(Ok(E::InvalidArgument)));
    f.s().invest(&(4_000 * ONE));
    assert_eq!(f.s().try_invest(&(2_000 * ONE)), Err(Ok(E::InvalidArgument)));

    let f = setup_with(Kind::Stable, Risk { max_pool_share_bps: 50, ..default_risk() });
    let v = f.direct(20_000 * ONE);
    f.s().deposit(&(20_000 * ONE), &v);
    assert_eq!(f.s().try_invest(&(20_000 * ONE)), Err(Ok(E::InvalidArgument)));
    f.s().invest(&(9_000 * ONE));
}
