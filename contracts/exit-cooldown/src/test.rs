extern crate std;
use super::*;
use soroban_sdk::{
    contract, contractimpl, symbol_short,
    testutils::{Address as _, EnvTestConfig, Ledger as _},
    token::{StellarAssetClient, TokenClient},
};

const DAY: u64 = 86_400;

/// A vault that pays one asset unit per share and is its own share token. `short` pays less.
#[contract]
struct MockVault;

#[contractimpl]
impl MockVault {
    pub fn __constructor(e: Env, asset: Address, short: i128) {
        e.storage().instance().set(&symbol_short!("asset"), &asset);
        e.storage().instance().set(&symbol_short!("short"), &short);
    }
    pub fn mint(e: Env, to: Address, amount: i128) {
        let b = Self::balance(e.clone(), to.clone());
        e.storage().persistent().set(&to, &(b + amount));
    }
    pub fn balance(e: Env, id: Address) -> i128 {
        e.storage().persistent().get(&id).unwrap_or(0)
    }
    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let b = Self::balance(e.clone(), from.clone());
        assert!(b >= amount);
        e.storage().persistent().set(&from, &(b - amount));
        Self::mint(e, to, amount);
    }
    pub fn withdraw(e: Env, withdraw_shares: i128, _min_amounts_out: Vec<i128>, from: Address) -> Vec<i128> {
        from.require_auth();
        let b = Self::balance(e.clone(), from.clone());
        assert!(b >= withdraw_shares);
        e.storage().persistent().set(&from, &(b - withdraw_shares));
        let asset: Address = e.storage().instance().get(&symbol_short!("asset")).unwrap();
        let short: i128 = e.storage().instance().get(&symbol_short!("short")).unwrap();
        TokenClient::new(&e, &asset).transfer(&e.current_contract_address(), &from, &(withdraw_shares - short));
        vec![&e, withdraw_shares]
    }
}

struct Fx {
    e: Env,
    asset: Address,
    vault: Address,
    user: Address,
    gate: Address,
}

fn setup(short: i128) -> Fx {
    let e = Env::new_with_config(EnvTestConfig { capture_snapshot_at_drop: false });
    e.mock_all_auths();
    e.ledger().set_timestamp(1_000);
    let asset = e.register_stellar_asset_contract_v2(Address::generate(&e)).address();
    let vault = e.register(MockVault, (&asset, short));
    StellarAssetClient::new(&e, &asset).mint(&vault, &1_000_000);
    let user = Address::generate(&e);
    MockVaultClient::new(&e, &vault).mint(&user, &1_000);
    let gate = e.register(ExitCooldown, (&asset, DAY));
    Fx { e, asset, vault, user, gate }
}

impl Fx {
    fn g(&self) -> ExitCooldownClient<'_> {
        ExitCooldownClient::new(&self.e, &self.gate)
    }
    fn shares(&self, who: &Address) -> i128 {
        MockVaultClient::new(&self.e, &self.vault).balance(who)
    }
    fn paid(&self) -> i128 {
        TokenClient::new(&self.e, &self.asset).balance(&self.user)
    }
    fn at(&self, t: u64) {
        self.e.ledger().set_timestamp(1_000 + t);
    }
}

#[test]
fn claim_works_exactly_at_the_unlock_time_and_once() {
    let f = setup(0);
    assert_eq!(f.g().request(&f.vault, &f.user, &600), 1_000 + DAY);
    assert_eq!((f.shares(&f.user), f.shares(&f.gate)), (400, 600));
    f.at(DAY - 1);
    assert_eq!(f.g().try_claim(&f.vault, &f.user, &0), Err(Ok(ExitError::CooldownActive)));
    f.at(DAY);
    assert_eq!(f.g().claim(&f.vault, &f.user, &600), 600);
    assert_eq!(f.paid(), 600);
    assert_eq!(f.g().try_claim(&f.vault, &f.user, &0), Err(Ok(ExitError::NoRequest)));
}

#[test]
fn adding_to_a_request_restarts_the_wait() {
    let f = setup(0);
    f.g().request(&f.vault, &f.user, &100);
    f.at(DAY - 1);
    f.g().request(&f.vault, &f.user, &1);
    f.at(DAY);
    assert_eq!(f.g().try_claim(&f.vault, &f.user, &0), Err(Ok(ExitError::CooldownActive)));
    let r = f.g().get_request(&f.vault, &f.user).unwrap();
    assert_eq!((r.shares, r.unlock_at), (101, 1_000 + 2 * DAY - 1));
}

#[test]
fn a_request_expires_and_can_be_made_again_without_new_shares() {
    let f = setup(0);
    f.g().request(&f.vault, &f.user, &600);
    f.at(DAY + CLAIM_WINDOW + 1);
    assert_eq!(f.g().try_claim(&f.vault, &f.user, &0), Err(Ok(ExitError::Expired)));
    assert_eq!(f.g().request(&f.vault, &f.user, &0), 1_000 + 2 * DAY + CLAIM_WINDOW + 1);
    assert_eq!((f.shares(&f.user), f.shares(&f.gate)), (400, 600));
    assert_eq!(f.g().try_claim(&f.vault, &f.user, &0), Err(Ok(ExitError::CooldownActive)));
    // The last second of the window still works.
    f.at(2 * DAY + 2 * CLAIM_WINDOW + 1);
    assert_eq!(f.g().claim(&f.vault, &f.user, &600), 600);
}

#[test]
fn cancel_returns_the_shares_at_any_time() {
    let f = setup(0);
    f.g().request(&f.vault, &f.user, &1_000);
    assert_eq!(f.g().cancel(&f.vault, &f.user), 1_000);
    assert_eq!(f.shares(&f.user), 1_000);
    assert_eq!(f.g().try_cancel(&f.vault, &f.user), Err(Ok(ExitError::NoRequest)));
}

#[test]
fn the_minimum_is_checked_against_what_arrived_not_what_the_vault_says() {
    let f = setup(10);
    f.g().request(&f.vault, &f.user, &600);
    f.at(DAY);
    assert_eq!(f.g().try_claim(&f.vault, &f.user, &600), Err(Ok(ExitError::BelowMinimum)));
    assert_eq!(f.g().get_request(&f.vault, &f.user).unwrap().shares, 600, "a failed claim keeps the request");
    assert_eq!(f.g().claim(&f.vault, &f.user, &590), 590);
}

#[test]
fn a_hostile_vault_cannot_reach_other_peoples_shares() {
    let f = setup(0);
    f.g().request(&f.vault, &f.user, &600);
    // Its withdraw claims a payment that never happened.
    let hostile = f.e.register(MockVault, (&f.asset, 1i128));
    let thief = Address::generate(&f.e);
    MockVaultClient::new(&f.e, &hostile).mint(&thief, &1);
    f.g().request(&hostile, &thief, &1);
    f.at(DAY);
    assert_eq!(f.g().try_claim(&hostile, &thief, &0), Err(Ok(ExitError::BelowMinimum)));
    assert_eq!(f.g().try_claim(&f.vault, &thief, &0), Err(Ok(ExitError::NoRequest)));
    assert_eq!(f.g().claim(&f.vault, &f.user, &600), 600);
}

#[test]
fn only_the_user_can_act_on_their_request() {
    let f = setup(0);
    f.g().request(&f.vault, &f.user, &600);
    f.at(DAY);
    f.e.set_auths(&[]);
    assert!(f.g().try_request(&f.vault, &f.user, &1).is_err());
    assert!(f.g().try_cancel(&f.vault, &f.user).is_err());
    assert!(f.g().try_claim(&f.vault, &f.user, &0).is_err());
    assert_eq!(f.g().get_request(&f.vault, &f.user).unwrap().shares, 600);
}

#[test]
fn bad_input_is_refused() {
    let f = setup(0);
    for bad in [0, -1, i128::MIN] {
        assert_eq!(f.g().try_request(&f.vault, &f.user, &bad), Err(Ok(ExitError::InvalidAmount)));
    }
    assert!(f.g().try_request(&f.vault, &f.user, &1_001).is_err());
    assert!(f.g().try_request(&f.vault, &f.user, &i128::MAX).is_err());
    f.g().request(&f.vault, &f.user, &1);
    assert_eq!(f.g().try_request(&f.vault, &f.user, &i128::MAX), Err(Ok(ExitError::Overflow)));
    assert_eq!(f.g().try_claim(&f.vault, &f.user, &-1), Err(Ok(ExitError::InvalidAmount)));
    assert_eq!((f.g().cooldown(), f.g().asset()), (DAY, f.asset.clone()));
}

#[test]
fn the_cooldown_must_be_between_one_second_and_seven_days() {
    for bad in [0, MAX_COOLDOWN + 1] {
        let e = Env::new_with_config(EnvTestConfig { capture_snapshot_at_drop: false });
        let asset = Address::generate(&e);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| e.register(ExitCooldown, (&asset, bad))));
        assert!(r.is_err(), "{bad}");
    }
}
