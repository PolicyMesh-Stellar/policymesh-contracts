#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env};

const TTL_THRESHOLD: u32 = 17_280; // ~1 day at 5s/ledger
const TTL_EXTEND_TO: u32 = 518_400; // ~30 days at 5s/ledger

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum DuressError {
    NotInstalled = 1,
    AccountLocked = 2,
    AccountNotLocked = 3,
    InvalidRecoveryDelay = 4,
    RecoveryNotRequested = 5,
    RecoveryDelayNotElapsed = 6,
    Overflow = 7,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Config(Address),
    LockState(Address),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DuressConfig {
    pub recovery_delay_ledgers: u32,
    pub guardian: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LockRecord {
    pub locked: bool,
    pub locked_at_ledger: u32,
    pub unlock_requested_at: u32,
}

#[contract]
pub struct DuressPolicy;

#[contractimpl]
impl DuressPolicy {
    /// Installs the duress policy for a smart account with a guardian and recovery delay.
    #[allow(deprecated)]
    pub fn install(
        env: Env,
        smart_account: Address,
        guardian: Address,
        recovery_delay_ledgers: u32,
    ) -> Result<(), DuressError> {
        smart_account.require_auth();

        if recovery_delay_ledgers == 0 {
            return Err(DuressError::InvalidRecoveryDelay);
        }

        let config = DuressConfig {
            recovery_delay_ledgers,
            guardian: guardian.clone(),
        };
        let state = LockRecord {
            locked: false,
            locked_at_ledger: 0,
            unlock_requested_at: 0,
        };

        let cfg_key = DataKey::Config(smart_account.clone());
        let state_key = DataKey::LockState(smart_account.clone());

        env.storage().persistent().set(&cfg_key, &config);
        env.storage().persistent().set(&state_key, &state);
        env.storage()
            .persistent()
            .extend_ttl(&cfg_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .persistent()
            .extend_ttl(&state_key, TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("duress"), symbol_short!("installed")),
            (smart_account, guardian, recovery_delay_ledgers),
        );
        Ok(())
    }

    /// Triggers emergency duress lockdown for an installed smart account.
    #[allow(deprecated)]
    pub fn trigger_duress(env: Env, smart_account: Address) -> Result<(), DuressError> {
        let cfg_key = DataKey::Config(smart_account.clone());
        if !env.storage().persistent().has(&cfg_key) {
            return Err(DuressError::NotInstalled);
        }

        let current_ledger = env.ledger().sequence();
        let state = LockRecord {
            locked: true,
            locked_at_ledger: current_ledger,
            unlock_requested_at: 0,
        };

        let state_key = DataKey::LockState(smart_account.clone());
        env.storage().persistent().set(&state_key, &state);
        env.storage()
            .persistent()
            .extend_ttl(&cfg_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .persistent()
            .extend_ttl(&state_key, TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("duress"), symbol_short!("locked")),
            (smart_account, current_ledger),
        );
        Ok(())
    }

    /// Policy enforcement hook: rejects execution if the smart account is locked.
    pub fn enforce(env: Env, smart_account: Address) -> Result<(), DuressError> {
        let state_key = DataKey::LockState(smart_account);
        let state: LockRecord = env
            .storage()
            .persistent()
            .get(&state_key)
            .ok_or(DuressError::NotInstalled)?;

        if state.locked {
            return Err(DuressError::AccountLocked);
        }
        Ok(())
    }

    /// Guardian initiates the timelocked recovery countdown for a locked smart account.
    #[allow(deprecated)]
    pub fn request_recovery(env: Env, smart_account: Address) -> Result<(), DuressError> {
        let cfg_key = DataKey::Config(smart_account.clone());
        let config: DuressConfig = env
            .storage()
            .persistent()
            .get(&cfg_key)
            .ok_or(DuressError::NotInstalled)?;

        config.guardian.require_auth();

        let state_key = DataKey::LockState(smart_account.clone());
        let mut state: LockRecord = env
            .storage()
            .persistent()
            .get(&state_key)
            .ok_or(DuressError::NotInstalled)?;

        if !state.locked {
            return Err(DuressError::AccountNotLocked);
        }

        let current_ledger = env.ledger().sequence();
        state.unlock_requested_at = current_ledger;

        env.storage().persistent().set(&state_key, &state);
        env.storage()
            .persistent()
            .extend_ttl(&cfg_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .persistent()
            .extend_ttl(&state_key, TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("duress"), symbol_short!("req_rec")),
            (smart_account, current_ledger),
        );
        Ok(())
    }

    /// Guardian completes recovery once the configured recovery delay has elapsed.
    #[allow(deprecated)]
    pub fn complete_recovery(env: Env, smart_account: Address) -> Result<(), DuressError> {
        let cfg_key = DataKey::Config(smart_account.clone());
        let config: DuressConfig = env
            .storage()
            .persistent()
            .get(&cfg_key)
            .ok_or(DuressError::NotInstalled)?;

        config.guardian.require_auth();

        let state_key = DataKey::LockState(smart_account.clone());
        let state: LockRecord = env
            .storage()
            .persistent()
            .get(&state_key)
            .ok_or(DuressError::NotInstalled)?;

        if !state.locked {
            return Err(DuressError::AccountNotLocked);
        }
        if state.unlock_requested_at == 0 {
            return Err(DuressError::RecoveryNotRequested);
        }

        let unlock_ready_at = state
            .unlock_requested_at
            .checked_add(config.recovery_delay_ledgers)
            .ok_or(DuressError::Overflow)?;

        let current_ledger = env.ledger().sequence();
        if current_ledger < unlock_ready_at {
            return Err(DuressError::RecoveryDelayNotElapsed);
        }

        let unlocked = LockRecord {
            locked: false,
            locked_at_ledger: 0,
            unlock_requested_at: 0,
        };

        env.storage().persistent().set(&state_key, &unlocked);
        env.storage()
            .persistent()
            .extend_ttl(&cfg_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .persistent()
            .extend_ttl(&state_key, TTL_THRESHOLD, TTL_EXTEND_TO);

        env.events().publish(
            (symbol_short!("duress"), symbol_short!("recovered")),
            (smart_account, current_ledger),
        );
        Ok(())
    }

    /// Returns the current duress lock record for a smart account.
    pub fn get_status(env: Env, smart_account: Address) -> Result<LockRecord, DuressError> {
        let state_key = DataKey::LockState(smart_account);
        let state: LockRecord = env
            .storage()
            .persistent()
            .get(&state_key)
            .ok_or(DuressError::NotInstalled)?;

        env.storage()
            .persistent()
            .extend_ttl(&state_key, TTL_THRESHOLD, TTL_EXTEND_TO);
        Ok(state)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger};
    use soroban_sdk::Env;

    #[test]
    fn test_duress_lockdown_and_timelocked_recovery() {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().with_mut(|li| {
            li.sequence_number = 1_000;
        });

        let contract_id = env.register(DuressPolicy, ());
        let client = DuressPolicyClient::new(&env, &contract_id);

        let smart_account = Address::generate(&env);
        let guardian = Address::generate(&env);
        let delay: u32 = 100;

        client.install(&smart_account, &guardian, &delay);
        client.enforce(&smart_account);

        let status = client.get_status(&smart_account);
        assert!(!status.locked);

        // Trigger duress lockdown
        client.trigger_duress(&smart_account);
        let locked_status = client.get_status(&smart_account);
        assert!(locked_status.locked);
        assert_eq!(locked_status.locked_at_ledger, 1_000);

        // Enforce must reject while locked
        assert_eq!(
            client.try_enforce(&smart_account),
            Err(Ok(DuressError::AccountLocked))
        );

        // Completing recovery before requesting it fails
        assert_eq!(
            client.try_complete_recovery(&smart_account),
            Err(Ok(DuressError::RecoveryNotRequested))
        );

        // Guardian requests recovery at ledger 1_050
        env.ledger().with_mut(|li| {
            li.sequence_number = 1_050;
        });
        client.request_recovery(&smart_account);

        // Attempt to complete recovery before delay elapses (ledger 1_149 < 1_150)
        env.ledger().with_mut(|li| {
            li.sequence_number = 1_149;
        });
        assert_eq!(
            client.try_complete_recovery(&smart_account),
            Err(Ok(DuressError::RecoveryDelayNotElapsed))
        );

        // Advance to exact unlock ledger (1_150) and complete recovery
        env.ledger().with_mut(|li| {
            li.sequence_number = 1_150;
        });
        client.complete_recovery(&smart_account);

        let recovered_status = client.get_status(&smart_account);
        assert!(!recovered_status.locked);
        assert_eq!(recovered_status.unlock_requested_at, 0);

        // Enforcement succeeds again
        client.enforce(&smart_account);
    }

    #[test]
    fn test_invalid_config_and_uninstalled_account() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(DuressPolicy, ());
        let client = DuressPolicyClient::new(&env, &contract_id);

        let smart_account = Address::generate(&env);
        let guardian = Address::generate(&env);

        assert_eq!(
            client.try_install(&smart_account, &guardian, &0),
            Err(Ok(DuressError::InvalidRecoveryDelay))
        );
        assert_eq!(
            client.try_enforce(&smart_account),
            Err(Ok(DuressError::NotInstalled))
        );
        assert_eq!(
            client.try_trigger_duress(&smart_account),
            Err(Ok(DuressError::NotInstalled))
        );
    }
}
