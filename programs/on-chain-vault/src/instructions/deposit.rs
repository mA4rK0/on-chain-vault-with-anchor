//-------------------------------------------------------------------------------
///
/// TASK: Implement the deposit functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the user has enough balance to deposit
/// - Verify that the vault is not locked
/// - Transfer lamports from user to vault using CPI (Cross-Program Invocation)
/// - Emit a deposit event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::DepositEvent;

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault.vault_authority.as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        seeds = [b"vault", vault.vault_authority.as_ref()],
        bump
    )]

    /// CHECK: This is the PDA that holds lamports, validated by seeds derivation
    pub vault_lamports: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn _deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let user = &ctx.accounts.user;
    let vault = &ctx.accounts.vault;
    let vault_lamports = &ctx.accounts.vault_lamports;

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let user_balance = **user.to_account_info().lamports.borrow();
    if user_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    let ix = transfer(
        &user.key(),
        &vault_lamports.key(),
        amount,
    );

    invoke(
        &ix,
        &[
            user.to_account_info(),
            vault_lamports.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    emit!(DepositEvent {
        vault: vault.key(),
        user: user.key(),
        amount,
    });

    Ok(())
}