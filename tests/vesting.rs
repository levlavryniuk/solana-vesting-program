use std::time::{SystemTime, UNIX_EPOCH};

use anchor_lang::{
    declare_program,
    prelude::{Clock, InterfaceAccount},
    system_program, InstructionData, ToAccountMetas,
};
use anchor_litesvm::{AnchorContext, AnchorLiteSVM, Signer};
use anchor_spl::{
    associated_token::spl_associated_token_account, token::spl_token, token_interface::TokenAccount,
};
use litesvm_utils::{Keypair, LiteSVM, Pubkey, TestHelpers};
use solana_sdk::native_token::LAMPORTS_PER_SOL;

use crate::vesting::accounts::{EmployeeAccount, VestingAccount};

declare_program!(vesting);

struct State {
    ctx: AnchorContext,
    mint: Keypair,
    employer_acc: Keypair,
    beneficiary_acc: Keypair,
    company_name: String,
    program_id: Pubkey,
    treasury_pda: Pubkey,
    vesting_account_pda: Pubkey,
    employee_account_pda: Pubkey,
}

impl State {
    fn new() -> Self {
        let program_id = Pubkey::new_from_array(vesting::ID.to_bytes());
        let program_bytes = include_bytes!("../target/deploy/vesting.so");
        let mut ctx = AnchorLiteSVM::build_with_program(program_id, program_bytes);

        let employer_acc = ctx.create_funded_account(LAMPORTS_PER_SOL * 3).unwrap();
        let beneficiary_acc = ctx.create_funded_account(LAMPORTS_PER_SOL * 3).unwrap();
        let mint = ctx.svm.create_token_mint(&employer_acc, 2).unwrap();
        let company_name = "cock-and-balls".to_string();

        let vesting_account_pda = ctx
            .svm
            .get_pda(&[b"vesting_account", company_name.as_bytes()], &program_id);
        let treasury_pda = ctx
            .svm
            .get_pda(&[b"treasury", company_name.as_bytes()], &program_id);
        let employee_account_pda = ctx.svm.get_pda(
            &[
                b"employee_account",
                &beneficiary_acc.pubkey().to_bytes(),
                &vesting_account_pda.to_bytes(),
            ],
            &program_id,
        );

        Self {
            ctx,
            mint,
            employer_acc,
            beneficiary_acc,
            company_name,
            program_id,
            treasury_pda,
            vesting_account_pda,
            employee_account_pda,
        }
    }
}

fn create_vesting_account(state: &mut State) {
    let accounts = vesting::client::accounts::CreateVestingAccount {
        signer: state.employer_acc.pubkey(),
        vesting_account: state.vesting_account_pda,
        system_program: system_program::ID,
        mint: state.mint.pubkey(),
        treasury_token_acc: state.treasury_pda,
        token_program: spl_token::ID,
        associated_token_program: spl_associated_token_account::ID,
    };

    let ix = state
        .ctx
        .program()
        .accounts(accounts)
        .args(vesting::client::args::CreateVestingAccount {
            company_name: state.company_name.clone(),
        })
        .instruction()
        .unwrap();

    let res = state
        .ctx
        .execute_instruction(ix, &[&state.employer_acc])
        .unwrap();
    res.assert_success();

    let vesting_account: VestingAccount =
        state.ctx.get_account(&state.vesting_account_pda).unwrap();
    let treasury: TokenAccount = state.ctx.get_account(&state.treasury_pda).unwrap();

    assert_eq!(vesting_account.company_name, state.company_name);
    assert_eq!(vesting_account.mint, state.mint.pubkey());
    assert_eq!(vesting_account.owner, state.employer_acc.pubkey());
    assert_eq!(vesting_account.treasury, state.treasury_pda);
    assert_eq!(treasury.mint, state.mint.pubkey());
    assert_eq!(treasury.owner, state.vesting_account_pda);
}

fn create_employee_account(state: &mut State) {
    let accounts = vesting::client::accounts::CreateEmployeeAccount {
        owner: state.employer_acc.pubkey(),
        vesting_account: state.vesting_account_pda,
        mint: state.mint.pubkey(),
        treasury: state.treasury_pda,
        employee: state.beneficiary_acc.pubkey(),
        employee_account: state.employee_account_pda,
        system_program: system_program::ID,
        token_program: spl_token::ID,
    };

    let start_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let end_time = start_time + 60 * 60 * 24 * 30;
    let cliff_time = start_time + 60 * 60 * 24 * 15;

    let args = vesting::client::args::CreateEmployeeAccount {
        _company_name: state.company_name.clone(),
        start_time,
        end_time,
        cliff_time,
        vested_tokens: 100,
    };
    dbg!(start_time);
    dbg!(end_time);
    dbg!(cliff_time);

    let ix = state
        .ctx
        .program()
        .accounts(accounts)
        .args(args)
        .instruction()
        .unwrap();

    let res = state
        .ctx
        .execute_instruction(ix, &[&state.employer_acc])
        .unwrap();
    res.assert_success();

    let employee_account: EmployeeAccount =
        state.ctx.get_account(&state.employee_account_pda).unwrap();

    assert_eq!(employee_account.employee, state.beneficiary_acc.pubkey());
    assert_eq!(employee_account.vested_tokens, 100);
    assert_eq!(employee_account.withdrawn_tokens, 0);
    assert_eq!(employee_account.start_time, start_time);
    assert_eq!(employee_account.end_time, end_time);
    assert_eq!(employee_account.cliff_time, cliff_time);
    assert_eq!(employee_account.vesting_account, state.vesting_account_pda);
}

#[test]
fn test_create_vesting_account() {
    let mut state = State::new();
    create_vesting_account(&mut state);
}

#[test]
fn test_create_employee_account() {
    let mut state = State::new();
    create_vesting_account(&mut state);
    create_employee_account(&mut state);
}

#[test]
fn test_claim_tokens() {
    let mut state = State::new();
    create_vesting_account(&mut state);
    create_employee_account(&mut state);

    let employee_token_acc = state
        .ctx
        .svm
        .create_associated_token_account(&state.mint.pubkey(), &state.beneficiary_acc)
        .unwrap();

    let accounts = vesting::client::accounts::ClaimTokens {
        employee: state.beneficiary_acc.pubkey(),
        vesting_account: state.vesting_account_pda,
        employee_account: state.employee_account_pda,
        treasury_token_account: state.treasury_pda,
        mint: state.mint.pubkey(),
        employee_token_acc,
        token_program: spl_token::ID,
        system_program: system_program::ID,
        associated_token_program: spl_associated_token_account::ID,
    };

    let args = vesting::client::args::ClaimTokens {
        _company_name: state.company_name.clone(),
    };

    let pre_emp_acc: EmployeeAccount = state.ctx.get_account(&state.employee_account_pda).unwrap();
    assert_eq!(pre_emp_acc.withdrawn_tokens, 0);

    let mut clock = state.ctx.svm.get_sysvar::<Clock>();
    clock.unix_timestamp = pre_emp_acc.cliff_time + 10;
    state.ctx.svm.set_sysvar::<Clock>(&clock);

    let ix = state
        .ctx
        .program()
        .accounts(accounts)
        .args(args)
        .instruction()
        .unwrap();

    let res = state
        .ctx
        .execute_instruction(ix, &[&state.beneficiary_acc])
        .unwrap();
    res.assert_success();

    let post_acc: EmployeeAccount = state.ctx.get_account(&state.employee_account_pda).unwrap();

    assert!(post_acc.withdrawn_tokens > 0);
    assert!(post_acc.withdrawn_tokens <= post_acc.vested_tokens);
}
