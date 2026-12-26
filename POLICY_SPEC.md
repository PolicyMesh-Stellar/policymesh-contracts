# PolicyMesh Soroban Policy Specification

This document specifies the storage layout, authorization invariants, error codes, and event schemas for the PolicyMesh smart contract suite designed for OpenZeppelin Soroban Smart Accounts.

## 1. `policy-registry`

Canonical registry mapping human-readable policy symbols to audited/versioned WASM hashes.

### Storage (`DataKey`)
- `DataKey::Admin` (Instance) -> `Address`
- `DataKey::Policy(Symbol)` (Persistent) -> `PolicyRecord { name: Symbol, wasm_hash: BytesN<32>, version: u32, active: bool }`

### Interface
| Function | Auth | Description | Events |
| :--- | :--- | :--- | :--- |
| `initialize(admin)` | `admin.require_auth()` | One-time admin initialization | `("policy", "init")` |
| `register_policy(name, wasm_hash, version)` | `admin.require_auth()` | Registers or upgrades a policy (`version > 0`) | `("policy", "registered")` |
| `set_active(name, active)` | `admin.require_auth()` | Enables or disables a registered policy | `("policy", "status")` |
| `get_policy(name)` | None (read-only) | Returns `PolicyRecord` or `PolicyNotFound` | — |

### Errors (`RegistryError`)
- `1`: `AlreadyInitialized`
- `2`: `NotInitialized`
- `3`: `PolicyNotFound`
- `4`: `InvalidVersion`

---

## 2. `duress-policy`

Coercion-resistant account lockdown policy with guardian-initiated, timelocked recovery.

### Storage (`DataKey`)
- `DataKey::Config(Address)` (Persistent) -> `DuressConfig { recovery_delay_ledgers: u32, guardian: Address }`
- `DataKey::LockState(Address)` (Persistent) -> `LockRecord { locked: bool, locked_at_ledger: u32, unlock_requested_at: u32 }`

### Interface
| Function | Auth | Description | Events |
| :--- | :--- | :--- | :--- |
| `install(smart_account, guardian, recovery_delay_ledgers)` | `smart_account.require_auth()` | Installs duress configuration and initializes unlocked state | `("duress", "installed")` |
| `trigger_duress(smart_account)` | None (emergency tripwire) | Locks `smart_account` immediately at current ledger | `("duress", "locked")` |
| `enforce(smart_account)` | None (policy check) | Returns `Err(AccountLocked)` if locked, else `Ok(())` | — |
| `request_recovery(smart_account)` | `guardian.require_auth()` | Starts the recovery timelock countdown | `("duress", "req_rec")` |
| `complete_recovery(smart_account)` | `guardian.require_auth()` | Unlocks once `ledger >= unlock_requested_at + recovery_delay_ledgers` | `("duress", "recovered")` |
| `get_status(smart_account)` | None (read-only) | Returns `LockRecord` | — |

### Errors (`DuressError`)
- `1`: `NotInstalled`
- `2`: `AccountLocked`
- `3`: `AccountNotLocked`
- `4`: `InvalidRecoveryDelay`
- `5`: `RecoveryNotRequested`
- `6`: `RecoveryDelayNotElapsed`
- `7`: `Overflow`

---

## 3. `agent-spend-cap`

Rolling-window stroop spend-limit policy for autonomous AI agents operating on Soroban Smart Accounts.

### Storage (`DataKey`)
- `DataKey::CapConfig(Address)` (Persistent) -> `CapConfig { max_per_window: i128, window_ledgers: u32 }`
- `DataKey::WindowUsage(Address)` (Persistent) -> `Usage { window_start: u32, spent: i128 }`

### Interface
| Function | Auth | Description | Events |
| :--- | :--- | :--- | :--- |
| `install(smart_account, max_per_window, window_ledgers)` | `smart_account.require_auth()` | Sets per-window spend cap (in stroops) and window length | `("spend_cap", "installed")` |
| `enforce_spend(smart_account, amount)` | `smart_account.require_auth()` | Resets window if expired; rejects if `spent + amount > max_per_window` | `("spend_cap", "enforced")` |
| `get_usage(smart_account)` | None (read-only) | Returns current `Usage { window_start, spent }` | — |

### Errors (`CapError`)
- `1`: `NotInstalled`
- `2`: `InvalidConfig`
- `3`: `InvalidAmount`
- `4`: `SpendLimitExceeded`
- `5`: `Overflow`
