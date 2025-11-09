use anchor_lang::prelude::*;
use anchor_spl::token_interface::{TokenAccount, TokenInterface};

use crate::{EmployeeAccount, VestingAccount, DISCRIMINANT};

#[derive(Accounts)]
#[instruction(company_name:String)]
pub struct CreateEmployeeAccount<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        seeds=[b"vesting_account", company_name.as_bytes()],
        bump = vesting_account.vesting_acc_bump,
        has_one = owner,
        has_one = treasury,has_one= mint
    )]
    pub vesting_account: Account<'info, VestingAccount>,

    pub mint: InterfaceAccount<'info, anchor_spl::token_interface::Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program, token::authority=vesting_account)]
    pub treasury: InterfaceAccount<'info, TokenAccount>,

    pub employee: SystemAccount<'info>,

    #[account(
        init,
        payer = owner,
        space = DISCRIMINANT + EmployeeAccount::INIT_SPACE,
        seeds = [b"employee_account",employee.key().as_ref(), vesting_account.key().as_ref()]
        ,bump,
    )]
    pub employee_account: Account<'info, EmployeeAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
}
