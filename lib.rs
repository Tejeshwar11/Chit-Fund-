use anchor_lang::prelude::*;

pub mod errors;
pub mod state;

// ── Instruction modules (flat layout) ─────────────────────────────────────────
pub mod initialize;
pub mod join;
pub mod start;
pub mod contribute;
pub mod request_vrf;
pub mod settle_round;
pub mod slash;
pub mod close;

use initialize::{InitializePool, InitializePoolParams};
use join::JoinPool;
use start::StartPool;
use contribute::Contribute;
use request_vrf::RequestWinner;
use settle_round::SettleRound;
use slash::SlashDefaulter;
use close::ClosePool;

declare_id!("11111111111111111111111111111112");

#[program]
pub mod chitfund {
    use super::*;

    /// Initialize a new chit fund pool
    pub fn initialize_pool(
        ctx: Context<InitializePool>,
        params: InitializePoolParams,
    ) -> Result<()> {
        initialize::handler(ctx, params)
    }

    /// Join an existing pool by depositing collateral
    pub fn join_pool(ctx: Context<JoinPool>) -> Result<()> {
        join::handler(ctx)
    }

    /// Start the pool once all members have joined
    pub fn start_pool(ctx: Context<StartPool>) -> Result<()> {
        start::handler(ctx)
    }

    /// Contribute to the current round's pot
    pub fn contribute(ctx: Context<Contribute>) -> Result<()> {
        contribute::handler(ctx)
    }

    /// Request VRF randomness to select this round's winner
    pub fn request_winner(ctx: Context<RequestWinner>) -> Result<()> {
        request_vrf::handler(ctx)
    }

    /// VRF callback — called by Switchboard oracle with random bytes
    pub fn settle_round(
        ctx: Context<SettleRound>,
        result: [u8; 32],
    ) -> Result<()> {
        settle_round::handler(ctx, result)
    }

    /// Slash a defaulter's collateral after contribution deadline
    pub fn slash_defaulter(ctx: Context<SlashDefaulter>, member: Pubkey) -> Result<()> {
        slash::handler(ctx, member)
    }

    /// Close a completed pool and return collateral to members
    pub fn close_pool(ctx: Context<ClosePool>) -> Result<()> {
        close::handler(ctx)
    }
}
