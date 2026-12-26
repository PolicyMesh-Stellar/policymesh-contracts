<p align="center">
  <img src="./assets/logo.png" alt="PolicyMesh Logo" width="96" />
</p>

# PolicyMesh Contracts

[![Rust & Soroban CI](https://github.com/PolicyMesh-Stellar/policymesh-contracts/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/PolicyMesh-Stellar/policymesh-contracts/actions/workflows/rust-ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

On-chain Soroban smart contracts implementing composable authorization policies for OpenZeppelin Smart Accounts on Stellar: a versioned policy registry, a coercion-resistant duress lockdown with timelocked guardian recovery, and a rolling-window stroop spending cap for autonomous AI agents.

## Deployed Testnet Contracts

| Contract | Testnet Contract ID | Explorer |
| :--- | :--- | :--- |
| **`policy-registry`** | `CA46AUUJQV6XX3X5NPSGXB5W6ZXKAYCLGGQJWCQHXAIB6UMH4KKIRKRP` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CA46AUUJQV6XX3X5NPSGXB5W6ZXKAYCLGGQJWCQHXAIB6UMH4KKIRKRP) |
| **`duress-policy`** | `CDERPYJNBZIAGJ6SIKMGHNR74OBNKUN4CUQTSS5UJN74LSFRPJWY4DAW` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CDERPYJNBZIAGJ6SIKMGHNR74OBNKUN4CUQTSS5UJN74LSFRPJWY4DAW) |
| **`agent-spend-cap`** | `CAP54CZFFZRZU62JGECQQY5EKEYFQLZV23L4QZU2ESM432ZOTLQ5XHYA` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CAP54CZFFZRZU62JGECQQY5EKEYFQLZV23L4QZU2ESM432ZOTLQ5XHYA) |

Full deployment records and WASM hashes live in [DEPLOYMENTS.md](DEPLOYMENTS.md). Unified documentation lives at **[policymesh-stellar.github.io](https://policymesh-stellar.github.io)** and [POLICY_SPEC.md](POLICY_SPEC.md).

## Quickstart

### Prerequisites
- Rust `1.91+` with `wasm32v1-none` target (`rustup target add wasm32v1-none`)
- Stellar CLI `v30.0.0+`

### Test, Lint & Build
```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
stellar contract build
```

## Ecosystem Repositories
- **Contracts:** [`PolicyMesh-Stellar/policymesh-contracts`](https://github.com/PolicyMesh-Stellar/policymesh-contracts)
- **TypeScript SDK & MPP 402 Watchtower:** [`PolicyMesh-Stellar/policymesh-sdk`](https://github.com/PolicyMesh-Stellar/policymesh-sdk)
- **Web Studio & Attack Sandbox:** [`PolicyMesh-Stellar/policymesh-studio`](https://github.com/PolicyMesh-Stellar/policymesh-studio)

## Maintainers

| Maintainer | GitHub | Contact |
| :--- | :--- | :--- |
| **PolicyMesh Core** | [@techAlhaji](https://github.com/techAlhaji) | `ademolabuild@gmail.com` |

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and browse [open issues](https://github.com/PolicyMesh-Stellar/policymesh-contracts/issues) by `area:*` label. These contracts are **unaudited** — see [SECURITY.md](SECURITY.md) before any production use.

## Contributors

<a href="https://github.com/PolicyMesh-Stellar/policymesh-contracts/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=PolicyMesh-Stellar/policymesh-contracts" alt="Contributors" />
</a>
