# Introduction

## What PolicyMesh Is

PolicyMesh is an open-source policy-as-code layer for **OpenZeppelin Soroban Smart Accounts** on Stellar. It provides modular on-chain authorization rules (`duress-policy`, `agent-spend-cap`, and `policy-registry`), a TypeScript SDK and pre-flight `HostError` simulator, a pay-per-alert **MPP 402 Watchtower**, and a browser studio for testing attack scenarios on Stellar Testnet.

## The Problem

Smart accounts separate key custody from transaction authorization, but two practical failure modes remain unsolved for everyday users and autonomous agents:

1. **Physical coercion and key compromise:** If an attacker forces a user to unlock a passkey or sign a transfer, a standard signature check passes immediately and drains the account before a guardian can react.
2. **Unbounded AI agent spending:** Autonomous agents paying for APIs over HTTP 402 (MPP / x402) need signing authority, but a buggy prompt or compromised tool call can drain a wallet in seconds if spending limits live only off-chain.

## How It Works Step by Step

1. **Register & Verify:** Canonical policy WASM hashes are published to `policy-registry` on Stellar.
2. **Install Policies:** A smart account installs `duress-policy` (specifying a guardian address and a recovery delay in ledgers) and/or `agent-spend-cap` (specifying a maximum stroop budget per rolling ledger window).
3. **Pre-Flight Simulation:** Wallets and agents run read-only Soroban RPC simulations via `@policymesh/sdk` before signing. Violations return typed contract errors (`DuressError::AccountLocked` or `CapError::SpendLimitExceeded`).
4. **Emergency Watchtower Dispatch:** When coercion or anomalous spend is detected, any client can call the Watchtower endpoint (`POST /api/watchtower/dispatch`). The server responds with `402 Payment Required` (`0.05 XLM` via `@stellar/mpp` Charge Mode), verifies and settles the Soroban SAC transfer, and returns a `Payment-Receipt` with the settlement transaction hash.
5. **Timelocked Recovery:** Only the designated guardian can call `request_recovery` and, after the configured ledger delay has elapsed, `complete_recovery` to unlock the smart account.
