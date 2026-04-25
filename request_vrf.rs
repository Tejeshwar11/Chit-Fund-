use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ChitFundError;

#[derive(Accounts)]
pub struct RequestWinner<'info> {
    /// Anyone can call this after the contribution deadline
    pub caller: Signer<'info>,

    #[account(
        mut,
        constraint = pool.status == PoolStatus::Active @ ChitFundError::PoolNotActive,
    )]
    pub pool: Account<'info, ChitPool>,

    #[account(
        mut,
        seeds = [b"round", pool.key().as_ref(), &[pool.current_round]],
        bump = current_round.bump,
        constraint = !current_round.is_settled @ ChitFundError::RoundAlreadySettled,
        constraint = current_round.vrf_account.is_none() @ ChitFundError::VrfAlreadyRequested,
    )]
    pub current_round: Account<'info, Round>,
}

pub fn handler(ctx: Context<RequestWinner>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let round = &mut ctx.accounts.current_round;
    let clock = Clock::get()?;

    // Contribution window must be closed before requesting winner
    let deadline = pool
        .round_start
        .checked_add(pool.round_duration)
        .ok_or(ChitFundError::Overflow)?;
    require!(
        clock.unix_timestamp >= deadline,
        ChitFundError::ContributionWindowStillOpen
    );

    // Mark that a VRF request has been initiated (placeholder pubkey)
    // In production this would CPI into Switchboard V2
    round.vrf_account = Some(ctx.accounts.caller.key());

    msg!(
        "VRF winner request submitted for round {}",
        pool.current_round
    );

    Ok(())
}
