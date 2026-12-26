#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env};

const TTL_THRESHOLD: u32 = 17_280; // ~1 day at 5s/ledger
const TTL_EXTEND_TO: u32 = 518_400; // ~30 days at 5s/ledger

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CapError {
    NotInstalled = 1,
    InvalidConfig = 2,
    InvalidAmount = 3,
    SpendLimitExceeded = 4,
    Overflow = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    CapConfig(Address),
    WindowUsage(Address),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapConfig {
    pub max_per_window: i128,
    pub window_ledgers: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Usage {
    pub window_start: u32,
    pub spent: i128,
}

#[contract]
pub struct AgentSpendCap;

#[contractimpl]
impl AgentSpendCap {
    /// Installs a rolling-window stroop spend cap for a smart account.
    #[allow(deprecated)]
    pub fn install(
        env: Env,
        smart_account: Address,
        max_per_window: i128,
        window_ledgers: u32,
    ) -> Result<(), CapError> {
        smart_account.require_auth();

        if max_per_window <= 0 || window_ledgers == 0 {
            return Err(CapError::InvalidConfig);
        }

        let config = CapConfig {
            max_per_window,
            window_ledgers,
        };
        let usage = Usage {
            window_start: env.ledger().sequence(),
            spent: 0,
        };

        let cfg_key = DataKey::CapConfig(smart_account.clone());
        let usage_key = DataKey::WindowUsage(smart_account.clone());

        env.storage().persistent().set(&cfg_key, &config);
        env.storage().persistent().set(&usage_key, &usage);
        env.storage()
            .persistent()
            .extend_ttl(&cfg_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .persistent()
            .extend_ttl(&usage_key, TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("spend_cap"), symbol_short!("installed")),
            (smart_account, max_per_window, window_ledgers),
        );
        Ok(())
    }

    /// Enforces the rolling-window spend cap for a spend of `amount` stroops.
    #[allow(deprecated)]
    pub fn enforce_spend(env: Env, smart_account: Address, amount: i128) -> Result<(), CapError> {
        smart_account.require_auth();

        if amount <= 0 {
            return Err(CapError::InvalidAmount);
        }

        let cfg_key = DataKey::CapConfig(smart_account.clone());
        let config: CapConfig = env
            .storage()
            .persistent()
            .get(&cfg_key)
            .ok_or(CapError::NotInstalled)?;

        let usage_key = DataKey::WindowUsage(smart_account.clone());
        let mut usage: Usage = env
            .storage()
            .persistent()
            .get(&usage_key)
            .ok_or(CapError::NotInstalled)?;

        let current_ledger = env.ledger().sequence();
        let window_end = usage.window_start.saturating_add(config.window_ledgers);
        if current_ledger >= window_end {
            usage.window_start = current_ledger;
            usage.spent = 0;
        }

        let new_spent = usage.spent.checked_add(amount).ok_or(CapError::Overflow)?;
        if new_spent > config.max_per_window {
            return Err(CapError::SpendLimitExceeded);
        }

        usage.spent = new_spent;
        env.storage().persistent().set(&usage_key, &usage);
        env.storage()
            .persistent()
            .extend_ttl(&cfg_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .persistent()
            .extend_ttl(&usage_key, TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("spend_cap"), symbol_short!("enforced")),
            (smart_account, amount, new_spent),
        );
        Ok(())
    }

    /// Returns the current rolling-window usage record for a smart account.
    pub fn get_usage(env: Env, smart_account: Address) -> Result<Usage, CapError> {
        let usage_key = DataKey::WindowUsage(smart_account);
        let usage: Usage = env
            .storage()
            .persistent()
            .get(&usage_key)
            .ok_or(CapError::NotInstalled)?;

        env.storage()
            .persistent()
            .extend_ttl(&usage_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        Ok(usage)
    }
}
