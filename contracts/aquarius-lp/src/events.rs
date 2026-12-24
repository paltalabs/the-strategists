use soroban_sdk::{contractevent, Address};

#[contractevent]
pub struct Invested {
    pub amount: i128,
    pub lp: i128,
    pub value: i128,
}

#[contractevent]
pub struct Divested {
    pub lp: i128,
    pub amount: i128,
}

#[contractevent]
pub struct EmergencyUnwound {
    pub lp: i128,
    pub amount: i128,
}

/// Trading fees credited since the last operation, in underlying units.
#[contractevent]
pub struct FeesAccrued {
    pub amount: i128,
    pub total: i128,
}

/// Pool rewards sold for the underlying asset. Reported apart from trading fees.
#[contractevent]
pub struct RewardsSold {
    pub claimed: i128,
    pub amount: i128,
    pub total: i128,
}

#[contractevent]
pub struct PausedSet {
    pub by: Address,
    pub paused: bool,
}

#[contractevent]
pub struct VaultAllowed {
    #[topic]
    pub vault: Address,
    pub allowed: bool,
}

#[contractevent]
pub struct KeeperSet {
    pub keeper: Address,
}

#[contractevent]
pub struct AdminProposed {
    pub admin: Address,
}

#[contractevent]
pub struct AdminSet {
    pub admin: Address,
}

#[contractevent]
pub struct RiskSet {
    pub max_invested: i128,
    pub max_pool_share_bps: u32,
    pub max_slippage_bps: u32,
    pub max_deviation_bps: u32,
}
