# Stellar DAO Toolkit

A governance framework for building decentralized autonomous organizations on [Stellar Soroban](https://soroban.stellar.org). Provides on-chain proposal creation, token-weighted voting, and a treasury contract — with a TypeScript SDK and CLI for seamless integration.

---

## Overview

Stellar DAO Toolkit gives teams the primitives they need to govern on-chain decisions without building governance infrastructure from scratch. Proposals are created on-chain, voted on by token holders, and executed by the DAO treasury — all verifiable and transparent on the Stellar network.

---

## Architecture

```
stellar-dao-toolkit/
├── contracts/
│   ├── governance/     # Proposal lifecycle: create → vote → finalize → execute
│   └── treasury/       # DAO fund management (deposit; withdraw/spend in progress)
├── sdk/                # TypeScript client library
├── cli/                # stellar-dao command-line interface
└── test/               # Unit and integration tests
```

---

## Contracts

### Governance

Manages the full proposal lifecycle:

| Function | Description |
|----------|-------------|
| `initialize(admin, voting_period)` | Set up the contract with an admin and voting window |
| `create_proposal(proposer, title, description)` | Submit a new proposal |
| `vote(voter, proposal_id, support, weight)` | Cast a token-weighted vote |
| `finalize(proposal_id)` | Resolve a proposal after the voting period ends |
| `execute(caller, proposal_id)` | Execute a passed proposal (admin only) |
| `get_proposal(id)` | Fetch proposal details |
| `proposal_count()` | Total number of proposals |

### Treasury

Holds funds on behalf of the DAO. Deposit is supported; `withdraw` and `spend` are not yet implemented and are tracked as open issues.

---

## SDK

```bash
npm install stellar-dao-toolkit
# or
yarn add stellar-dao-toolkit
```

```ts
import { DaoClient } from 'stellar-dao-toolkit';

const dao = new DaoClient({
  rpcUrl: 'https://soroban-testnet.stellar.org',
  contractId: 'YOUR_CONTRACT_ID',
});

// Create a proposal
const id = await dao.createProposal({
  proposer: 'G...',
  title: 'Fund developer grant',
  description: 'Allocate 1,000 XLM to core infrastructure work.',
});

// Vote on it
await dao.vote({ voter: 'G...', proposalId: id, support: true, weight: 500n });

// Fetch proposal state
const proposal = await dao.getProposal(id);
console.log(proposal.status); // 'Active'
```

---

## CLI

```bash
# Create a proposal
stellar-dao proposal create \
  --contract YOUR_CONTRACT_ID \
  --proposer G... \
  --title "Fund developer grant" \
  --description "Allocate 1,000 XLM to core infrastructure work."

# Vote
stellar-dao proposal vote --contract YOUR_CONTRACT_ID --voter G... --id 0 --support yes --weight 500

# Inspect a proposal
stellar-dao proposal get --contract YOUR_CONTRACT_ID --id 0

# Count proposals
stellar-dao proposal count --contract YOUR_CONTRACT_ID
```

---

## Getting Started

### Prerequisites

- Rust with the `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- [soroban-cli](https://soroban.stellar.org/docs/getting-started/setup)
- Node.js ≥ 20
- Yarn

### Installation

```bash
git clone https://github.com/YOUR_USERNAME/stellar-dao-toolkit
cd stellar-dao-toolkit
yarn install
```

### Build

```bash
# Build Soroban contracts
cargo build --target wasm32-unknown-unknown --release

# Build TypeScript SDK and CLI
yarn build
```

### Test

```bash
# Contract unit tests
cargo test

# SDK tests
yarn test
```

---

## Roadmap

The following features are planned and tracked as open issues. Contributions are welcome.

- [ ] Timelock contract — enforced delay between proposal passing and execution
- [ ] Vote delegation — delegate voting power to another address
- [ ] Treasury `withdraw` and `spend` functions gated by governance
- [ ] On-chain token balance verification in `vote()`
- [ ] Multi-sig proposal execution
- [ ] React frontend
- [ ] Integration tests against Stellar testnet
- [ ] Quorum configuration per proposal type

See all open issues [here](https://github.com/YOUR_USERNAME/stellar-dao-toolkit/issues).

---

## Contributing

Contributions are welcome at all experience levels. See [CONTRIBUTING.md](./CONTRIBUTING.md) for setup instructions and issue labels.

---

## License

[MIT](./LICENSE)
