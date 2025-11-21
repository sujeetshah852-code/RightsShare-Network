#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Asset {
    pub id: u64,
    pub creator: Address,
    pub metadata: String,
}

#[contracttype]
#[derive(Clone)]
pub struct ShareRecord {
    pub asset_id: u64,
    pub owner: Address,
    pub share_bps: u32,   // basis points out of 10000
}

#[contracttype]
pub enum AssetKey {
    Count,
    Asset(u64),
}

#[contracttype]
pub enum ShareKey {
    Shares(u64),         // points to a vector of ShareRecord for asset
}

#[contracttype]
pub enum BalanceKey {
    Bal(Address),
}

#[contract]
pub struct RightsShareNetwork;

#[contractimpl]
impl RightsShareNetwork {
    pub fn create_asset(env: Env, creator: Address, metadata: String) -> u64 {
        let mut count: u64 = env.storage().instance().get(&AssetKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&AssetKey::Count, &count);

        let asset = Asset {
            id: count,
            creator,
            metadata,
        };
        env.storage().instance().set(&AssetKey::Asset(count), &asset);

        env.storage().instance().set(&ShareKey::Shares(count), &Vec::<ShareRecord>::new(&env));

        count
    }

    pub fn assign_shares(env: Env, asset_id: u64, owner: Address, share_bps: u32) {
        assert!(share_bps > 0, "invalid share value");
        assert!(share_bps <= 10000, "share exceeds total");

        let mut shares: Vec<ShareRecord> =
            env.storage().instance().get(&ShareKey::Shares(asset_id)).unwrap_or(Vec::new(&env));

        let rec = ShareRecord {
            asset_id,
            owner: owner.clone(),
            share_bps,
        };

        shares.push_back(rec);
        env.storage().instance().set(&ShareKey::Shares(asset_id), &shares);
    }

    pub fn record_revenue(env: Env, asset_id: u64, amount: u128) {
        let shares: Vec<ShareRecord> =
            env.storage().instance().get(&ShareKey::Shares(asset_id)).expect("asset has no shares");
        assert!(amount > 0, "amount must be positive");

        for rec in shares.iter() {
            let alloc = amount * rec.share_bps as u128 / 10000u128;

            let bal_key = BalanceKey::Bal(rec.owner.clone());
            let cur: u128 = env.storage().instance().get(&bal_key).unwrap_or(0u128);
            env.storage().instance().set(&bal_key, &(cur.saturating_add(alloc)));
        }
    }

    pub fn withdraw(env: Env, who: Address) -> u128 {
        let key = BalanceKey::Bal(who);
        let amt: u128 = env.storage().instance().get(&key).unwrap_or(0u128);
        env.storage().instance().set(&key, &0u128);
        amt
    }

    pub fn view_asset(env: Env, id: u64) -> Asset {
        env.storage().instance().get(&AssetKey::Asset(id)).expect("asset not found")
    }

    pub fn view_shares(env: Env, asset_id: u64) -> Vec<ShareRecord> {
        env.storage().instance().get(&ShareKey::Shares(asset_id)).unwrap_or(Vec::new(&env))
    }
}
