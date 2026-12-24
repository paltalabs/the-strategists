//! Shared fixture: the compiled Aquarius stack (router, constant-product and stable pools), the
//! DeFindex vault wasm deployed on testnet, the exit cooldown contract and a price feed the tests control.
extern crate std;

use crate::storage::{Oracle, RewardRoute, Risk};
use crate::{AquariusLpStrategy, AquariusLpStrategyClient};
use exit_cooldown::{ExitCooldown, ExitCooldownClient};
use sep_40_oracle::{Asset, PriceData};
use soroban_sdk::{
    contract, contractimpl, contracttype, map,
    testutils::{Address as _, EnvTestConfig, Ledger as _},
    token::{StellarAssetClient, TokenClient},
    vec, Address, BytesN, Env, IntoVal, String, Symbol, Val, Vec,
};

pub mod router {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_liquidity_pool_router_contract.wasm");
}
pub mod cp_pool {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_liquidity_pool_contract.wasm");
}
pub mod stable_pool {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_liquidity_pool_stableswap_contract.wasm");
}
mod token_share {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_token_contract.wasm");
}
mod plane {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_liquidity_pool_plane_contract.wasm");
}
mod calculator {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_liquidity_pool_liquidity_calculator_contract.wasm");
}
mod config_storage {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_config_storage_contract.wasm");
}
mod locker_feed {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_locker_feed_contract.wasm");
}
mod gauge {
    soroban_sdk::contractimport!(file = "../../external-contracts/soroban_rewards_gauge_contract.wasm");
}
pub mod vault {
    soroban_sdk::contractimport!(file = "../../external-contracts/defindex_vault.wasm");
}

pub const ONE: i128 = 10_000_000;
pub const E14: i128 = 100_000_000_000_000;
pub const START: u64 = 1_000_000;
pub const DAY: u64 = 86_400;
pub const POOL_DEPTH: i128 = 1_000_000 * ONE;

#[contracttype]
enum FeedKey {
    Price(Address),
    Down,
}

/// SEP-40 feed: 14 decimals like Reflector, prices set by the test. `Down` makes it trap.
#[contract]
pub struct Feed;

#[contractimpl]
impl Feed {
    pub fn decimals(_e: Env) -> u32 {
        14
    }
    pub fn lastprice(e: Env, asset: Asset) -> Option<PriceData> {
        if e.storage().instance().has(&FeedKey::Down) {
            panic!("feed down");
        }
        match asset {
            Asset::Stellar(a) => e.storage().instance().get(&FeedKey::Price(a)),
            Asset::Other(_) => None,
        }
    }
    pub fn set(e: Env, token: Address, price: i128, timestamp: u64) {
        e.storage().instance().set(&FeedKey::Price(token), &PriceData { price, timestamp });
    }
    pub fn set_down(e: Env, down: bool) {
        if down {
            e.storage().instance().set(&FeedKey::Down, &());
        } else {
            e.storage().instance().remove(&FeedKey::Down);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// XLM deposits into an XLM/USDC pool: volatile pair, 0.1% fee.
    Volatile,
    /// USDC deposits into a USDC/USDT pool: stable pair, 0.1% fee.
    Stable,
}

pub struct Fx {
    pub e: Env,
    pub kind: Kind,
    pub admin: Address,
    pub keeper: Address,
    pub asset: Address,
    pub pair: Address,
    pub reward: Address,
    pub reward_pool: Address,
    pub aqua_admin: Address,
    pub pool: Address,
    pub feed: Address,
    pub gate: Address,
    pub strategy: Address,
    pub vault: Address,
    pub manager: Address,
    pub partner: Address,
    pub protocol: Address,
    /// Holds the pool's seed liquidity.
    pub seeder: Address,
}

fn sac(e: &Env) -> Address {
    e.register_stellar_asset_contract_v2(Address::generate(e)).address()
}

pub fn mint(e: &Env, token: &Address, to: &Address, amount: i128) {
    StellarAssetClient::new(e, token).mint(to, &amount);
}

pub fn sorted(e: &Env, a: &Address, b: &Address) -> Vec<Address> {
    if a < b { vec![e, a.clone(), b.clone()] } else { vec![e, b.clone(), a.clone()] }
}

pub fn default_risk() -> Risk {
    Risk {
        max_invested: 10_000_000 * ONE,
        max_pool_share_bps: 3_000,
        max_slippage_bps: 100,
        max_deviation_bps: 100,
        exit_cost_bps: 50,
    }
}

/// Limits wide enough for a position of a few percent of the pool to move in one step.
pub fn wide_risk() -> Risk {
    Risk { max_slippage_bps: 500, max_deviation_bps: 500, exit_cost_bps: 300, ..default_risk() }
}

/// The Aquarius stack, wired the way its own deployment does it. Returns (router, admin).
fn deploy_aquarius(e: &Env, reward: &Address) -> (Address, Address) {
    let admin = Address::generate(e);
    let other = Address::generate(e);
    let id = e.register(router::WASM, ());
    let r = router::Client::new(e, &id);
    let storage = e.register(config_storage::WASM, (admin.clone(), other.clone()));
    let boost = e.register(locker_feed::WASM, (admin.clone(), other.clone(), other.clone()));
    r.init_admin(&admin);
    r.init_config_storage(&admin, &storage);
    r.set_privileged_addrs(&admin, &admin, &other, &other, &vec![e, other.clone()], &other);
    let up = e.deployer();
    r.set_pool_hash(&admin, &up.upload_contract_wasm(cp_pool::WASM));
    r.set_stableswap_pool_hash(&admin, &up.upload_contract_wasm(stable_pool::WASM));
    r.set_token_hash(&admin, &up.upload_contract_wasm(token_share::WASM));
    r.set_rewards_gauge_hash(&admin, &up.upload_contract_wasm(gauge::WASM));
    r.set_reward_token(&admin, reward);
    r.configure_init_pool_payment(&admin, reward, &1, &1, &1, &admin);
    r.set_reward_boost_config(&admin, &sac(e), &boost);
    r.set_protocol_fee_fraction(&admin, &5_000);
    let plane_id = e.register(plane::WASM, ());
    r.set_pools_plane(&admin, &plane_id);
    let calc = e.register(calculator::WASM, ());
    let c = calculator::Client::new(e, &calc);
    c.init_admin(&admin);
    c.set_pools_plane(&admin, &plane_id);
    r.set_liquidity_calculator(&admin, &calc);
    (id, admin)
}

/// Creates a pool and seeds it with `a` and `b` whole amounts of the two tokens.
#[allow(clippy::too_many_arguments)]
pub fn make_pool(e: &Env, router_id: &Address, reward: &Address, stable: bool, fee: u32, a: (&Address, i128), b: (&Address, i128)) -> (Address, Address) {
    let r = router::Client::new(e, router_id);
    let lp = Address::generate(e);
    mint(e, reward, &lp, 10);
    let tokens = sorted(e, a.0, b.0);
    let (_, pool): (BytesN<32>, Address) =
        if stable { r.init_stableswap_pool(&lp, &tokens, &fee) } else { r.init_standard_pool(&lp, &tokens, &fee) };
    mint(e, a.0, &lp, a.1);
    mint(e, b.0, &lp, b.1);
    let amounts = if tokens.get_unchecked(0) == *a.0 { vec![e, a.1 as u128, b.1 as u128] } else { vec![e, b.1 as u128, a.1 as u128] };
    cp_pool::Client::new(e, &pool).deposit(&lp, &amounts, &0);
    (pool, lp)
}

pub fn setup(kind: Kind) -> Fx {
    setup_with(kind, default_risk())
}

pub fn setup_with(kind: Kind, risk: Risk) -> Fx {
    // No ledger snapshots: with this many contracts they are megabytes per test.
    let e = Env::new_with_config(EnvTestConfig { capture_snapshot_at_drop: false });
    e.mock_all_auths();
    e.cost_estimate().budget().reset_unlimited();
    e.ledger().set_timestamp(START);
    let (admin, keeper) = (Address::generate(&e), Address::generate(&e));
    let (asset, pair, reward) = (sac(&e), sac(&e), sac(&e));
    let (router_id, aqua_admin) = deploy_aquarius(&e, &reward);

    // Volatile: 1 pair token (USDC) is worth 8 of the asset (XLM). Stable: one to one.
    let feed = e.register(Feed, ());
    let prices = if kind == Kind::Volatile { (E14 / 8, E14) } else { (E14, E14) };
    let f = FeedClient::new(&e, &feed);
    f.set(&asset, &prices.0, &START);
    f.set(&pair, &prices.1, &START);

    let (pool, seeder) = match kind {
        Kind::Volatile => make_pool(&e, &router_id, &reward, false, 10, (&asset, POOL_DEPTH), (&pair, POOL_DEPTH / 8)),
        Kind::Stable => make_pool(&e, &router_id, &reward, true, 10, (&asset, POOL_DEPTH), (&pair, POOL_DEPTH)),
    };
    // The reward token is worth 0.001 of the asset.
    let (reward_pool, _) = make_pool(&e, &router_id, &reward, false, 30, (&reward, 100_000_000 * ONE), (&asset, 100_000 * ONE));

    let gate = e.register(ExitCooldown, (asset.clone(), DAY));
    let oracle = Oracle { feed: feed.clone(), asset: Asset::Stellar(asset.clone()), pair: Asset::Stellar(pair.clone()), max_age: 900 };
    let route = Some(RewardRoute { token: reward.clone(), pool: reward_pool.clone() });
    let strategy = e.register(
        AquariusLpStrategy,
        (asset.clone(), init_args(&e, &admin, &keeper, &gate, &pool, oracle, route, risk)),
    );

    let (manager, partner, protocol) = (Address::generate(&e), Address::generate(&e), Address::generate(&e));
    let vault = e.register(
        vault::WASM,
        (
            vec![&e, vault::AssetStrategySet {
                address: asset.clone(),
                strategies: vec![&e, vault::Strategy { address: strategy.clone(), name: String::from_str(&e, "aqua"), paused: false }],
            }],
            map![&e, (0u32, manager.clone()), (1u32, partner.clone()), (2u32, manager.clone()), (3u32, manager.clone())],
            2_000u32,
            protocol.clone(),
            2_000u32,
            Address::generate(&e),
            map![&e, (String::from_str(&e, "name"), String::from_str(&e, "LP")), (String::from_str(&e, "symbol"), String::from_str(&e, "LP"))],
            false,
        ),
    );
    AquariusLpStrategyClient::new(&e, &strategy).set_vault(&vault, &true);
    Fx { e, kind, admin, keeper, asset, pair, reward, reward_pool, aqua_admin, pool, feed, gate, strategy, vault, manager, partner, protocol, seeder }
}

#[allow(clippy::too_many_arguments)]
pub fn init_args(e: &Env, admin: &Address, keeper: &Address, gate: &Address, pool: &Address, oracle: Oracle, route: Option<RewardRoute>, risk: Risk) -> Vec<Val> {
    (admin.clone(), keeper.clone(), gate.clone(), pool.clone(), oracle, route, risk).into_val(e)
}

impl Fx {
    pub fn s(&self) -> AquariusLpStrategyClient<'_> {
        AquariusLpStrategyClient::new(&self.e, &self.strategy)
    }
    pub fn v(&self) -> vault::Client<'_> {
        vault::Client::new(&self.e, &self.vault)
    }
    pub fn g(&self) -> ExitCooldownClient<'_> {
        ExitCooldownClient::new(&self.e, &self.gate)
    }
    pub fn f(&self) -> FeedClient<'_> {
        FeedClient::new(&self.e, &self.feed)
    }
    pub fn p(&self) -> cp_pool::Client<'_> {
        cp_pool::Client::new(&self.e, &self.pool)
    }
    pub fn bal(&self, token: &Address, who: &Address) -> i128 {
        TokenClient::new(&self.e, token).balance(who)
    }
    /// A user holding `amount` of the asset.
    pub fn user(&self, amount: i128) -> Address {
        let u = Address::generate(&self.e);
        mint(&self.e, &self.asset, &u, amount);
        u
    }
    /// An allowlisted plain address standing in for a vault, for tests of the strategy alone.
    pub fn direct(&self, amount: i128) -> Address {
        let u = self.user(amount);
        self.s().set_vault(&u, &true);
        u
    }
    /// Moves time forward and republishes both prices at the new time.
    pub fn pass(&self, seconds: u64) {
        let now = self.e.ledger().timestamp() + seconds;
        self.e.ledger().set_timestamp(now);
        for token in [&self.asset, &self.pair] {
            let price = self.f().lastprice(&Asset::Stellar(token.clone())).unwrap().price;
            self.f().set(token, &price, &now);
        }
    }
    pub fn set_pair_price(&self, price: i128) {
        self.f().set(&self.pair, &price, &self.e.ledger().timestamp());
    }
    pub fn idx(&self, token: &Address) -> u32 {
        self.p().get_tokens().first_index_of(token).unwrap()
    }
    /// A stranger swaps `amount` of `token` into the pool. Returns what came out.
    pub fn trade(&self, token: &Address, amount: i128) -> i128 {
        let t = Address::generate(&self.e);
        mint(&self.e, token, &t, amount);
        let i = self.idx(token);
        self.p().swap(&t, &i, &(1 - i), &(amount as u128), &0) as i128
    }
    /// `rounds` round trips of `amount`: volume that leaves the price about where it was.
    pub fn volume(&self, amount: i128, rounds: u32) {
        for _ in 0..rounds {
            let out = self.trade(&self.asset, amount);
            self.trade(&self.pair, out);
        }
    }
    pub fn user_deposit(&self, user: &Address, amount: i128) -> i128 {
        self.v().deposit(&vec![&self.e, amount], &vec![&self.e, amount], user, &false).1
    }
    /// The manager moves `amount` of idle vault funds into the strategy; the keeper invests it.
    pub fn allocate(&self, amount: i128) {
        self.v().rebalance(&self.manager, &vec![&self.e, vault::Instruction::Invest(self.strategy.clone(), amount)]);
        self.s().invest(&amount);
        self.arbitrage();
    }
    /// An arbitrageur brings the pool price back to the feed's, as happens within seconds live.
    pub fn arbitrage(&self) {
        let price = |t: &Address| self.f().lastprice(&Asset::Stellar(t.clone())).unwrap().price;
        let r = self.p().get_reserves();
        let at = |t: &Address| r.get_unchecked(self.idx(t));
        let (ra, rb) = (at(&self.asset), at(&self.pair));
        let (ta, tb) = match self.kind {
            Kind::Volatile => {
                let k = ra * rb;
                let ta = crate::math::isqrt(k / price(&self.asset) as u128 * price(&self.pair) as u128);
                (ta, k / ta)
            }
            Kind::Stable => ((ra + rb) / 2, (ra + rb) / 2),
        };
        if ta > ra {
            self.trade(&self.asset, (ta - ra) as i128);
        } else if tb > rb {
            self.trade(&self.pair, (tb - rb) as i128);
        }
    }
    /// The seed liquidity leaves, except for one part in ten thousand.
    pub fn drain_other_liquidity(&self) {
        let lp = self.bal(&self.p().share_id(), &self.seeder);
        self.p().withdraw(&self.seeder, &((lp - lp / 10_000) as u128), &vec![&self.e, 0, 0]);
    }
    /// The seeder puts back everything it took out.
    pub fn refill(&self) {
        let amounts = [0, 1].map(|i| self.bal(&self.p().get_tokens().get_unchecked(i), &self.seeder) as u128);
        self.p().deposit(&self.seeder, &vec![&self.e, amounts[0], amounts[1]], &0);
    }
    pub fn reward_rate(&self, per_second: u128) {
        // Rewards are configured per pool by the Aquarius admin.
        self.e.invoke_contract::<()>(
            &self.pool,
            &Symbol::new(&self.e, "set_rewards_config"),
            vec![&self.e, self.aqua_admin.to_val(), (self.e.ledger().timestamp() + 30 * DAY).into_val(&self.e), per_second.into_val(&self.e)],
        );
    }
}

pub fn close(a: i128, b: i128, tolerance: i128) -> bool {
    (a - b).abs() <= tolerance
}
