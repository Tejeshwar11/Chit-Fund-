use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ChitFundError;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializePoolParams {
    pub name: String,               // Pool name (max 32 chars)
    pub contribution_amount: u64,   // Per-round contribution in lamports
    pub max_members: u8,            // Number of members (= number of rounds)
    pub round_duration: i64,        // Seconds per round (e.g., 2592000 = 30 days)
    pub collateral_multiplier: u8,  // Collateral = multiplier × contribution
    pub currency: Currency,         // SOL or USDC
    pub protocol_fee_bps: u16,      // Protocol fee (default 200 = 2%)
}

#[derive(Accounts)]
#[instruction(params: InitializePoolParams)]
pub struct InitializePool<'info> {
    #[account(mut)]
    pub organizer: Signer<'info>,

    /// Pool state PDA
    #[account(
        init,
        payer = organizer,
        space = ChitPool::LEN,
        seeds = [
            b"chit_pool",
            organizer.key().as_ref(),
            params.name.as_bytes(),
        ],
        bump
    )]
    pub pool: Account<'info, ChitPool>,

    /// Escrow PDA that holds member contributions
    /// CHECK: This is a pure lamport escrow; no data needed
    #[account(
        mut,
        seeds = [b"escrow", pool.key().as_ref()],
        bump
    )]
    pub escrow: UncheckedAccount<'info>,

    /// Organizer's member record (auto-registered)
    #[account(
        init,
        payer = organizer,
        space = MemberRecord::LEN,
        seeds = [
            b"member",
            pool.key().as_ref(),
            organizer.key().as_ref(),
        ],
        bump
    )]
    pub organizer_member: Account<'info, MemberRecord>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializePool>,
    params: InitializePoolParams,
) -> Result<()> {
    require!(
        params.name.len() <= 32,
        ChitFundError::Overflow
    );
    require!(
        params.max_members >= 2 && params.max_members <= 100,
        ChitFundError::PoolFull
    );
    require!(
        params.contribution_amount > 0,
        ChitFundError::WrongContributionAmount
    );
    require!(
        params.collateral_multiplier >= 1 && params.collateral_multiplier <= 5,
        ChitFundError::InsufficientCollateral
    );

    let pool = &mut ctx.accounts.pool;
    let bump = ctx.bumps.pool;
    let escrow_bump = ctx.bumps.escrow;

    // Pack name into fixed array
    let mut name_bytes = [0u8; 32];
    let src = params.name.as_bytes();
    name_bytes[..src.len()].copy_from_slice(src);

    pool.organizer = ctx.accounts.organizer.key();
    pool.name = name_bytes;
    pool.contribution_amount = params.contribution_amount;
    pool.max_members = params.max_members;
    pool.member_count = 1; // Organizer is member #0
    pool.round_duration = params.round_duration;
    pool.collateral_multiplier = params.collateral_multiplier;
    pool.currency = params.currency.clone();
    pool.current_round = 0;
    pool.round_start = 0; // Set when pool starts
    pool.status = PoolStatus::Forming;
    pool.insurance_fund = 0;
    pool.protocol_fee_bps = params.protocol_fee_bps;
    pool.bump = bump;
    pool.escrow_bump = escrow_bump;

    // Register organizer as member #0 (no collateral in Forming state yet)
    let member = &mut ctx.accounts.organizer_member;
    member.pool = pool.key();
    member.wallet = ctx.accounts.organizer.key();
    member.index = 0;
    member.collateral_deposited = 0; // Will be collected on start
    member.has_won = false;
    member.won_round = u8::MAX;
    member.contributions_made = 0;
    member.defaults = 0;
    member.is_active = true;
    member.bump = ctx.bumps.organizer_member;

    emit!(PoolCreated {
        pool: pool.key(),
        organizer: ctx.accounts.organizer.key(),
        contribution_amount: params.contribution_amount,
        max_members: params.max_members,
        currency: params.currency,
    });

    msg!(
        "ChitPool created: {} | {} members | {} lamports/round",
        String::from_utf8_lossy(&name_bytes),
        params.max_members,
        params.contribution_amount
    );

    Ok(())
}
