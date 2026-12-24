//! Who may call what, and what a deployment accepts.
use crate::storage::{Oracle, Risk};
use crate::testutils::*;
use crate::AquariusLpStrategy;
use defindex_strategy_core::StrategyError as E;
use sep_40_oracle::Asset;
use soroban_sdk::{
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    Address, IntoVal, Val, Vec,
};
use std::panic::{catch_unwind, AssertUnwindSafe};
extern crate std;

/// Signs one call, and only that call, as `who`.
fn sign(f: &Fx, who: &Address, fn_name: &str, args: Vec<Val>) {
    f.e.mock_auths(&[MockAuth {
        address: who,
        invoke: &MockAuthInvoke { contract: &f.strategy, fn_name, args, sub_invokes: &[] },
    }]);
}

#[test]
fn privileged_calls_need_their_own_role() {
    let f = setup(Kind::Stable);
    let v = f.direct(100 * ONE);
    f.s().deposit(&(100 * ONE), &v);
    let lp = f.s().invest(&(50 * ONE));
    let e = &f.e;
    let other = Address::generate(e);
    let risk = f.s().risk();
    // Everyone but the right role signs, one at a time; nothing may pass.
    for who in [&other, &f.keeper, &v, &f.vault] {
        sign(&f, who, "set_vault", (&other, true).into_val(e));
        assert!(f.s().try_set_vault(&other, &true).is_err());
        sign(&f, who, "set_keeper", (&other,).into_val(e));
        assert!(f.s().try_set_keeper(&other).is_err());
        sign(&f, who, "set_risk", (risk.clone(),).into_val(e));
        assert!(f.s().try_set_risk(&risk).is_err());
        sign(&f, who, "propose_admin", (&other,).into_val(e));
        assert!(f.s().try_propose_admin(&other).is_err());
        sign(&f, who, "emergency_unwind", (1i128,).into_val(e));
        assert!(f.s().try_emergency_unwind(&1).is_err());
        sign(&f, who, "set_paused", (who, false).into_val(e));
        assert!(f.s().try_set_paused(who, &false).is_err());
    }
    for who in [&other, &f.admin, &v, &f.vault] {
        sign(&f, who, "invest", (ONE,).into_val(e));
        assert!(f.s().try_invest(&ONE).is_err());
        sign(&f, who, "divest", (lp,).into_val(e));
        assert!(f.s().try_divest(&lp).is_err());
        sign(&f, who, "harvest", (who, ()).into_val(e));
        assert!(f.s().try_harvest(who, &None).is_err());
    }
    // Shares move only for the vault that owns them.
    for who in [&other, &f.admin, &f.keeper] {
        sign(&f, who, "withdraw", (ONE, &v, &v).into_val(e));
        assert!(f.s().try_withdraw(&ONE, &v, &v).is_err());
        sign(&f, who, "withdraw", (ONE, who, who).into_val(e));
        assert!(f.s().try_withdraw(&ONE, who, who).is_err());
    }
    // And the right roles do pass, with only their own signature.
    sign(&f, &f.keeper, "invest", (10 * ONE,).into_val(e));
    f.s().invest(&(10 * ONE));
    sign(&f, &f.keeper, "divest", (lp,).into_val(e));
    f.s().divest(&lp);
    sign(&f, &v, "withdraw", (ONE, &v, &v).into_val(e));
    f.s().withdraw(&ONE, &v, &v);
    sign(&f, &f.admin, "set_keeper", (&other,).into_val(e));
    f.s().set_keeper(&other);
    assert_eq!(f.s().roles().keeper, other);
}

#[test]
fn only_allowlisted_vaults_deposit_and_delisted_ones_can_still_leave() {
    let f = setup(Kind::Stable);
    let u = f.user(100 * ONE);
    assert_eq!(f.s().try_deposit(&ONE, &u), Err(Ok(E::NotAuthorized)));
    f.s().set_vault(&u, &true);
    f.s().deposit(&(100 * ONE), &u);
    f.s().set_vault(&u, &false);
    assert!(!f.s().is_allowed(&u));
    assert_eq!(f.s().try_deposit(&ONE, &u), Err(Ok(E::NotAuthorized)));
    assert_eq!(f.s().withdraw(&(100 * ONE), &u, &u), 0);
}

#[test]
fn money_leaves_only_to_the_vault_or_the_exit_contract() {
    let f = setup(Kind::Stable);
    let v = f.direct(100 * ONE);
    f.s().deposit(&(100 * ONE), &v);
    for to in [&f.admin, &f.keeper, &f.manager, &f.vault, &Address::generate(&f.e)] {
        assert_eq!(f.s().try_withdraw(&ONE, &v, to), Err(Ok(E::NotAuthorized)));
    }
    f.s().withdraw(&ONE, &v, &f.gate);
    f.s().withdraw(&ONE, &v, &v);
}

#[test]
fn pausing_stops_money_going_in_and_never_out() {
    let f = setup(Kind::Stable);
    let v = f.direct(100 * ONE);
    f.s().deposit(&(50 * ONE), &v);
    f.s().set_paused(&f.keeper, &true);
    assert_eq!(f.s().try_deposit(&ONE, &v), Err(Ok(E::NotAuthorized)));
    assert_eq!(f.s().try_invest(&ONE), Err(Ok(E::NotAuthorized)));
    f.s().withdraw(&ONE, &v, &v);
    assert_eq!(f.s().try_set_paused(&f.keeper, &false), Err(Ok(E::NotAuthorized)));
    f.s().set_paused(&f.admin, &false);
    f.s().deposit(&ONE, &v);
}

#[test]
fn price_limits_can_only_be_tightened() {
    let f = setup(Kind::Stable);
    let r = default_risk();
    let refused = Err(Ok(E::InvalidArgument));
    for bad in [
        Risk { max_slippage_bps: r.max_slippage_bps + 1, ..r.clone() },
        Risk { max_slippage_bps: f.p().get_fee_fraction() + 29, ..r.clone() },
        Risk { max_deviation_bps: r.max_deviation_bps + 1, ..r.clone() },
        Risk { exit_cost_bps: r.exit_cost_bps - 1, ..r.clone() },
        Risk { exit_cost_bps: r.exit_cost_bps + 1, ..r.clone() },
        Risk { max_invested: 0, ..r.clone() },
        Risk { max_pool_share_bps: 5_001, ..r.clone() },
    ] {
        assert_eq!(f.s().try_set_risk(&bad), refused);
    }
    let tighter = Risk { max_invested: 1, max_pool_share_bps: 5_000, max_slippage_bps: 60, max_deviation_bps: 10, ..r.clone() };
    f.s().set_risk(&tighter);
    assert_eq!(f.s().risk(), tighter);
    assert_eq!(f.s().try_set_risk(&r), refused);
}

#[test]
fn admin_changes_hands_in_two_steps() {
    let f = setup(Kind::Stable);
    let next = Address::generate(&f.e);
    assert_eq!(f.s().try_accept_admin(), Err(Ok(E::NotAuthorized)));
    f.s().propose_admin(&next);
    assert_eq!(f.s().roles().admin, f.admin);
    sign(&f, &f.admin, "accept_admin", ().into_val(&f.e));
    assert!(f.s().try_accept_admin().is_err());
    sign(&f, &next, "accept_admin", ().into_val(&f.e));
    f.s().accept_admin();
    let roles = f.s().roles();
    assert_eq!((roles.admin, roles.pending_admin), (next, None));
}

#[test]
fn anyone_can_keep_the_contract_alive() {
    let f = setup(Kind::Stable);
    f.e.set_auths(&[]);
    f.s().extend_ttl();
    assert_eq!(f.s().asset(), f.asset);
    assert_eq!(f.s().config().pool, f.pool);
    assert_eq!(f.s().reward_route().unwrap().token, f.reward);
}

#[test]
fn a_wrong_deployment_stores_nothing() {
    let f = setup(Kind::Volatile);
    let oracle = f.s().config().oracle;
    let route = f.s().reward_route();
    let deploy = |asset: &Address, pool: &Address, oracle: Oracle, risk: Risk| {
        let args = init_args(&f.e, &f.admin, &f.keeper, &f.gate, pool, oracle, route.clone(), risk);
        catch_unwind(AssertUnwindSafe(|| f.e.register(AquariusLpStrategy, (asset.clone(), args)))).is_ok()
    };
    let r = default_risk;
    assert!(deploy(&f.asset, &f.pool, oracle.clone(), r()));
    assert!(!deploy(&f.reward, &f.pool, oracle.clone(), r()), "asset not in the pool");
    assert!(!deploy(&f.asset, &f.pool, Oracle { max_age: 0, ..oracle.clone() }, r()));
    assert!(!deploy(&f.asset, &f.pool, Oracle { max_age: 3_601, ..oracle.clone() }, r()));
    assert!(!deploy(&f.asset, &f.pool, Oracle { pair: Asset::Stellar(f.reward.clone()), ..oracle.clone() }, r()), "no price");
    assert!(!deploy(&f.asset, &f.pool, oracle.clone(), Risk { max_slippage_bps: 501, ..r() }));
    assert!(!deploy(&f.asset, &f.pool, oracle.clone(), Risk { max_slippage_bps: f.p().get_fee_fraction() + 29, ..r() }));
    assert!(!deploy(&f.asset, &f.pool, oracle.clone(), Risk { max_deviation_bps: 501, ..r() }));
    assert!(!deploy(&f.asset, &f.pool, oracle.clone(), Risk { exit_cost_bps: 501, ..r() }));
    assert!(!deploy(&f.asset, &f.pool, oracle.clone(), Risk { exit_cost_bps: 9, ..r() }), "below the pool fee");
    assert!(!deploy(&f.asset, &f.pool, oracle.clone(), Risk { max_invested: 0, ..r() }));
    // The reward pool holds the asset, but its other token is the reward itself.
    f.f().set(&f.reward, &E14, &START);
    assert!(!deploy(&f.asset, &f.reward_pool, Oracle { pair: Asset::Stellar(f.reward.clone()), ..oracle }, r()));
}
