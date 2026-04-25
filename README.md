# 🪙 ChitChain — On-Chain Chit Fund Protocol

> Digitizing India's $50B+ informal rotating savings economy on Solana

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Solana](https://img.shields.io/badge/Solana-Mainnet%20Ready-9945FF)](https://solana.com)
[![Anchor](https://img.shields.io/badge/Anchor-0.29-blue)](https://anchor-lang.com)
[![Tests](https://img.shields.io/badge/Tests-Passing-brightgreen)](#testing)

---

## 📖 What is a Chit Fund?

A **chit fund** is a rotating savings and credit association (ROSCA) deeply embedded in Indian culture. Here's how it works:

- N members each contribute a fixed amount every month
- Total pot (N × contribution) is auctioned or randomly assigned to one member each month
- Over N months, every member wins the pot exactly once
- Traditionally managed by a "foreman" — creating trust and fraud risks

**ChitChain eliminates the foreman** by encoding the rules in a Solana smart contract with Switchboard VRF for provably fair winner selection.

---

## ✨ Features

| Feature | Description |
|---|---|
| 🔐 **Trustless** | No central foreman; smart contract enforces all rules |
| 🎲 **VRF Randomness** | Switchboard VRF for verifiable, on-chain randomness |
| 💸 **Auto Payouts** | Winner receives funds instantly upon round completion |
| 🛡️ **Collateral System** | Members stake collateral to prevent defaults |
| 🗳️ **Auction Mode** | Optional discount auction — highest bidder wins, savings distributed |
| 📊 **Transparent History** | All rounds, winners, and contributions permanently on-chain |
| 📱 **Mobile-First dApp** | React frontend with Phantom/Backpack wallet support |
| 🔔 **Notifications** | Email/SMS alerts for contribution deadlines and wins |

---

## 🏗️ Architecture

```
chitfund-protocol/
├── programs/
│   └── chitfund/              # Anchor smart contract
│       └── src/
│           ├── lib.rs          # Program entrypoint
│           ├── state.rs        # Account structures
│           ├── instructions/   # Instruction handlers
│           │   ├── initialize.rs
│           │   ├── join.rs
│           │   ├── contribute.rs
│           │   ├── request_vrf.rs
│           │   ├── settle_round.rs
│           │   └── close.rs
│           └── errors.rs       # Custom errors
├── app/                        # React/Next.js frontend
│   └── src/
│       ├── components/         # UI components
│       ├── hooks/              # Wallet & program hooks
│       ├── utils/              # Helpers & constants
│       └── types/              # TypeScript types
├── tests/                      # Anchor integration tests
├── scripts/                    # Deploy & admin scripts
└── docs/                       # Detailed documentation
```

---

## 🚀 Quick Start

### Prerequisites

- [Rust](https://rustup.rs/) (stable)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools) v1.18+
- [Anchor](https://www.anchor-lang.com/docs/installation) v0.29+
- [Node.js](https://nodejs.org/) v18+
- [Yarn](https://yarnpkg.com/)

### 1. Clone & Install

```bash
git clone https://github.com/your-org/chitfund-protocol.git
cd chitfund-protocol
yarn install
```

### 2. Build the Program

```bash
anchor build
```

### 3. Run Tests

```bash
anchor test
```

### 4. Deploy to Devnet

```bash
solana config set --url devnet
anchor deploy --provider.cluster devnet
```

### 5. Run the Frontend

```bash
cd app
yarn dev
```

---

## 📐 How It Works On-Chain

### 1. Pool Creation
```
Organizer creates a ChitPool with:
  - contribution_amount (e.g., 1 SOL)
  - max_members (e.g., 12)
  - round_duration (e.g., 30 days)
  - mode: Random | Auction
```

### 2. Member Registration
```
Members join by:
  - Depositing collateral (2× contribution_amount)
  - Signing membership agreement
  - Receiving a membership NFT (optional)
```

### 3. Monthly Contribution
```
Each round:
  - Members call contribute() to deposit funds
  - Contract tracks contributors vs. defaulters
  - Deadline enforced by on-chain timestamp
```

### 4. Winner Selection (VRF)
```
After deadline:
  - Contract requests randomness from Switchboard VRF
  - VRF callback selects winner from eligible members
  - Already-won members excluded from selection
```

### 5. Payout
```
Pot distributed:
  - 95% → Winner's wallet (instant)
  - 3%  → Default insurance fund
  - 2%  → Protocol treasury
```

### 6. Completion
```
After N rounds:
  - Collateral returned to all members
  - Pool account closed
  - Final report emitted as event
```

---

## 🔒 Security Model

- **Collateral slashing**: Defaulters lose collateral to cover the pot shortage
- **Emergency exit**: Governance can freeze a pool if >33% members default
- **Upgrade authority**: Program is upgradeable via multisig timelock
- **Audit**: [Pending — OtterSec Q3 2025]

---

## 🧪 Testing

```bash
# Unit tests (Rust)
cargo test -p chitfund

# Integration tests (TypeScript/Anchor)
anchor test

# Frontend tests
cd app && yarn test
```

---

## 📄 License

MIT License — see [LICENSE](./LICENSE)

---

## 🤝 Contributing

See [CONTRIBUTING.md](./docs/CONTRIBUTING.md). PRs welcome!

---

*Built with ❤️ for the 400M+ Indians who rely on chit funds*
