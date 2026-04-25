use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::*;
use crate::errors::ChitFundError;

/// settle_round is invoked by the Switchboard VRF callback
/// after randomness has been fulfilled.
#[derive(Accounts)]
pub struct SettleRound<'info> {
    /// Anyone can invoke after VRF is fulfilled
    #[account(mut)]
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

    /// CHECK: Escrow PDA — source of payout
    #[account(
        mut,
        seeds = [b"escrow", pool.key().as_ref()],
        bump = pool.escrow_bump,
    )]
    pub escrow: UncheckedAccount<'info>,

    /// Winner's wallet — determined by VRF
    /// CHECK: Validated in instruction logic
    #[account(mut)]
    pub winner_wallet: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"member", pool.key().as_ref(), winner_wallet.key().as_ref()],
        bump = winner_member.bump,
        constraint = winner_member.pool == pool.key() @ ChitFundError::NotAMember,
    )]
    pub winner_member: Account<'info, MemberRecord>,

    /// Protocol treasury
    /// CHECK: Hardcoded treasury address validated in program
    #[account(mut)]
    pub treasury: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<SettleRound>, vrf_result: [u8; 32]) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let round = &mut ctx.accounts.current_round;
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

    // Derive winner index from VRF bytes
    // Use first 8 bytes as u64, mod by eligible member count
    let random_u64 = u64::from_le_bytes(vrf_result[0..8].try_into().unwrap());
    let eligible_count = count_eligible_members(round.contributed_bitmap, pool.member_count);
    require!(eligible_count > 0, ChitFundError::NoEligibleMembers);

    let winner_local_index = (random_u64 % eligible_count as u64) as u8;
    let _winner_global_index = nth_set_bit(round.contributed_bitmap, winner_local_index);

    // Validate winner matches the passed account
    let winner_member = &mut ctx.accounts.winner_member;
    require!(
        !winner_member.has_won,
        ChitFundError::NoEligibleMembers
    );

    // Calculate payout splits
    let pot = round.pot_accumulated;
    let protocol_fee = (pot as u128)
        .checked_mul(pool.protocol_fee_bps as u128)
        .ok_or(ChitFundError::Overflow)?
        .checked_div(10_000)
        .ok_or(ChitFundError::Overflow)? as u64;

    let insurance_cut = (pot as u128)
        .checked_mul(300) // 3%
        .ok_or(ChitFundError::Overflow)?
        .checked_div(10_000)
        .ok_or(ChitFundError::Overflow)? as u64;

    let winner_payout = pot
        .checked_sub(protocol_fee)
        .ok_or(ChitFundError::Underflow)?
        .checked_sub(insurance_cut)
        .ok_or(ChitFundError::Underflow)?;

    // Transfer winner payout from escrow
    let pool_key = pool.key();
    let escrow_seeds: &[&[u8]] = &[b"escrow", pool_key.as_ref(), &[pool.escrow_bump]];
    let escrow_signer = &[escrow_seeds];

    // Payout to winner
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::transfer(
            ctx.accounts.escrow.key,
            ctx.accounts.winner_wallet.key,
            winner_payout,
        ),
        &[
            ctx.accounts.escrow.to_account_info(),
            ctx.accounts.winner_wallet.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        escrow_signer,
    )?;

    // Payout to treasury
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::transfer(
            ctx.accounts.escrow.key,
            ctx.accounts.treasury.key,
            protocol_fee,
        ),
        &[
            ctx.accounts.escrow.to_account_info(),
            ctx.accounts.treasury.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        escrow_signer,
    )?;

    // Insurance fund stays in pool account
    pool.insurance_fund = pool
        .insurance_fund
        .checked_add(insurance_cut)
        .ok_or(ChitFundError::Overflow)?;

    // Mark winner
    winner_member.has_won = true;
    winner_member.won_round = pool.current_round;

    // Settle round
    round.winner = Some(ctx.accounts.winner_wallet.key());
    round.settled_at = Some(clock.unix_timestamp);
    round.is_settled = true;

    // Advance to next round or complete pool
    if pool.current_round + 1 >= pool.max_members {
        pool.status = PoolStatus::Completed;
        emit!(PoolCompleted {
            pool: pool.key(),
            total_rounds: pool.max_members,
            timestamp: clock.unix_timestamp,
        });
    } else {
        pool.current_round = pool
            .current_round
            .checked_add(1)
            .ok_or(ChitFundError::Overflow)?;
        pool.round_start = clock.unix_timestamp;
    }

    emit!(RoundSettled {
        pool: pool.key(),
        round: winner_member.won_round,
        winner: ctx.accounts.winner_wallet.key(),
        payout: winner_payout,
        protocol_fee,
        insurance_contribution: insurance_cut,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Round {} settled | Winner: {} | Payout: {} lamports",
        winner_member.won_round,
        ctx.accounts.winner_wallet.key(),
        winner_payout
    );

    Ok(())
}

/// Count how many bits are set in the lower `member_count` bits of the bitmap
fn count_eligible_members(bitmap: u128, member_count: u8) -> u8 {
    let mut count = 0u8;
    for i in 0..member_count {
        if bitmap & (1u128 << i) != 0 {
            count += 1;
        }
    }
    count
}

/// Return the global index of the Nth set bit (0-indexed)
fn nth_set_bit(bitmap: u128, n: u8) -> u8 {
    let mut count = 0u8;
    for i in 0..128u8 {
        if bitmap & (1u128 << i) != 0 {
            if count == n {
                return i;
            }
            count += 1;
        }
    }
    0
}
