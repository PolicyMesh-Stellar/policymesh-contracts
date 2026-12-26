# Protocol Mechanics

## 1. DuressPolicy State Machine

Each installed smart account stores a `DuressConfig` and a `LockRecord` in persistent Soroban storage:

- **Unlocked (`locked = false`):** `enforce(smart_account)` returns `Ok(())`.
- **Locked (`locked = true`, `unlock_requested_at = 0`):** Entered immediately when `trigger_duress(smart_account)` is called. Every subsequent `enforce(smart_account)` returns `Err(DuressError::AccountLocked)` (`Error(Contract, #2)`).
- **Recovery Pending (`locked = true`, `unlock_requested_at > 0`):** Entered when `guardian` calls `request_recovery(smart_account)`. `enforce` still rejects. `complete_recovery` rejects with `Err(DuressError::RecoveryDelayNotElapsed)` (`#6`) while `current_ledger < unlock_requested_at + recovery_delay_ledgers`.
- **Recovered (`locked = false`):** Entered once `guardian` calls `complete_recovery` at or after `unlock_requested_at + recovery_delay_ledgers`.

### Worked Timelock Example
Stellar closes ledgers roughly every **5 seconds**:
- `recovery_delay_ledgers = 1728` -> `1728 * 5s = 8,640s` (**2.4 hours**).
- `recovery_delay_ledgers = 17280` -> `17280 * 5s = 86,400s` (**24 hours**).
- If `request_recovery` runs at ledger `1,000,000` with `delay = 1728`, `complete_recovery` fails at ledger `1,001,727` and succeeds at ledger `1,001,728`.

---

## 2. AgentSpendCap Rolling Window

All amounts are stored as `i128` **stroops** (`1 XLM = 10,000,000 stroops`). Floating-point arithmetic is never used.

### Worked Spend Cap Example
Configuration: `max_per_window = 200_000_000` (20 XLM), `window_ledgers = 120` (~10 minutes).
1. Installed at ledger `500` -> `Usage { window_start: 500, spent: 0 }`.
2. Agent spends `50_000_000` (5 XLM) at ledger `510` -> `spent = 50_000_000` -> **ALLOWED**.
3. Agent attempts `250_000_000` (25 XLM) at ledger `520` -> `50M + 250M = 300M > 200M` -> **REJECTED (`CapError::SpendLimitExceeded`, `#4`)**. `spent` remains `50_000_000`.
4. Ledger advances to `620` (`620 >= 500 + 120`). Window resets to `window_start = 620, spent = 0`. A `150_000_000` (15 XLM) spend is now **ALLOWED**.

---

## 3. MPP 402 Watchtower Economics

Watchtower nodes prevent spam and fund Soroban transaction fees without subscriptions or API keys using `@stellar/mpp` Charge Mode:
- Default charge per dispatch: **0.05 XLM** (`500,000 stroops`) paid directly via Stellar Native Asset SAC (`XLM_SAC_TESTNET`) to `STELLAR_RECIPIENT`.
- No external facilitator is required: the client signs the SAC transfer, the Watchtower simulates and broadcasts it directly to Soroban RPC, and returns a base64url `Payment-Receipt` header containing the settled transaction hash.
