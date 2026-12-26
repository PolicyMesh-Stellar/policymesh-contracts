#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, symbol_short, Address, BytesN, Env, Symbol};

const TTL_THRESHOLD: u32 = 17_280; // ~1 day at 5s/ledger
const TTL_EXTEND_TO: u32 = 518_400; // ~30 days at 5s/ledger

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    PolicyNotFound = 3,
    InvalidVersion = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Policy(Symbol),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyRecord {
    pub name: Symbol,
    pub wasm_hash: BytesN<32>,
    pub version: u32,
    pub active: bool,
}

#[contract]
pub struct PolicyRegistry;

#[contractimpl]
impl PolicyRegistry {
    /// Initializes the registry with an admin address. Can only be called once.
    #[allow(deprecated)]
    pub fn initialize(env: Env, admin: Address) -> Result<(), RegistryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(RegistryError::AlreadyInitialized);
        }
        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events()
            .publish((symbol_short!("policy"), symbol_short!("init")), admin);
        Ok(())
    }

    /// Registers or upgrades a policy WASM hash under a canonical symbol name.
    #[allow(deprecated)]
    pub fn register_policy(
        env: Env,
        name: Symbol,
        wasm_hash: BytesN<32>,
        version: u32,
    ) -> Result<(), RegistryError> {
        let admin = Self::require_admin(&env)?;
        admin.require_auth();

        if version == 0 {
            return Err(RegistryError::InvalidVersion);
        }

        let record = PolicyRecord {
            name: name.clone(),
            wasm_hash: wasm_hash.clone(),
            version,
            active: true,
        };

        let key = DataKey::Policy(name.clone());
        env.storage().persistent().set(&key, &record);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("policy"), Symbol::new(&env, "registered")),
            (name, wasm_hash, version),
        );
        Ok(())
    }

    /// Activates or deactivates a registered policy.
    #[allow(deprecated)]
    pub fn set_active(env: Env, name: Symbol, active: bool) -> Result<(), RegistryError> {
        let admin = Self::require_admin(&env)?;
        admin.require_auth();

        let key = DataKey::Policy(name.clone());
        let mut record: PolicyRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(RegistryError::PolicyNotFound)?;

        record.active = active;
        env.storage().persistent().set(&key, &record);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("policy"), symbol_short!("status")),
            (name, active),
        );
        Ok(())
    }

    /// Fetches a registered policy record by its symbol name.
    pub fn get_policy(env: Env, name: Symbol) -> Result<PolicyRecord, RegistryError> {
        let key = DataKey::Policy(name);
        let record: PolicyRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(RegistryError::PolicyNotFound)?;

        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        Ok(record)
    }

    fn require_admin(env: &Env) -> Result<Address, RegistryError> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(RegistryError::NotInitialized)
    }
}
