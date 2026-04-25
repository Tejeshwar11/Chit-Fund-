use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::*;
use crate::errors::ChitFundError;

#[derive(Accounts)]
pub struct Contribute<'info> {
    #[account(mut)]
    pub member_wallet: Signer<'info>,

    #[account(
        mut,
        constraint = pool.status == PoolStatus::Active @ ChitFundError::PoolNotActive,
    )]
    pub pool: Account<'info, ChitPool>,

    #[account(
        mut,
        seeds = [b"member", pool.key().as_ref(), member_wallet.key().as_ref()],
        bump = member_record.bump,
        constraint = member_record.pool == pool.key() @ ChitFundError::NotAMember,
        constraint = member_record.is_active @ ChitFundError::MemberEjected,
    )]
    pub member_record: Account<'info, MemberRecord>,

    #[account(
        mut,
        seeds = [b"round", pool.key().as_ref(), &[pool.current_round]],
        bump = current_round.bump,
        constraint = !current_round.is_settled @ ChitFundError::RoundAlreadySettled,
    )]
    pub current_round: Account<'info, Round>,

    /// CHECK: Escrow PDA
    #[account(
        mut,
        seeds = [b"escrow", pool.key().as_ref()],
        bump = pool.escrow_bump,
    )]
    pub escrow: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Contribute>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let member = &mut ctx.accounts.member_record;
    let round = &mut ctx.accounts.current_round;
    let clock = Clock::get()?;

    // Check contribution window is still open
    let deadline = pool
        .round_start
        .checked_add(pool.round_duration)
        .ok_or(ChitFundError::Overflow)?;
    require!(
        clock.unix_timestamp < deadline,
        ChitFundError::ContributionWindowClosed
    );

    // Check not already contributed (bitmap check)
    let member_bit = 1u128 << (member.index as u128);
    require!(
        (round.contributed_bitmap & member_bit) == 0,
        ChitFundError::AlreadyContributed
    );

    let contribution = pool.contribution_amount;

    // Transfer SOL to escrow
    let cpi_accounts = system_program::Transfer {
        from: ctx.accounts.member_wallet.to_account_info(),
        to: ctx.accounts.escrow.to_account_info(),
    };
    system_program::transfer(
        CpiContext::new(ctx.accounts.system_program.to_account_info(), cpi_accounts),
        contribution,
    )?;

    // Update round state
    round.contributed_bitmap |= member_bit;
    round.pot_accumulated = round
        .pot_accumulated
        .checked_add(contribution)
        .ok_or(ChitFundError::Overflow)?;

    // Update member state
    member.contributions_made = member
        .contributions_made
        .checked_add(1)
        .ok_or(ChitFundError::Overflow)?;

    emit!(ContributionReceived {
        pool: pool.key(),
        member: ctx.accounts.member_wallet.key(),
        round: pool.current_round,
        amount: contribution,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Contribution received: {} lamports | Round {} | Pot: {}/{}",
        contribution,
        pool.current_round,
        round.pot_accumulated,
        round.pot_expected
    );

    Ok(())
}
