use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::*;
use crate::errors::ChitFundError;

#[derive(Accounts)]
pub struct JoinPool<'info> {
    #[account(mut)]
    pub member_wallet: Signer<'info>,

    #[account(
        mut,
        constraint = pool.status == PoolStatus::Forming @ ChitFundError::PoolNotForming,
        constraint = pool.member_count < pool.max_members @ ChitFundError::PoolFull,
    )]
    pub pool: Account<'info, ChitPool>,

    #[account(
        init,
        payer = member_wallet,
        space = MemberRecord::LEN,
        seeds = [b"member", pool.key().as_ref(), member_wallet.key().as_ref()],
        bump
    )]
    pub member_record: Account<'info, MemberRecord>,

    /// CHECK: Pure lamport escrow PDA
    #[account(
        mut,
        seeds = [b"escrow", pool.key().as_ref()],
        bump = pool.escrow_bump,
    )]
    pub escrow: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<JoinPool>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let member = &mut ctx.accounts.member_record;

    // Calculate required collateral
    let collateral = (pool.contribution_amount as u128)
        .checked_mul(pool.collateral_multiplier as u128)
        .ok_or(ChitFundError::Overflow)? as u64;

    // Transfer collateral from member wallet to escrow
    let cpi_accounts = system_program::Transfer {
        from: ctx.accounts.member_wallet.to_account_info(),
        to: ctx.accounts.escrow.to_account_info(),
    };
    system_program::transfer(
        CpiContext::new(ctx.accounts.system_program.to_account_info(), cpi_accounts),
        collateral,
    )?;

    // Initialize member record
    member.pool = pool.key();
    member.wallet = ctx.accounts.member_wallet.key();
    member.index = pool.member_count;
    member.collateral_deposited = collateral;
    member.has_won = false;
    member.won_round = u8::MAX;
    member.contributions_made = 0;
    member.defaults = 0;
    member.is_active = true;
    member.bump = ctx.bumps.member_record;

    // Increment pool member count
    pool.member_count = pool
        .member_count
        .checked_add(1)
        .ok_or(ChitFundError::Overflow)?;

    emit!(MemberJoined {
        pool: pool.key(),
        member: ctx.accounts.member_wallet.key(),
        index: member.index,
        collateral,
    });

    msg!(
        "Member joined: {} | Index: {} | Collateral: {} lamports",
        ctx.accounts.member_wallet.key(),
        member.index,
        collateral
    );

    Ok(())
}
