use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct VestingAccount {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub treasury_bump: u8,
    pub vesting_acc_bump: u8,
    pub treasury: Pubkey,
    #[max_len(32)]
    pub company_name: String,
}
#[account]
#[derive(InitSpace)]
pub struct EmployeeAccount {
    pub employee: Pubkey,
    pub vested_tokens: u64,
    pub withdrawn_tokens: u64,
    pub start_time: i64,
    pub bump: u8,
    pub end_time: i64,
    pub cliff_time: i64,
    pub vesting_account: Pubkey,
}
