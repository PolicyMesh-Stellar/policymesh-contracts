# Stellar Testnet Deployments

Run `./scripts/deploy-testnet.ps1` with a funded Stellar CLI Testnet identity to build, deploy, and register all three PolicyMesh contracts on **Stellar Testnet**.

| Contract | Network | Contract ID | WASM Hash |
| :--- | :--- | :--- | :--- |
| `policy-registry` | Stellar Testnet | _Deploy via `scripts/deploy-testnet.ps1`_ | _Generated on build_ |
| `duress-policy` | Stellar Testnet | _Deploy via `scripts/deploy-testnet.ps1`_ | _Generated on build_ |
| `agent-spend-cap` | Stellar Testnet | _Deploy via `scripts/deploy-testnet.ps1`_ | _Generated on build_ |

## Explorer Links

Once deployed, inspect contracts and transactions on Stellar Expert:
- `https://stellar.expert/explorer/testnet/contract/<CONTRACT_ID>`
