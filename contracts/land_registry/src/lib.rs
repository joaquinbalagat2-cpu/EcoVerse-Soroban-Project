#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, contracterror, symbol_short,
    Address, Env, String, Symbol, Vec, panic_with_error,
};

// ─── Error enum ────────────────────────────────────────────────────────────
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyClaimed   = 1, // Zone already has an owner
    NotOwner         = 2, // Caller does not own this zone
    InvalidZone      = 3, // Zone ID out of range (0-255)
    ZoneNotFound     = 4, // Zone has never been claimed
    PriceTooLow      = 5, // Offered price below current market price
}

// ─── Storage key types ──────────────────────────────────────────────────────
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Zone(u32),        // zone_id → ZoneInfo
    ZoneCount,        // total claimed zones
    ResourcePrice,    // AI-updated price (credits per unit, u32)
}

// ─── Zone data stored on-chain ──────────────────────────────────────────────
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ZoneInfo {
    pub owner:         Address, // citizen who owns this zone
    pub biome:         String,  // e.g. "Forest", "Desert", "Wetland"
    pub resource_type: String,  // e.g. "Timber", "Minerals", "Water"
    pub staked_amount: u32,     // credits staked to claim (u32 for demo; wire USDC in prod)
    pub yield_rate:    u32,     // resource units produced per epoch (AI-influenced)
    pub claimed_at:    u64,     // ledger timestamp of claim
}

// ─── Contract ───────────────────────────────────────────────────────────────
#[contract]
pub struct LandRegistry;

#[contractimpl]
impl LandRegistry {

    /// Initialize the contract: set the base resource price (in credits).
    /// Called once by the deployer.
    pub fn initialize(env: Env, base_price: u32) {
        env.storage().instance().set(&DataKey::ResourcePrice, &base_price);
        env.storage().instance().set(&DataKey::ZoneCount, &0u32);
        env.storage().instance().extend_ttl(50, 100);
    }

    /// Claim an unclaimed zone on Nova Terra.
    /// owner must auth; staked_amount must meet the current AI-set market price.
    pub fn claim_zone(
        env:           Env,
        owner:         Address,
        zone_id:       u32,
        biome:         String,
        resource_type: String,
        staked_amount: u32,
    ) {
        // Validate zone ID range (Nova Terra supports 256 zones in MVP)
        if zone_id > 255 {
            panic_with_error!(&env, Error::InvalidZone);
        }

        // Zone must not already be claimed
        if env.storage().persistent().has(&DataKey::Zone(zone_id)) {
            panic_with_error!(&env, Error::AlreadyClaimed);
        }

        // Staked amount must meet or exceed AI-set market price
        let price: u32 = env.storage().instance()
            .get(&DataKey::ResourcePrice)
            .unwrap_or(100);
        if staked_amount < price {
            panic_with_error!(&env, Error::PriceTooLow);
        }

        // Require owner's signature — they authorise the stake
        owner.require_auth();

        // Derive yield_rate from biome diversity heuristic (AI would update this)
        let yield_rate: u32 = match biome.len() % 3 {
            0 => 10,
            1 => 15,
            _ => 8,
        };

        let info = ZoneInfo {
            owner: owner.clone(),
            biome,
            resource_type,
            staked_amount,
            yield_rate,
            claimed_at: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&DataKey::Zone(zone_id), &info);
        env.storage().persistent().extend_ttl(&DataKey::Zone(zone_id), 50, 100);

        // Increment total claimed zones
        let count: u32 = env.storage().instance()
            .get(&DataKey::ZoneCount)
            .unwrap_or(0);
        env.storage().instance().set(&DataKey::ZoneCount, &(count + 1));
        env.storage().instance().extend_ttl(50, 100);
    }

    /// Transfer ownership of a zone to a new citizen.
    /// Only the current owner may call this.
    pub fn transfer_zone(
        env:      Env,
        from:     Address,
        to:       Address,
        zone_id:  u32,
    ) {
        from.require_auth();

        let key = DataKey::Zone(zone_id);
        if !env.storage().persistent().has(&key) {
            panic_with_error!(&env, Error::ZoneNotFound);
        }

        let mut info: ZoneInfo = env.storage().persistent().get(&key).unwrap();
        if info.owner != from {
            panic_with_error!(&env, Error::NotOwner);
        }

        info.owner = to;
        env.storage().persistent().set(&key, &info);
        env.storage().persistent().extend_ttl(&key, 50, 100);
    }

    /// AI oracle calls this to update the global resource market price.
    /// In production, restrict to a trusted oracle address.
    pub fn update_price(env: Env, new_price: u32) {
        env.storage().instance().set(&DataKey::ResourcePrice, &new_price);
        env.storage().instance().extend_ttl(50, 100);
    }

    /// Read a zone's current state (free simulation call — no auth needed).
    pub fn get_zone(env: Env, zone_id: u32) -> Option<ZoneInfo> {
        env.storage().persistent().get(&DataKey::Zone(zone_id))
    }

    /// Read current AI-set market price.
    pub fn get_price(env: Env) -> u32 {
        env.storage().instance()
            .get(&DataKey::ResourcePrice)
            .unwrap_or(100)
    }

    /// Total number of zones claimed so far.
    pub fn zone_count(env: Env) -> u32 {
        env.storage().instance()
            .get(&DataKey::ZoneCount)
            .unwrap_or(0)
    }
}
