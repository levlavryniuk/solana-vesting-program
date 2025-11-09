pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("4v6e1khyeyu3THo5RCuB4aktxixASckUg3mdgJWqf5iJ");

#[program]
pub mod vesting {

    use anchor_spl::{token_2022::TransferChecked, token_interface};

    use crate::error::ErrorCode;

    use super::*;
    pub fn create_vesting_account(
        ctx: Context<CreateVestingAccount>,
        company_name: String,
    ) -> Result<()> {
        let va = &mut ctx.accounts.vesting_account;

        va.set_inner(VestingAccount {
            owner: ctx.accounts.signer.key(),
            mint: ctx.accounts.mint.key(),
            treasury_bump: ctx.bumps.treasury_token_acc,
            vesting_acc_bump: ctx.bumps.vesting_account,
            treasury: ctx.accounts.treasury_token_acc.key(),
            company_name,
        });
        Ok(())
    }

    pub fn create_employee_account(
        ctx: Context<CreateEmployeeAccount>,
        _company_name: String,
        start_time: i64,
        end_time: i64,
        cliff_time: i64,
        vested_tokens: u64,
    ) -> Result<()> {
        let e = &mut ctx.accounts.employee_account;

        let total_vestion_time = end_time.saturating_sub(start_time);
        if total_vestion_time == 0 {
            return Err(ErrorCode::InvalidVestingPeriod.into());
        }
        e.set_inner(EmployeeAccount {
            employee: ctx.accounts.employee.key(),
            vested_tokens,
            withdrawn_tokens: 0,
            start_time,
            end_time,
            bump: ctx.bumps.employee_account,
            cliff_time,
            vesting_account: ctx.accounts.vesting_account.key(),
        });
        Ok(())
    }
    pub fn claim_tokens(ctx: Context<ClaimTokens>, _company_name: String) -> Result<()> {
        let e = &mut ctx.accounts.employee_account;

        let now = Clock::get()?.unix_timestamp;
        if now < e.cliff_time {
            return Err(ErrorCode::ClaimNotAvailableYet.into());
        }

        let time_since_start = now.saturating_sub(e.start_time);
        let total_vesting_time = e.end_time.saturating_sub(e.start_time);

        let vested_amount = if now >= e.end_time {
            e.vested_tokens
        } else {
            match e.vested_tokens.checked_mul(time_since_start as u64) {
                Some(amount) => amount / total_vesting_time as u64,
                None => return Err(ErrorCode::CalculationOverflow.into()),
            }
        };
        let available_amount = vested_amount.saturating_sub(e.withdrawn_tokens);
        if available_amount == 0 {
            return Err(ErrorCode::NothingToClaim.into());
        }
        let transfer_cpi_account = TransferChecked {
            from: ctx.accounts.treasury_token_account.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            to: e.to_account_info(),
            authority: ctx.accounts.treasury_token_account.to_account_info(),
        };

        let signer_seeds: &[&[&[u8]]] = &[&[
            b"treasury",
            ctx.accounts.vesting_account.company_name.as_bytes(),
            &[ctx.accounts.vesting_account.treasury_bump],
        ]];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_cpi_account,
            signer_seeds,
        );

        token_interface::transfer_checked(cpi_ctx, available_amount, ctx.accounts.mint.decimals)?;

        e.withdrawn_tokens += available_amount;

        Ok(())
    }
}
