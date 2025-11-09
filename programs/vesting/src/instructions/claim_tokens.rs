use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::{EmployeeAccount, VestingAccount};

#[derive(Accounts)]
#[instruction(company_name:String)]
pub struct ClaimTokens<'info> {
    #[account(mut)]
    pub employee: Signer<'info>,
    #[account(seeds=[b"vesting_account", company_name.as_bytes()],bump = vesting_account.vesting_acc_bump)]
    pub vesting_account: Account<'info, VestingAccount>,

    #[account(mut,
        seeds=[b"employee_account", employee.key().as_ref(), vesting_account.key().as_ref()],
        bump = employee_account.bump,
        has_one = employee,
        has_one = vesting_account

    )]
    pub employee_account: Account<'info, EmployeeAccount>,

    #[account(mut)]
    pub treasury_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(init_if_needed,payer = employee, associated_token::mint = mint, associated_token::authority = employee, associated_token::token_program = token_program)]
    pub employee_token_acc: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
