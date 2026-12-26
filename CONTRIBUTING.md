# Contributing to `policymesh-contracts`

Thank you for your interest in contributing to **PolicyMesh**! This repository is built to meet **Stellar Drips Wave** open-source standards.

## Development Setup

1. Install Rust (v1.91.0+) and add the Soroban WASM target:
   ```bash
   rustup target add wasm32v1-none
   ```
2. Install Stellar CLI (v30.0.0+):
   ```bash
   cargo install --locked stellar-cli
   ```
3. Run tests and linter:
   ```bash
   cargo test --workspace
   cargo clippy --workspace --all-targets -- -D warnings
   cargo fmt --all -- --check
   ```
4. Build optimized Soroban WASM artifacts:
   ```bash
   stellar contract build
   ```

## Coding Standards

- `#![no_std]` in all contract crates.
- No `unwrap()` or `expect()` outside `#[cfg(test)]`.
- No floating-point math; use integer/stroop arithmetic with overflow checks enabled.
- Explicit `#[contracterror]` enums for all error paths.
- Explicit `require_auth()` on every privileged or account-scoped state mutation.
- Explicit TTL extensions for instance and persistent storage.
- Structured `env.events().publish(...)` events on every state mutation.

## Pull Request & Commit Conventions

- Follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat(scope): ...`, `fix(scope): ...`, `test(scope): ...`, `docs(scope): ...`, `ci(scope): ...`).
- Keep pull requests focused on a single logical change with accompanying unit tests.
