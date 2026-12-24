/// 1 with 12 decimals. Scales prices, square roots of prices and the price per share.
pub const SCALAR_12: i128 = 1_000_000_000_000;

/// Scale of the stable pool's `get_virtual_price`.
pub const VIRTUAL_PRICE_ONE: i128 = 10_000_000;

/// ERC-4626 style virtual offset: makes a first-depositor inflation attack uneconomical.
pub const VIRTUAL_SHARES: i128 = 1_000_000;

pub const BPS: i128 = 10_000;

/// Hard caps on the risk parameters. No role can go past them.
pub const MAX_SLIPPAGE_BPS: u32 = 500;
/// The slippage limit must leave at least this much room above the pool fee: a tighter one would
/// refuse every exit, and it can never be raised again.
pub const MIN_SLIPPAGE_ROOM_BPS: u32 = 30;
pub const MAX_DEVIATION_BPS: u32 = 500;
pub const MAX_EXIT_COST_BPS: u32 = 500;
pub const MAX_POOL_SHARE_BPS: u32 = 5_000;

/// Longest price age a deployment may accept.
pub const MAX_PRICE_AGE: u64 = 3_600;

/// Fewest raw units of the pair token worth selling: below this, rounding dominates the price.
pub const MIN_PAIR_UNITS: i128 = 1_000;

/// Token and oracle decimals accepted by the constructor.
pub const MAX_TOKEN_DECIMALS: u32 = 9;
pub const MAX_ORACLE_DECIMALS: u32 = 18;

/// Largest pair price accepted, in asset per pair token (1e12 scale): one million to one.
pub const MAX_PRICE: i128 = 1_000_000 * SCALAR_12;

pub const STRATEGY_NAME: &str = "AquariusLpStrategy";

const DAY_LEDGERS: u32 = 17_280;
pub const TTL_BUMP: u32 = 60 * DAY_LEDGERS;
pub const TTL_THRESHOLD: u32 = 30 * DAY_LEDGERS;
