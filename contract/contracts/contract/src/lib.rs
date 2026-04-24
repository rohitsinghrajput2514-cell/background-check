#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, Symbol, BytesN, Address
};

// ==========================
// Data Structures
// ==========================

#[contracttype]
#[derive(Clone)]
pub struct Record {
    pub status: u32,          // 0 = fail, 1 = pass
    pub result_hash: BytesN<32>,
    pub timestamp: u64,
}

// ==========================
// Storage Keys
// ==========================

#[contracttype]
pub enum DataKey {
    Admin,
    Result(BytesN<32>),
}

// ==========================
// Contract Definition
// ==========================

#[contract]
pub struct BackgroundCheckContract;

// ==========================
// Contract Implementation
// ==========================

#[contractimpl]
impl BackgroundCheckContract {

    // --------------------------
    // Initialize contract admin
    // --------------------------
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    // --------------------------
    // Set background check result
    // Only admin can call
    // --------------------------
    pub fn set_result(
        env: Env,
        user: BytesN<32>,
        status: u32,
        result_hash: BytesN<32>,
    ) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Admin not set");

        admin.require_auth();

        let record = Record {
            status,
            result_hash,
            timestamp: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&DataKey::Result(user), &record);
    }

    // --------------------------
    // Get background check result
    // --------------------------
    pub fn get_result(env: Env, user: BytesN<32>) -> Option<Record> {
        env.storage().persistent().get(&DataKey::Result(user))
    }

    // --------------------------
    // Check if result exists
    // --------------------------
    pub fn has_result(env: Env, user: BytesN<32>) -> bool {
        env.storage().persistent().has(&DataKey::Result(user))
    }

    // --------------------------
    // Get admin address
    // --------------------------
    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Admin not set")
    }
}