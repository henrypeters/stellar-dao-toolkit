# Contributing to Stellar DAO Toolkit

Thank you for your interest in contributing! This project is part of the [Drips Wave Program](https://www.drips.network/wave/stellar).

## Getting Started

### Prerequisites

- Rust + `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- [soroban-cli](https://soroban.stellar.org/docs/getting-started/setup)
- Node.js ≥ 20
- Yarn

### Setup

```bash
git clone https://github.com/YOUR_USERNAME/stellar-dao-toolkit
cd stellar-dao-toolkit
yarn install
```

### Build contracts

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Run contract tests

```bash
cargo test
```

### Build & test SDK

```bash
cd sdk
yarn build
yarn test
```

## Issue Labels

| Label | Description |
|-------|-------------|
| `good first issue` | Small, well-scoped — great for first-time contributors |
| `help wanted` | Maintainer needs help, any experience level |
| `complexity: trivial` | < 1 hour |
| `complexity: low` | 1–4 hours |
| `complexity: medium` | 4–8 hours |
| `complexity: high` | 1–3 days |

## Open Areas

- **Treasury contract**: `withdraw()` and `spend()` functions are not implemented
- **Vote delegation**: contract and SDK support missing
- **Timelock**: no delay mechanism between proposal passing and execution
- **Frontend**: no UI exists yet
- **Integration tests**: only unit tests exist currently
- **CLI**: several commands are stubbed with TODO comments

## Pull Request Process

1. Fork the repo and create a branch: `git checkout -b feat/your-feature`
2. Make your changes and add tests
3. Run `cargo test` and `yarn test` — both must pass
4. Open a PR with a clear description of what you changed and why
