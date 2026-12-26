<p align="center">
  <img src="./assets/logo.png" alt="PolicyMesh Logo" width="96" />
</p>

# PolicyMesh Contracts

[![Rust & Soroban CI](https://github.com/PolicyMesh-Stellar/policymesh-contracts/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/PolicyMesh-Stellar/policymesh-contracts/actions/workflows/rust-ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Open-source **Policy-as-Code** Soroban smart contracts for **OpenZeppelin Soroban Smart Accounts**, providing composable on-chain authorization guardrails for human users and autonomous AI agents.

## Contracts

| Crate | Purpose |
| :--- | :--- |
| [`policy-registry`](contracts/policy-registry/src/lib.rs) | Admin-governed registry of versioned PolicyMesh WASM hashes and active flags |
| [`duress-policy`](contracts/duress-policy/src/lib.rs) | Coercion-resistant account lockdown with guardian-initiated timelocked recovery |
| [`agent-spend-cap`](contracts/agent-spend-cap/src/lib.rs) | Rolling-window stroop spending limits for autonomous AI agent signers |

See [POLICY_SPEC.md](POLICY_SPEC.md) for full storage layouts, error codes, and event schemas.

## Quickstart

### Prerequisites
- Rust `1.91+` with `wasm32v1-none` target (`rustup target add wasm32v1-none`)
- Stellar CLI `v30.0.0+` (`stellar --version`)

### Build & Test
```bash
# Run all unit tests
cargo test --workspace

# Run strict linter
cargo clippy --workspace --all-targets -- -D warnings

# Build optimized Soroban WASM artifacts
stellar contract build
```

### Deploy to Stellar Testnet
```powershell
./scripts/deploy-testnet.ps1 -Identity <your-funded-testnet-identity>
```

## Ecosystem Repositories
- **Contracts:** [`PolicyMesh-Stellar/policymesh-contracts`](https://github.com/PolicyMesh-Stellar/policymesh-contracts)
- **TypeScript SDK & MPP 402 Watchtower:** [`PolicyMesh-Stellar/policymesh-sdk`](https://github.com/PolicyMesh-Stellar/policymesh-sdk)
- **Web Studio & Attack Sandbox:** [`PolicyMesh-Stellar/policymesh-studio`](https://github.com/PolicyMesh-Stellar/policymesh-studio)

## Security
These contracts are **unaudited**. See [SECURITY.md](SECURITY.md) before any production use.
