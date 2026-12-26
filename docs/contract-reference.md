# Smart Contract Reference

All contracts target `wasm32v1-none`, use `soroban-sdk v30.1.0`, extend storage TTL (`threshold = 17,280`, `extend_to = 518,400`), and avoid `unwrap()`/`expect()` outside tests.

## 1. `policy-registry`
- **Testnet ID:** `CA46AUUJQV6XX3X5NPSGXB5W6ZXKAYCLGGQJWCQHXAIB6UMH4KKIRKRP`

| Function | Parameters | Returns | Auth | Event |
| :--- | :--- | :--- | :--- | :--- |
| `initialize` | `admin: Address` | `Result<(), RegistryError>` | `admin` | `("policy", "init")` |
| `register_policy` | `name: Symbol, wasm_hash: BytesN<32>, version: u32` | `Result<(), RegistryError>` | `admin` | `("policy", "registered")` |
| `set_active` | `name: Symbol, active: bool` | `Result<(), RegistryError>` | `admin` | `("policy", "status")` |
| `get_policy` | `name: Symbol` | `Result<PolicyRecord, RegistryError>` | None | — |

## 2. `duress-policy`
- **Testnet ID:** `CDERPYJNBZIAGJ6SIKMGHNR74OBNKUN4CUQTSS5UJN74LSFRPJWY4DAW`

| Function | Parameters | Returns | Auth | Event |
| :--- | :--- | :--- | :--- | :--- |
| `install` | `smart_account: Address, guardian: Address, recovery_delay_ledgers: u32` | `Result<(), DuressError>` | `smart_account` | `("duress", "installed")` |
| `trigger_duress` | `smart_account: Address` | `Result<(), DuressError>` | None (tripwire) | `("duress", "locked")` |
| `enforce` | `smart_account: Address` | `Result<(), DuressError>` | None (check) | — |
| `request_recovery` | `smart_account: Address` | `Result<(), DuressError>` | `guardian` | `("duress", "req_rec")` |
| `complete_recovery` | `smart_account: Address` | `Result<(), DuressError>` | `guardian` | `("duress", "recovered")` |
| `get_status` | `smart_account: Address` | `Result<LockRecord, DuressError>` | None | — |

## 3. `agent-spend-cap`
- **Testnet ID:** `CAP54CZFFZRZU62JGECQQY5EKEYFQLZV23L4QZU2ESM432ZOTLQ5XHYA`

| Function | Parameters | Returns | Auth | Event |
| :--- | :--- | :--- | :--- | :--- |
| `install` | `smart_account: Address, max_per_window: i128, window_ledgers: u32` | `Result<(), CapError>` | `smart_account` | `("spend_cap", "installed")` |
| `enforce_spend` | `smart_account: Address, amount: i128` | `Result<(), CapError>` | `smart_account` | `("spend_cap", "enforced")` |
| `get_usage` | `smart_account: Address` | `Result<Usage, CapError>` | None | — |
