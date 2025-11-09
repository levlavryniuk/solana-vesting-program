use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::{VestingAccount, DISCRIMINANT};

#[derive(Accounts)]
#[instruction(company_name:String)]
pub struct CreateVestingAccount<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(init,payer =signer ,space = DISCRIMINANT + VestingAccount::INIT_SPACE, seeds = [b"vesting_account", company_name.as_bytes()],bump)]
    pub vesting_account: Account<'info, VestingAccount>,

    pub system_program: Program<'info, System>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(init, payer = signer, token::mint = mint, token::token_program = token_program, token::authority = vesting_account,
    seeds=[b"treasury", company_name.as_bytes()],bump)
]
    pub treasury_token_acc: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
