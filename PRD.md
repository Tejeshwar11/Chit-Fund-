# Product Requirements Document (PRD)
## ChitChain — On-Chain Chit Fund Protocol
**Version:** 1.0  
**Date:** 2025-07-01  
**Status:** Draft  
**Owner:** Product Team

---

## 1. Executive Summary

ChitChain digitizes the Indian chit fund (rotating savings club) on the Solana blockchain. The $50B+ informal chit fund industry is plagued by fraud, foreman defaults, and lack of transparency. ChitChain replaces the trusted foreman with a smart contract, uses Switchboard VRF for provably fair winner selection, and provides a mobile-first interface accessible to non-crypto-native users.

---

## 2. Problem Statement

### 2.1 Market Context
- India's chit fund industry processes **₹4 lakh crore (~$50B)** annually
- ~**50 million participants** depend on chit funds for savings and credit access
- Traditional chit funds are mostly **unregistered and unregulated**
- **Foreman risk**: The organizer collects all money, creating a single point of failure

### 2.2 Key Pain Points
| Pain Point | Impact |
|---|---|
| Foreman fraud/default | Members lose entire savings |
| No legal recourse | Informal nature makes recovery impossible |
| Manual record-keeping | Errors, disputes, no audit trail |
| Cash-only operations | No financial history for credit access |
| Geographic limits | Participants must trust local organizer |
| Opaque winner selection | Favoritism allegations common |

### 2.3 Opportunity
Blockchain eliminates the trust requirement. A smart contract can hold funds, select winners fairly, and distribute payouts without any human intermediary — making chit funds trustless, transparent, and globally accessible.

---

## 3. Goals & Success Metrics

### 3.1 Goals
- **G1**: Enable trustless chit fund creation and participation on Solana
- **G2**: Achieve provably fair winner selection via on-chain VRF
- **G3**: Reduce friction for non-crypto users via mobile-first UX
- **G4**: Support USDC-denominated pools for price stability
- **G5**: Build foundation for credit scoring based on on-chain participation history

### 3.2 Success Metrics (12-month targets)
| Metric | Target |
|---|---|
| Total Value Locked (TVL) | $10M |
| Active pools | 5,000 |
| Unique wallets | 100,000 |
| Default rate | < 2% |
| Smart contract uptime | 99.9% |
| Transaction success rate | > 99.5% |

---

## 4. User Personas

### Persona 1: Priya — The Pool Organizer
- **Background**: 35F, runs a neighborhood savings group in Chennai
- **Current behavior**: Manages 20-member chit fund via WhatsApp + Excel
- **Pain points**: Members distrust her handling of funds; disputes common
- **Goal**: Run a transparent, automated pool that eliminates disputes
- **Tech comfort**: WhatsApp-native, basic smartphone user

### Persona 2: Ravi — The Saver
- **Background**: 28M, migrant worker in Dubai, sends remittances home
- **Current behavior**: Participates in informal savings circles
- **Pain points**: Can't join local chit funds remotely; high remittance fees
- **Goal**: Join a savings pool from abroad, receive lump sum in home currency
- **Tech comfort**: Uses mobile banking apps, new to crypto

### Persona 3: Ananya — The DeFi Power User
- **Background**: 31F, software engineer, active in DeFi
- **Current behavior**: Yield farming, liquidity provision
- **Pain points**: Looking for yield + social coordination tools
- **Goal**: Create and participate in multiple pools; earn protocol rewards
- **Tech comfort**: Phantom wallet, comfortable with DeFi protocols

---

## 5. Product Scope

### 5.1 In Scope (V1)
- ✅ Smart contract: Pool creation, member registration, contributions, VRF winner selection, payouts
- ✅ USDC and SOL denominated pools
- ✅ Fixed contribution pools (random winner selection)
- ✅ Web dApp (React) with Phantom/Backpack wallet support
- ✅ Pool discovery and joining UI
- ✅ Contribution reminders (email via third-party)
- ✅ On-chain event history

### 5.2 Out of Scope (V1, Planned for V2)
- ❌ Auction-based chit fund mode
- ❌ Mobile native app (iOS/Android)
- ❌ Credit scoring system
- ❌ Fiat on/off ramps
- ❌ Multi-currency pools
- ❌ Governance token and DAO

---

## 6. Functional Requirements

### 6.1 Pool Lifecycle

#### FR-001: Pool Creation
- Organizer can create a pool with:
  - `name` (string, max 32 chars)
  - `contribution_amount` (u64, in lamports or USDC smallest unit)
  - `max_members` (u8, 2–100)
  - `round_duration_days` (u8, 7–90)
  - `currency` (SOL | USDC)
  - `collateral_multiplier` (u8, 1–5×)
- Pool starts in `Forming` state
- Organizer automatically becomes Member #1

#### FR-002: Member Registration
- Any wallet can join a `Forming` pool until `max_members` reached
- Member must deposit `collateral_amount = collateral_multiplier × contribution_amount`
- Member receives a `MemberRecord` PDA
- Registration closes when pool is full OR organizer calls `start_pool`

#### FR-003: Round Contribution
- During `Active` state, each member calls `contribute()` per round
- Contribution held in pool escrow PDA
- Contract emits `ContributionReceived` event
- After `round_deadline`, contribution window closes

#### FR-004: Winner Selection (VRF)
- After contribution window closes, organizer (or anyone) calls `request_winner`
- Contract requests randomness from Switchboard VRF
- VRF callback invokes `settle_round` with random bytes
- Winner selected from eligible members (not yet won a round)
- In case of tie-break, lower index wins

#### FR-005: Payout Distribution
- Contract transfers pot to winner:
  - 95% to winner wallet
  - 3% to insurance fund PDA
  - 2% to protocol treasury
- `RoundSettled` event emitted with winner pubkey and amounts

#### FR-006: Default Handling
- Member who misses contribution is marked `Defaulted`
- Collateral slashed proportionally to cover shortfall
- Pool continues if remaining members can cover pot
- If >50% default, pool enters `Emergency` state → governance intervention

#### FR-007: Pool Completion
- After `max_members` rounds, pool enters `Completed` state
- Remaining collateral returned to members
- Pool account closed; rent reclaimed

### 6.2 Frontend Requirements

#### FR-008: Pool Dashboard
- List all pools: Active, Forming, Completed
- Filter by: currency, size, contribution amount, status
- Show: TVL, members, current round, next deadline

#### FR-009: My Pools View
- Show user's active memberships
- Contribution status per round
- Countdown to next deadline
- One-click contribute button

#### FR-010: Wallet Integration
- Support Phantom, Backpack, Solflare
- Show SOL and USDC balances
- Transaction confirmation flow with clear fee display

---

## 7. Non-Functional Requirements

| ID | Requirement | Target |
|---|---|---|
| NFR-001 | Transaction latency | < 2s for confirmation |
| NFR-002 | Frontend load time | < 3s on 4G |
| NFR-003 | Smart contract test coverage | > 90% |
| NFR-004 | Audit | External audit before mainnet |
| NFR-005 | Uptime | 99.9% (excluding Solana downtime) |
| NFR-006 | Accessibility | WCAG 2.1 AA |
| NFR-007 | Mobile responsiveness | Works on 375px+ screens |

---

## 8. Technical Architecture

### 8.1 Smart Contract (Anchor/Rust)
- **Program ID**: TBD (deployed post-audit)
- **Accounts**: `ChitPool`, `MemberRecord`, `Round`, `InsuranceFund`
- **VRF**: Switchboard V2 oracle
- **Token**: SPL Token for USDC support
- **PDAs**: Deterministic seeds for all accounts

### 8.2 Frontend Stack
- **Framework**: Next.js 14 (App Router)
- **Wallet**: `@solana/wallet-adapter-react`
- **State**: Zustand
- **Styling**: Tailwind CSS + shadcn/ui
- **RPC**: Helius (primary), QuickNode (fallback)

### 8.3 Infrastructure
- **Hosting**: Vercel
- **Monitoring**: Datadog
- **Alerts**: PagerDuty
- **Analytics**: Mixpanel

---

## 9. Risk Register

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Smart contract exploit | Medium | Critical | Formal audit, bug bounty |
| VRF oracle downtime | Low | High | Fallback to blockhash (with delay) |
| Member default cascade | Medium | High | Collateral system, insurance fund |
| Solana network congestion | Medium | Medium | Retry logic, priority fees |
| Regulatory crackdown | Low | Critical | Legal review, compliance-first design |
| Low adoption | Medium | High | Partnerships with existing chit fund organizers |

---

## 10. Go-To-Market

### Phase 1 — Devnet (Month 1-2)
- Deploy to devnet, internal testing
- Recruit 50 beta users from existing chit fund communities

### Phase 2 — Mainnet Beta (Month 3-4)
- Limited mainnet launch, max pool size $10,000
- Partner with 3 chit fund organizers in Chennai/Mumbai
- Audit completion

### Phase 3 — Growth (Month 5-12)
- Remove pool size limits
- Add USDC support
- Mobile PWA launch
- Regional language support (Tamil, Hindi, Telugu)

---

## 11. Open Questions

- [ ] Should the protocol be governance-token gated?
- [ ] How to handle KYC/AML requirements in regulated jurisdictions?
- [ ] Auction mode vs. random — which is higher priority for V2?
- [ ] Should pool organizers receive a fee (replacing foreman fee)?

---

*Document Owner: Product Team | Next Review: 2025-08-01*
