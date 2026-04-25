use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ChitFundError;

#[derive(Accounts)]
pub struct SlashDefaulter<'info> {
    /// Anyone may call this after the deadline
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
    )]
    pub current_round: Account<'info, Round>,

    /// The member being slashed
    #[account(
        mut,
        constraint = defaulter.pool == pool.key() @ ChitFundError::NotAMember,
        constraint = defaulter.is_active @ ChitFundError::MemberEjected,
    )]
    pub defaulter: Account<'info, MemberRecord>,

    /// CHECK: Escrow PDA
    #[account(
        mut,
        seeds = [b"escrow", pool.key().as_ref()],
        bump = pool.escrow_bump,
    )]
    pub escrow: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<SlashDefaulter>, _member: Pubkey) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let round = &ctx.accounts.current_round;
    let defaulter = &mut ctx.accounts.defaulter;
    let clock = Clock::get()?;

    // Contribution window must be closed
    let deadline = pool
        .round_start
        .checked_add(pool.round_duration)
        .ok_or(ChitFundError::Overflow)?;
    require!(
        clock.unix_timestamp >= deadline,
        ChitFundError::ContributionWindowStillOpen
    );

    // Verify member did NOT contribute this round (bit not set)
    let member_bit = 1u128 << (defaulter.index as u128);
    require!(
        (round.contributed_bitmap & member_bit) == 0,
        ChitFundError::AlreadyContributed // member already contributed — nothing to slash
    );

    // Slash contribution_amount from collateral
    let slash_amount = pool.contribution_amount;
    defaulter.collateral_deposited = defaulter
        .collateral_deposited
        .checked_sub(slash_amount)
        .unwrap_or(0);
    defaulter.defaults = defaulter.defaults.saturating_add(1);

    // Eject member if collateral is fully depleted
    if defaulter.collateral_deposited == 0 {
        defaulter.is_active = false;
        pool.insurance_fund = pool
            .insurance_fund
            .checked_add(0)
            .ok_or(ChitFundError::Overflow)?;
    }

    emit!(MemberDefaulted {
        pool: pool.key(),
        member: defaulter.wallet,
        round: pool.current_round,
        collateral_slashed: slash_amount,
    });

    msg!(
        "Member {} slashed {} lamports | Remaining collateral: {}",
        defaulter.wallet,
        slash_amount,
        defaulter.collateral_deposited
    );

    Ok(())
}
