# User Guides

## Wallet Owners (Human Smart Accounts)

1. Open **PolicyMesh Studio** and connect with either **Register WebAuthn Passkey** (hardware biometrics) or **Ed25519 Testnet Sandbox** (instant ephemeral keypair for desktop testing).
2. Click **Fund Testnet XLM** to receive Testnet XLM from Friendbot.
3. In **Policy Composer**, set your trusted **Guardian Address** and **Recovery Delay (Ledgers)**.
4. Test **Simulate Coercion Transfer** in the **Attack Sandbox** to confirm transfers fail with `DuressError::AccountLocked` whenever duress mode is armed.

## Guardians

1. When a wallet owner triggers duress lockdown, all outgoing transfers fail on-chain immediately.
2. Once the owner confirms they are safe out-of-band, the guardian calls `request_recovery(smart_account)`.
3. After `recovery_delay_ledgers` ledgers close, the guardian calls `complete_recovery(smart_account)` to lift the lockdown.

## AI Agent Operators

1. Configure `AgentSpendCap` with a hard stroop limit (`max_per_window`) and rolling `window_ledgers`.
2. Before signing any payment or HTTP 402 settlement, run `PolicySimulator.simulateSpendCapEnforce(...)` (or `policymesh sim --policy spend-cap ...`) to fail fast without wasting network fees.
3. Use `WatchtowerClient` from `@policymesh/sdk` to automatically pay `0.05 XLM` MPP 402 challenges when dispatching emergency alerts.
