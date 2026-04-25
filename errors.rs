use anchor_lang::prelude::*;

#[error_code]
pub enum ChitFundError {
    // ── Pool lifecycle ─────────────────────────────────────────────────────
    #[msg("Pool is not in the Forming state")]
    PoolNotForming,

    #[msg("Pool is not in the Active state")]
    PoolNotActive,

    #[msg("Pool is already full — max members reached")]
    PoolFull,

    #[msg("Pool has not yet started")]
    PoolNotStarted,

    #[msg("Pool is already completed")]
    PoolAlreadyCompleted,

    #[msg("Only the pool organizer can perform this action")]
    UnauthorizedOrganizer,

    // ── Member ─────────────────────────────────────────────────────────────
    #[msg("Member is already registered in this pool")]
    AlreadyMember,

    #[msg("Member is not registered in this pool")]
    NotAMember,

    #[msg("Member has been ejected due to defaults")]
    MemberEjected,

    #[msg("Insufficient collateral — deposit the required amount")]
    InsufficientCollateral,

    // ── Contribution ───────────────────────────────────────────────────────
    #[msg("Member has already contributed this round")]
    AlreadyContributed,

    #[msg("Contribution window is closed for this round")]
    ContributionWindowClosed,

    #[msg("Contribution window has not yet closed")]
    ContributionWindowStillOpen,

    #[msg("Contribution amount does not match required amount")]
    WrongContributionAmount,

    // ── VRF / Winner ───────────────────────────────────────────────────────
    #[msg("VRF request is already pending for this round")]
    VrfAlreadyRequested,

    #[msg("VRF result has not arrived yet")]
    VrfNotReady,

    #[msg("Round is already settled")]
    RoundAlreadySettled,

    #[msg("No eligible members for winner selection")]
    NoEligibleMembers,

    // ── Math ───────────────────────────────────────────────────────────────
    #[msg("Arithmetic overflow")]
    Overflow,

    #[msg("Arithmetic underflow")]
    Underflow,

    // ── Emergency ──────────────────────────────────────────────────────────
    #[msg("Pool is in emergency state")]
    PoolInEmergency,

    #[msg("Payout transfer failed")]
    PayoutFailed,
}
