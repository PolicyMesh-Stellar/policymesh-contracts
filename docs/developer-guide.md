# Developer Guide & Hosting Topology

## Hosting Topology

```text
Browser (User / Evaluator)
   ├──► PolicyMesh Studio (Vercel — Next.js 15 App Router)
   │        ├──► Direct Read/Write Calls ──► Stellar Testnet Soroban RPC (https://soroban-testnet.stellar.org)
   │        └──► POST /api/watchtower/dispatch ──► MPP 402 Watchtower (Render — Node.js 22 Express)
   │                                                    └──► Verifies & settles 0.05 XLM SAC transfer via Soroban RPC
   └──► Stellar Expert Explorer (https://stellar.expert/explorer/testnet/tx/<hash>)
```

- **Frontend (`policymesh-studio`) -> Vercel:** Zero-config Next.js App Router hosting. Set `NEXT_PUBLIC_SOROBAN_RPC_URL`, `NEXT_PUBLIC_REGISTRY_CONTRACT_ID`, `NEXT_PUBLIC_DURESS_CONTRACT_ID`, `NEXT_PUBLIC_SPEND_CAP_CONTRACT_ID`, and `NEXT_PUBLIC_WATCHTOWER_URL` in Vercel Project Settings before building (Next.js inlines `NEXT_PUBLIC_*` variables at build time).
- **Watchtower (`policymesh-sdk`) -> Render Web Service:** Long-running Node.js 22 service.
  - Build command: `npm install && npm run build`
  - Start command: `npm run watchtower`
  - Environment variables: `STELLAR_RECIPIENT`, `MPP_SECRET_KEY`, `WATCHTOWER_PRICE_XLM=0.05`, `SOROBAN_RPC_URL=https://soroban-testnet.stellar.org`.

## SDK Usage Example

```ts
import { PolicySimulator } from "@policymesh/sdk";

const simulator = new PolicySimulator({
  rpcUrl: "https://soroban-testnet.stellar.org",
});

const result = await simulator.simulateDuressEnforce(
  "CDERPYJNBZIAGJ6SIKMGHNR74OBNKUN4CUQTSS5UJN74LSFRPJWY4DAW",
  "G...",
);
console.log(result); // { allowed: false, errorCode: "DuressError::AccountLocked", rawError: "..." }
```

## Watchtower HTTP API

### `GET /api/health`
```json
{
  "status": "ok",
  "service": "policymesh-watchtower",
  "network": "stellar:testnet",
  "currency": "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC",
  "priceXlm": "0.05"
}
```

### `POST /api/watchtower/dispatch`
- **Without payment credential:** Returns `402 Payment Required` with `WWW-Authenticate: Payment ...` challenge header.
- **With valid `@stellar/mpp` Charge credential:** Returns `200 OK`, `Payment-Receipt` header, and JSON body containing `dispatched: true`, `txHash`, `smartAccount`, and `timestamp`.
