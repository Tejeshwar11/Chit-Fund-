# System Architecture

## Overview

ChitChain is a three-layer system:

```
┌─────────────────────────────────────────────────────────────┐
│                        Frontend (Next.js)                    │
│           Wallet Adapter · React · Zustand State             │
└───────────────────────────┬─────────────────────────────────┘
                            │ RPC (Helius)
┌───────────────────────────▼─────────────────────────────────┐
│                    Solana Blockchain                          │
│                                                               │
│  ┌──────────────┐  ┌───────────────┐  ┌──────────────────┐  │
│  │  ChitFund    │  │  Switchboard  │  │   SPL Token      │  │
│  │  Program     │◄─┤  VRF Oracle   │  │   (USDC)         │  │
│  │  (Anchor)    │  │               │  │                  │  │
│  └──────┬───────┘  └───────────────┘  └──────────────────┘  │
│         │                                                     │
│  ┌──────▼───────────────────────────────────────────────┐   │
│  │                  PDAs (Program Accounts)              │   │
│  │  ChitPool · MemberRecord · Round · Escrow             │   │
│  └──────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

## Account Model

### ChitPool PDA
Seeds: `["chit_pool", organizer_pubkey, pool_name]`
- Master state account
- Holds: configuration, current round, status, insurance fund reference

### Escrow PDA  
Seeds: `["escrow", pool_pubkey]`
- Pure lamport account (no data)
- Holds: all collateral + current round contributions
- Only signable by the program via PDA seeds

### MemberRecord PDA
Seeds: `["member", pool_pubkey, member_wallet]`
- One per member per pool
- Holds: contribution history, collateral balance, win status

### Round PDA
Seeds: `["round", pool_pubkey, round_index (1 byte)]`
- One per round
- Holds: bitmap of contributors, pot size, VRF account, winner

## Instruction Flow

```
initialize_pool ──► join_pool (×N) ──► start_pool
                                            │
                          ┌─────────────────▼──────────────────┐
                          │           Round Loop                 │
                          │                                      │
                          │  contribute() × all_members          │
                          │         │                            │
                          │  [deadline passes]                   │
                          │         │                            │
                          │  request_winner() ──► VRF Request    │
                          │         │              │             │
                          │         ◄──────────────┘             │
                          │  settle_round(vrf_bytes)             │
                          │    → payout winner                   │
                          │    → advance round                   │
                          └──────────────────┬───────────────────┘
                                             │ (after N rounds)
                                        close_pool()
```

## VRF Integration (Switchboard V2)

1. After contribution deadline, anyone calls `request_winner`
2. Program creates a VRF request account via CPI to Switchboard
3. Switchboard oracle processes the request and generates randomness
4. Oracle calls `settle_round` as a callback with 32 random bytes
5. Program uses bytes to deterministically select winner from eligible members

## Security Model

### Collateral System
- Members deposit `collateral_multiplier × contribution_amount` on join
- Collateral covers defaults: missing a round slashes `contribution_amount` from collateral
- Fully defaulted member is ejected; their collateral goes to insurance fund

### Insurance Fund
- Receives 3% of every pot
- Used to cover shortfalls when slashed collateral is insufficient
- Remainder returned pro-rata to members at pool close

### Access Control
- `start_pool`: organizer only
- `close_pool`: organizer only (after completion)
- `slash_defaulter`: anyone (permissionless, after deadline)
- `request_winner`: anyone (permissionless, after deadline)
- `settle_round`: Switchboard VRF callback only

### PDA Signing
All fund movements use PDA signing (program-derived authority), ensuring only the program can move funds from the escrow.
