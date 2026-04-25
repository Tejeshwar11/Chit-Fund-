use anchor_lang::prelude::*;

// ─── Pool Status ────────────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum PoolStatus {
    Forming,    // Waiting for members to join
    Active,     // Rounds in progress
    Emergency,  // >50% default — governance intervention
    Completed,  // All rounds done
}

impl Default for PoolStatus {
    fn default() -> Self {
        PoolStatus::Forming
    }
}

// ─── Currency ────────────────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum Currency {
    Sol,
    Usdc,
}

impl Default for Currency {
    fn default() -> Self {
        Currency::Sol
    }
}

// ─── ChitPool Account ────────────────────────────────────────────────────────

/// Master account for a chit fund pool.
/// PDA seeds: [b"chit_pool", organizer.key().as_ref(), pool_name.as_bytes()]
#[account]
#[derive(Default)]
pub struct ChitPool {
    /// Pool organizer / creator
    pub organizer: Pubkey,          // 32

    /// Human-readable name (max 32 chars)
    pub name: [u8; 32],             // 32

    /// Amount each member contributes per round (in lamports or USDC smallest unit)
    pub contribution_amount: u64,   // 8

    /// Total number of members allowed (= number of rounds)
    pub max_members: u8,            // 1

    /// Current number of registered members
    pub member_count: u8,           // 1

    /// Duration of each contribution window (in seconds)
    pub round_duration: i64,        // 8

    /// Collateral multiplier (e.g., 2 = 2× contribution required as collateral)
    pub collateral_multiplier: u8,  // 1

    /// SOL or USDC
    pub currency: Currency,         // 1 (enum)

    /// Current round index (0-based)
    pub current_round: u8,          // 1

    /// Timestamp when the current round's contribution window opened
    pub round_start: i64,           // 8

    /// Pool lifecycle status
    pub status: PoolStatus,         // 1 (enum)

    /// Accumulated insurance fund balance (lamports)
    pub insurance_fund: u64,        // 8

    /// Protocol fee basis points (default: 200 = 2%)
    pub protocol_fee_bps: u16,      // 2

    /// Bump seed for PDA
    pub bump: u8,                   // 1

    /// Escrow PDA bump
    pub escrow_bump: u8,            // 1

    // Total: 32+32+8+1+1+8+1+1+1+8+1+8+2+1+1 = 106 bytes + discriminator (8) = 114
}

impl ChitPool {
    pub const LEN: usize = 8 + 106 + 32; // extra padding
}

// ─── MemberRecord Account ─────────────────────────────────────────────────────

/// Per-member state within a pool.
/// PDA seeds: [b"member", pool.key().as_ref(), member_wallet.key().as_ref()]
#[account]
#[derive(Default)]
pub struct MemberRecord {
    /// Pool this record belongs to
    pub pool: Pubkey,               // 32

    /// Member's wallet
    pub wallet: Pubkey,             // 32

    /// Order of joining (0-indexed)
    pub index: u8,                  // 1

    /// Collateral deposited (lamports)
    pub collateral_deposited: u64,  // 8

    /// Has this member already won a round?
    pub has_won: bool,              // 1

    /// Round in which member won (255 = not yet won)
    pub won_round: u8,              // 1

    /// Number of rounds this member has successfully contributed
    pub contributions_made: u8,     // 1

    /// Number of rounds defaulted
    pub defaults: u8,               // 1

    /// Is member still active (not ejected)
    pub is_active: bool,            // 1

    /// Bump seed
    pub bump: u8,                   // 1

    // Total: 79 bytes + 8 discriminator = 87
}

impl MemberRecord {
    pub const LEN: usize = 8 + 79 + 16; // padding
}

// ─── Round Account ────────────────────────────────────────────────────────────

/// State for a single round within a pool.
/// PDA seeds: [b"round", pool.key().as_ref(), &[round_index]]
#[account]
#[derive(Default)]
pub struct Round {
    /// Pool this round belongs to
    pub pool: Pubkey,               // 32

    /// Round number (0-indexed)
    pub index: u8,                  // 1

    /// Pot accumulated so far (lamports)
    pub pot_accumulated: u64,       // 8

    /// Total expected pot (contribution × members)
    pub pot_expected: u64,          // 8

    /// Bitmap of members who have contributed (up to 128 members)
    pub contributed_bitmap: u128,   // 16

    /// Winner pubkey (set after VRF settlement)
    pub winner: Option<Pubkey>,     // 33

    /// VRF request account (Switchboard)
    pub vrf_account: Option<Pubkey>, // 33

    /// Timestamp when round was settled
    pub settled_at: Option<i64>,   // 9

    /// Is the round fully settled?
    pub is_settled: bool,           // 1

    /// Bump seed
    pub bump: u8,                   // 1

    // Total: ~142 bytes + 8 discriminator
}

impl Round {
    pub const LEN: usize = 8 + 142 + 16; // padding
}

// ─── Events ──────────────────────────────────────────────────────────────────

#[event]
pub struct PoolCreated {
    pub pool: Pubkey,
    pub organizer: Pubkey,
    pub contribution_amount: u64,
    pub max_members: u8,
    pub currency: Currency,
}

#[event]
pub struct MemberJoined {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub index: u8,
    pub collateral: u64,
}

#[event]
pub struct ContributionReceived {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub round: u8,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct RoundSettled {
    pub pool: Pubkey,
    pub round: u8,
    pub winner: Pubkey,
    pub payout: u64,
    pub protocol_fee: u64,
    pub insurance_contribution: u64,
    pub timestamp: i64,
}

#[event]
pub struct MemberDefaulted {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub round: u8,
    pub collateral_slashed: u64,
}

#[event]
pub struct PoolCompleted {
    pub pool: Pubkey,
    pub total_rounds: u8,
    pub timestamp: i64,
}
