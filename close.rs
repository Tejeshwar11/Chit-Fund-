use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ChitFundError;

#[derive(Accounts)]
pub struct ClosePool<'info> {
    #[account(mut)]
    pub organizer: Signer<'info>,

    #[account(
        mut,
        constraint = pool.organizer == organizer.key() @ ChitFundError::UnauthorizedOrganizer,
        constraint = pool.status == PoolStatus::Completed @ ChitFundError::PoolNotActive,
        close = organizer,
    )]
    pub pool: Account<'info, ChitPool>,

    /// CHECK: Escrow PDA — remaining balance returned to organizer
    #[account(
        mut,
        seeds = [b"escrow", pool.key().as_ref()],
        bump = pool.escrow_bump,
    )]
    pub escrow: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<ClosePool>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let clock = Clock::get()?;

    // Transfer any remaining escrow lamports (insurance fund) to organizer
    let escrow_balance = ctx.accounts.escrow.lamports();
    if escrow_balance > 0 {
        let pool_key = pool.key();
        let escrow_seeds: &[&[u8]] = &[b"escrow", pool_key.as_ref(), &[pool.escrow_bump]];
        anchor_lang::solana_program::program::invoke_signed(
            &anchor_lang::solana_program::system_instruction::transfer(
                ctx.accounts.escrow.key,
                ctx.accounts.organizer.key,
                escrow_balance,
            ),
            &[
                ctx.accounts.escrow.to_account_info(),
                ctx.accounts.organizer.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
            &[escrow_seeds],
        )?;
    }

    emit!(PoolCompleted {
        pool: pool.key(),
        total_rounds: pool.max_members,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Pool closed | Total rounds: {} | Remaining escrow returned: {} lamports",
        pool.max_members,
        escrow_balance,
    );

    Ok(())
}
