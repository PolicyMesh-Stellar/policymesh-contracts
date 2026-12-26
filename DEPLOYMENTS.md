# Stellar Testnet Deployments

All three PolicyMesh contracts are built with `stellar contract build` (`wasm32v1-none`, `soroban-sdk v30.1.0`) and deployed live on **Stellar Testnet** (`Test SDF Network ; September 2015`).

## Deployed Contracts

| Contract | Contract ID | WASM Hash | Explorer |
| :--- | :--- | :--- | :--- |
| **`policy-registry`** | `CA46AUUJQV6XX3X5NPSGXB5W6ZXKAYCLGGQJWCQHXAIB6UMH4KKIRKRP` | `013c81a2eaab1cbdf61ec323a04d79a93f31cb4827f18ec153c9da7f66e9d495` | [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CA46AUUJQV6XX3X5NPSGXB5W6ZXKAYCLGGQJWCQHXAIB6UMH4KKIRKRP) |
| **`duress-policy`** | `CDERPYJNBZIAGJ6SIKMGHNR74OBNKUN4CUQTSS5UJN74LSFRPJWY4DAW` | `39a5ed2d3be24611eed488c7490274332a6ff05ef2eb4ed7e35970cacf2df989` | [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CDERPYJNBZIAGJ6SIKMGHNR74OBNKUN4CUQTSS5UJN74LSFRPJWY4DAW) |
| **`agent-spend-cap`** | `CAP54CZFFZRZU62JGECQQY5EKEYFQLZV23L4QZU2ESM432ZOTLQ5XHYA` | `766350401812a9665ab8a7e6cd995a4594cdded1bbd21b82adb6a6d3a43f61fa` | [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CAP54CZFFZRZU62JGECQQY5EKEYFQLZV23L4QZU2ESM432ZOTLQ5XHYA) |

## On-Chain Initialization & Registration Transactions

- **Registry Admin:** `GAD5W725BILZIZPLT4UYYF5RV75HXPY3AZTCEDQR6NYNOP3VLGGXNZFQ`
- **`initialize(admin)`:** [`db71c042...`](https://stellar.expert/explorer/testnet/tx/db71c04223fc00fae41d6679920a8705d19980e01314d5f7321aa1ce38adbeac)
- **`register_policy(duress_policy, v1)`:** [`3b59a67c...`](https://stellar.expert/explorer/testnet/tx/3b59a67c264746ec4c54d705e68748b7eed42042019922c55c7ce0a3132f636a)
- **`register_policy(agent_spend_cap, v1)`:** [`903395d0...`](https://stellar.expert/explorer/testnet/tx/903395d0a40075dc7b03a63c45d454896ee677f3f5fd9ef64794c6ed271dce84)

## Re-deploying Yourself

```powershell
stellar keys generate policymesh-admin --network testnet --fund
./scripts/deploy-testnet.ps1 -Identity policymesh-admin
```
