#![no_std]
//! Exit cooldown for DeFindex vaults that hold a strategy with real entry and exit costs.
//!
//! A user hands vault shares to this contract (`request`), waits `cooldown` seconds, then
//! `claim`s: the contract redeems the shares in the vault and forwards the proceeds. The shares
//! keep earning, and keep bearing losses, until the claim. Because the shares themselves are
//! held here, moving them between accounts cannot shorten the wait.
//!
//! A matured request stays open for `CLAIM_WINDOW`; after that the user asks again. Otherwise a
//! request made once would be a standing right to leave instantly.
//!
//! What the cooldown covers: money that has to come out of the strategy, which pays user exits
//! only to this contract. Transfers back to the vault (rebalance, rescue, fee distribution) are
//! not user exits and never wait. Money a vault holds idle never entered the strategy, and the
//! vault pays it out directly.
//!
//! There is no admin, no fee and no upgrade. `cancel` returns the shares at any time.

use soroban_sdk::{
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype, panic_with_error,
    token::TokenClient, vec, Address, Env, Vec,
};

/// Longest cooldown a deployment may set: 7 days.
pub const MAX_COOLDOWN: u64 = 604_800;

/// How long a request can be claimed after it unlocks: 1 day.
pub const CLAIM_WINDOW: u64 = 86_400;

const DAY_LEDGERS: u32 = 17_280;
const TTL_BUMP: u32 = 60 * DAY_LEDGERS;
const TTL_THRESHOLD: u32 = 30 * DAY_LEDGERS;

/// The one vault function used here. Vault shares are the vault contract's own token.
#[allow(dead_code)]
#[contractclient(name = "VaultClient")]
pub trait Vault {
    fn withdraw(e: Env, withdraw_shares: i128, min_amounts_out: Vec<i128>, from: Address) -> Vec<i128>;
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ExitError {
    InvalidCooldown = 1,
    InvalidAmount = 2,
    NoRequest = 3,
    CooldownActive = 4,
    BelowMinimum = 5,
    Overflow = 6,
    Expired = 7,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExitRequest {
    /// Vault shares held here for the user.
    pub shares: i128,
    /// Ledger time from which `claim` works, for `CLAIM_WINDOW` seconds.
    pub unlock_at: u64,
}

#[contracttype]
enum DataKey {
    Asset,
    Cooldown,
    /// (vault, user)
    Exit(Address, Address),
}

#[contractevent]
pub struct ExitRequested {
    #[topic]
    pub vault: Address,
    #[topic]
    pub user: Address,
    pub shares: i128,
    pub unlock_at: u64,
}

#[contractevent]
pub struct ExitCancelled {
    #[topic]
    pub vault: Address,
    #[topic]
    pub user: Address,
    pub shares: i128,
}

#[contractevent]
pub struct ExitClaimed {
    #[topic]
    pub vault: Address,
    #[topic]
    pub user: Address,
    pub shares: i128,
    pub amount: i128,
}

#[contract]
pub struct ExitCooldown;

#[contractimpl]
impl ExitCooldown {
    /// `asset`: the single underlying asset of the vaults served. `cooldown`: seconds, 1..=7 days.
    pub fn __constructor(e: Env, asset: Address, cooldown: u64) {
        if cooldown == 0 || cooldown > MAX_COOLDOWN {
            panic_with_error!(&e, ExitError::InvalidCooldown);
        }
        e.storage().instance().set(&DataKey::Asset, &asset);
        e.storage().instance().set(&DataKey::Cooldown, &cooldown);
    }

    /// Takes `shares` of `vault` from `user` and starts the wait. Adding to an open request
    /// restarts the wait for all of it, and so does asking again with `shares` = 0.
    /// Returns the unlock time.
    pub fn request(e: Env, vault: Address, user: Address, shares: i128) -> Result<u64, ExitError> {
        user.require_auth();
        bump(&e);
        let key = DataKey::Exit(vault.clone(), user.clone());
        let held = e.storage().persistent().get::<_, ExitRequest>(&key).map_or(0, |r| r.shares);
        if shares < 0 || (shares == 0 && held == 0) {
            return Err(ExitError::InvalidAmount);
        }
        let total = held.checked_add(shares).ok_or(ExitError::Overflow)?;
        let unlock_at = e.ledger().timestamp().checked_add(cooldown(&e)).ok_or(ExitError::Overflow)?;
        e.storage().persistent().set(&key, &ExitRequest { shares: total, unlock_at });
        e.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_BUMP);
        if shares > 0 {
            TokenClient::new(&e, &vault).transfer(&user, e.current_contract_address(), &shares);
        }
        ExitRequested { vault, user, shares, unlock_at }.publish(&e);
        Ok(unlock_at)
    }

    /// Returns the user's shares without redeeming them. Works before and after the unlock.
    pub fn cancel(e: Env, vault: Address, user: Address) -> Result<i128, ExitError> {
        user.require_auth();
        bump(&e);
        let request = take(&e, &vault, &user)?;
        TokenClient::new(&e, &vault).transfer(&e.current_contract_address(), &user, &request.shares);
        ExitCancelled { vault, user, shares: request.shares }.publish(&e);
        Ok(request.shares)
    }

    /// Redeems the user's shares after the wait and sends them exactly what the vault paid.
    /// Fails, leaving the request open, when that is less than `min_amount`.
    pub fn claim(e: Env, vault: Address, user: Address, min_amount: i128) -> Result<i128, ExitError> {
        user.require_auth();
        bump(&e);
        if min_amount < 0 {
            return Err(ExitError::InvalidAmount);
        }
        let request = take(&e, &vault, &user)?;
        if e.ledger().timestamp() < request.unlock_at {
            return Err(ExitError::CooldownActive);
        }
        if e.ledger().timestamp() - request.unlock_at > CLAIM_WINDOW {
            return Err(ExitError::Expired);
        }
        let this = e.current_contract_address();
        let asset = TokenClient::new(&e, &e.storage().instance().get::<_, Address>(&DataKey::Asset).unwrap());
        // The amount paid out is measured, never taken from the vault's return value: a hostile
        // `vault` argument can then only affect its own caller.
        let before = asset.balance(&this);
        VaultClient::new(&e, &vault).withdraw(&request.shares, &vec![&e, min_amount], &this);
        let amount = asset.balance(&this).checked_sub(before).ok_or(ExitError::Overflow)?;
        if amount < min_amount || amount <= 0 {
            return Err(ExitError::BelowMinimum);
        }
        asset.transfer(&this, &user, &amount);
        ExitClaimed { vault, user, shares: request.shares, amount }.publish(&e);
        Ok(amount)
    }

    pub fn get_request(e: Env, vault: Address, user: Address) -> Option<ExitRequest> {
        e.storage().persistent().get(&DataKey::Exit(vault, user))
    }

    pub fn cooldown(e: Env) -> u64 {
        cooldown(&e)
    }

    pub fn asset(e: Env) -> Address {
        e.storage().instance().get(&DataKey::Asset).unwrap()
    }
}

fn cooldown(e: &Env) -> u64 {
    e.storage().instance().get(&DataKey::Cooldown).unwrap()
}

fn bump(e: &Env) {
    e.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_BUMP);
}

/// Reads and removes a request. An error later in the call reverts the removal.
fn take(e: &Env, vault: &Address, user: &Address) -> Result<ExitRequest, ExitError> {
    let key = DataKey::Exit(vault.clone(), user.clone());
    let request = e.storage().persistent().get(&key).ok_or(ExitError::NoRequest)?;
    e.storage().persistent().remove(&key);
    Ok(request)
}

#[cfg(test)]
mod test;
