//! The Aquarius pool functions used here. Both supported pool types share them;
//! `get_virtual_price` exists on stable pools only. Signatures checked with
//! `stellar contract info interface` against mainnet pools
//! CA6PUJLBYKZKUEKLZJMKBZLEKP2OTHANDEOWSFF44FTSYLKQPIICCJBE (constant product) and
//! CCFGZJTHQZGDZP5PK6WMLKHKJ72ACSVMJGCI2NFR7Q6EAVSKWLJB3ZH3 (stable).
use soroban_sdk::{contractclient, Address, Env, Symbol, Vec};

#[allow(dead_code)]
#[contractclient(name = "PoolClient")]
pub trait Pool {
    fn pool_type(e: Env) -> Symbol;
    fn get_tokens(e: Env) -> Vec<Address>;
    fn share_id(e: Env) -> Address;
    fn get_fee_fraction(e: Env) -> u32;
    fn get_reserves(e: Env) -> Vec<u128>;
    fn get_total_shares(e: Env) -> u128;
    fn get_virtual_price(e: Env) -> u128;
    fn estimate_swap(e: Env, in_idx: u32, out_idx: u32, in_amount: u128) -> u128;
    fn swap(e: Env, user: Address, in_idx: u32, out_idx: u32, in_amount: u128, out_min: u128) -> u128;
    fn deposit(e: Env, user: Address, desired_amounts: Vec<u128>, min_shares: u128) -> (Vec<u128>, u128);
    fn withdraw(e: Env, user: Address, share_amount: u128, min_amounts: Vec<u128>) -> Vec<u128>;
    fn claim(e: Env, user: Address) -> u128;
}
