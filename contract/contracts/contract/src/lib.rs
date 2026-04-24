#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, Map, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Member {
    pub contributed: i128,
    pub has_active_claim: bool,
}

#[contracttype]
pub enum DataKey {
    Members,
    PoolBalance,
}

#[contract]
pub struct MutualAidContract;

#[contractimpl]
impl MutualAidContract {

    // Initialize storage
    pub fn init(env: Env) {
        let members: Map<Address, Member> = Map::new(&env);
        env.storage().instance().set(&DataKey::Members, &members);
        env.storage().instance().set(&DataKey::PoolBalance, &0i128);
    }

    // Contribute to the pool
    pub fn contribute(env: Env, from: Address, amount: i128) {
        from.require_auth();

        let mut members: Map<Address, Member> =
            env.storage().instance().get(&DataKey::Members).unwrap();

        let mut member = members.get(from.clone()).unwrap_or(Member {
            contributed: 0,
            has_active_claim: false,
        });

        member.contributed += amount;
        members.set(from.clone(), member);

        let mut pool: i128 = env.storage().instance().get(&DataKey::PoolBalance).unwrap();
        pool += amount;

        env.storage().instance().set(&DataKey::Members, &members);
        env.storage().instance().set(&DataKey::PoolBalance, &pool);
    }

    // Request payout (simple version)
    pub fn request_payout(env: Env, to: Address, amount: i128) {
        to.require_auth();

        let mut members: Map<Address, Member> =
            env.storage().instance().get(&DataKey::Members).unwrap();

        let mut member = members.get(to.clone()).unwrap();

        if member.has_active_claim {
            panic!("Already has active claim");
        }

        let mut pool: i128 = env.storage().instance().get(&DataKey::PoolBalance).unwrap();

        if pool < amount {
            panic!("Not enough funds");
        }

        member.has_active_claim = true;
        pool -= amount;

        members.set(to.clone(), member);

        env.storage().instance().set(&DataKey::Members, &members);
        env.storage().instance().set(&DataKey::PoolBalance, &pool);

        // NOTE: In real contracts, you'd integrate token transfer here
    }

    // Resolve claim (admin-like action)
    pub fn resolve_claim(env: Env, member_addr: Address) {
        let mut members: Map<Address, Member> =
            env.storage().instance().get(&DataKey::Members).unwrap();

        let mut member = members.get(member_addr.clone()).unwrap();

        member.has_active_claim = false;
        members.set(member_addr, member);

        env.storage().instance().set(&DataKey::Members, &members);
    }

    // View pool balance
    pub fn get_pool_balance(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::PoolBalance).unwrap()
    }
}