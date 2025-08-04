//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump,
        constraint = vault.vault_authority == vault_authority.key(),
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump
    )]
    /// CHECK: This is the PDA that holds lamports, validated by seeds derivation
    pub vault_lamports: UncheckedAccount<'info>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let vault_lamports = &ctx.accounts.vault_lamports;
    let destination = &ctx.accounts.vault_authority;

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let vault_balance = **vault_lamports.to_account_info().lamports.borrow();
    if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    **vault_lamports.to_account_info().try_borrow_mut_lamports()? -= amount;
    **destination.to_account_info().try_borrow_mut_lamports()? += amount;

    emit!(WithdrawEvent {
        vault: vault.key(),
        vault_authority: ctx.accounts.vault_authority.key(),
        amount,
    });

    Ok(())
}