use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ChitFundError;

#[derive(Accounts)]
pub struct StartPool<'info> {
    #[account(
        constraint = organizer.key() == pool.organizer @ ChitFundError::UnauthorizedOrganizer
    )]
    pub organizer: Signer<'info>,

    #[account(
        mut,
        constraint = pool.status == PoolStatus::Forming @ ChitFundError::PoolNotForming,
        constraint = pool.member_count == pool.max_members @ ChitFundError::PoolNotStarted,
    )]
    pub pool: Account<'info, ChitPool>,

    /// First round PDA (round index 0)
    #[account(
        init,
        payer = organizer,
        space = Round::LEN,
        seeds = [b"round", pool.key().as_ref(), &[0u8]],
        bump
    )]
    pub first_round: Account<'info, Round>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<StartPool>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let round = &mut ctx.accounts.first_round;
    let clock = Clock::get()?;

    // Activate pool
    pool.status = PoolStatus::Active;
    pool.current_round = 0;
    pool.round_start = clock.unix_timestamp;

    // Initialize round 0
    round.pool = pool.key();
    round.index = 0;
    round.pot_accumulated = 0;
    round.pot_expected = (pool.contribution_amount as u128)
        .checked_mul(pool.member_count as u128)
        .ok_or(ChitFundError::Overflow)? as u64;
    round.contributed_bitmap = 0;
    round.winner = None;
    round.vrf_account = None;
    round.settled_at = None;
    round.is_settled = false;
    round.bump = ctx.bumps.first_round;

    msg!(
        "Pool started: {} members | Round 0 open | Pot expected: {} lamports",
        pool.member_count,
        round.pot_expected
    );

    Ok(())
}
