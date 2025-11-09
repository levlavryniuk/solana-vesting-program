use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("The time to collect has not passed yet")]
    ClaimNotAvailableYet,

    #[msg("Invalid vesting period")]
    InvalidVestingPeriod,

    #[msg("Integer overflow")]
    CalculationOverflow,

    #[msg("Nothing to claim")]
    NothingToClaim,
}
