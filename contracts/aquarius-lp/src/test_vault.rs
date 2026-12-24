//! The strategy inside a real DeFindex vault, with users, the exit cooldown and the fee split.
use crate::storage::Risk;
use crate::testutils::*;
use exit_cooldown::ExitError;
use soroban_sdk::{testutils::{Address as _, Ledger as _}, token::TokenClient, vec, Address};

/// Two users in, everything invested. Returns the users.
fn two_users(f: &Fx) -> (Address, Address) {
    let (a, b) = (f.user(20_000 * ONE), f.user(20_000 * ONE));
    f.user_deposit(&a, 20_000 * ONE);
    f.allocate(10_000 * ONE);
    f.allocate(10_000 * ONE);
    f.user_deposit(&b, 10_000 * ONE);
    f.allocate(10_000 * ONE);
    (a, b)
}

fn vault_shares(f: &Fx, who: &Address) -> i128 {
    f.bal(&f.vault, who)
}

/// Redeems all of a user's shares through the cooldown. Returns what arrived.
fn exit(f: &Fx, user: &Address) -> i128 {
    let before = f.bal(&f.asset, user);
    f.g().request(&f.vault, user, &vault_shares(f, user));
    f.pass(DAY);
    let paid = f.g().claim(&f.vault, user, &0);
    assert_eq!(f.bal(&f.asset, user) - before, paid);
    paid
}

#[test]
fn a_user_cannot_leave_before_the_cooldown_by_any_route() {
    for kind in [Kind::Volatile, Kind::Stable] {
        let f = setup_with(kind, wide_risk());
        let (a, b) = two_users(&f);
        let shares = vault_shares(&f, &b);
        // Straight from the vault.
        assert!(f.v().try_withdraw(&shares, &vec![&f.e, 0], &b).is_err());
        // Through another account.
        let c = Address::generate(&f.e);
        TokenClient::new(&f.e, &f.vault).transfer(&b, &c, &shares);
        assert!(f.v().try_withdraw(&shares, &vec![&f.e, 0], &c).is_err());
        // Through the exit contract, too early.
        assert_eq!(f.g().request(&f.vault, &c, &shares), START + DAY);
        f.pass(DAY - 1);
        assert_eq!(f.g().try_claim(&f.vault, &c, &0), Err(Ok(ExitError::CooldownActive)));
        f.pass(1);
        assert!(f.g().claim(&f.vault, &c, &0) > 9_500 * ONE);
        // Nobody else was held up or charged for it.
        assert!(exit(&f, &a) > 19_000 * ONE, "{kind:?}");
    }
}

#[test]
fn money_idle_in_the_vault_is_paid_without_a_cooldown() {
    // A property of the vault, stated in the docs: the cooldown covers the strategy's money.
    let f = setup(Kind::Stable);
    two_users(&f);
    let c = f.user(1_000 * ONE);
    let shares = f.user_deposit(&c, 1_000 * ONE);
    f.v().withdraw(&(shares * 99 / 100), &vec![&f.e, 0], &c);
    assert!(f.bal(&f.asset, &c) > 980 * ONE);
}

#[test]
fn one_users_deposit_does_not_restart_anyone_elses_cooldown() {
    let f = setup(Kind::Stable);
    let (a, _) = two_users(&f);
    f.g().request(&f.vault, &a, &vault_shares(&f, &a));
    f.pass(DAY - 1);
    let late = f.user(1_000 * ONE);
    f.user_deposit(&late, 1_000 * ONE);
    f.allocate(1_000 * ONE);
    f.pass(1);
    assert!(f.g().claim(&f.vault, &a, &0) > 0);
}

#[test]
fn rebalance_rescue_and_fees_never_wait() {
    for kind in [Kind::Volatile, Kind::Stable] {
        let f = setup_with(kind, wide_risk());
        let (a, _) = two_users(&f);
        f.v().rebalance(&f.manager, &vec![&f.e, vault::Instruction::Unwind(f.strategy.clone(), 1_000 * ONE)]);
        assert_eq!(f.bal(&f.asset, &f.vault), 1_000 * ONE);

        let value = f.s().balance(&f.vault);
        f.v().rescue(&f.strategy, &f.manager);
        assert!(f.bal(&f.asset, &f.vault) >= 1_000 * ONE + value - 1);
        assert_eq!(f.s().report().lp, 0);
        // After a rescue the money is in the vault, and users leave without waiting.
        let shares = vault_shares(&f, &a);
        f.v().withdraw(&shares, &vec![&f.e, 0], &a);
        assert!(f.bal(&f.asset, &a) > 19_000 * ONE, "{kind:?}");
    }
}

#[test]
fn a_position_too_big_for_one_trade_leaves_in_steps() {
    let f = setup(Kind::Volatile);
    let a = f.user(60_000 * ONE);
    f.user_deposit(&a, 60_000 * ONE);
    for _ in 0..6 {
        f.allocate(10_000 * ONE);
    }
    // Selling 30,000 worth into this pool at once would cost over 1%: refused, not dumped.
    assert!(f.v().try_rescue(&f.strategy, &f.manager).is_err());
    let step = f.s().report().lp / 6 + 1;
    while f.s().report().lp > 0 {
        f.s().divest(&step.min(f.s().report().lp));
        f.arbitrage();
    }
    f.v().rescue(&f.strategy, &f.manager);
    assert!(f.bal(&f.asset, &f.vault) > 59_000 * ONE);
}

#[test]
fn fees_are_split_between_users_partner_and_protocol() {
    for kind in [Kind::Volatile, Kind::Stable] {
        let f = setup_with(kind, Risk { exit_cost_bps: 50, ..wide_risk() });
        let (a, b) = two_users(&f);
        f.v().report();
        let before = f.s().report();
        f.volume(1_000_000 * ONE, 20);
        let after = f.s().report();
        let gain = after.nav - before.nav;
        assert!(gain > 0);

        // The vault starts from a small loss: the entry cost has to be earned back first.
        let booked = f.v().report().get_unchecked(0).gains_or_losses;
        assert!(booked > 0 && booked <= gain, "{kind:?} booked {booked} of {gain}");
        f.v().lock_fees(&None);
        f.v().distribute_fees(&f.manager);
        let (partner, protocol) = (f.bal(&f.asset, &f.partner), f.bal(&f.asset, &f.protocol));
        assert!(close(partner + protocol, booked * 2_000 / 10_000, 1));
        assert!(close(protocol, (partner + protocol) * 2_000 / 10_000, 1));

        // Each user is paid by their shares, minus the exit reserve. What a leaver's exit did not
        // use of that reserve goes to whoever stays, so the last one out does slightly better.
        let (shares_a, shares_b) = (vault_shares(&f, &a), vault_shares(&f, &b));
        let (paid_a, paid_b) = (exit(&f, &a), exit(&f, &b));
        let (per_a, per_b) = (paid_a * ONE / shares_a, paid_b * ONE / shares_b);
        assert!(per_b >= per_a && close(per_a, per_b, per_a / 50), "{kind:?} {per_a} {per_b}");
        // Every unit is accounted for: users, partner, protocol, and what stays behind.
        let paid = paid_a + paid_b + partner + protocol;
        let left = f.s().report().nav + f.bal(&f.asset, &f.vault);
        assert!(paid + left > 30_000 * ONE, "{kind:?} {}", paid + left);
    }
}

#[test]
fn a_dead_feed_blocks_the_vault_until_the_position_is_unwound() {
    let f = setup_with(Kind::Volatile, wide_risk());
    let (a, _) = two_users(&f);
    f.g().request(&f.vault, &a, &vault_shares(&f, &a));
    f.e.ledger().set_timestamp(START + DAY);
    // The feed was not refreshed: no price, so no deposit, no exit, no rescue.
    assert!(f.g().try_claim(&f.vault, &a, &0).is_err());
    assert!(f.v().try_rescue(&f.strategy, &f.manager).is_err());
    assert!(f.g().get_request(&f.vault, &a).is_some(), "the request survives");
    f.s().emergency_unwind(&(28_500 * ONE));
    assert!(f.g().claim(&f.vault, &a, &0) > 19_000 * ONE);
}

#[test]
fn deposits_through_the_vault_pull_exactly_what_the_vault_authorized() {
    // No blanket auth: only the manager's own signature, so the pull relies on the vault's grant.
    let f = setup(Kind::Stable);
    let a = f.user(100 * ONE);
    f.user_deposit(&a, 100 * ONE);
    let instructions = vec![&f.e, vault::Instruction::Invest(f.strategy.clone(), 100 * ONE)];
    use soroban_sdk::{testutils::{MockAuth, MockAuthInvoke}, IntoVal};
    f.e.mock_auths(&[MockAuth {
        address: &f.manager,
        invoke: &MockAuthInvoke { contract: &f.vault, fn_name: "rebalance", args: (&f.manager, &instructions).into_val(&f.e), sub_invokes: &[] },
    }]);
    f.v().rebalance(&f.manager, &instructions);
    assert_eq!(f.s().balance(&f.vault), 100 * ONE);
}
