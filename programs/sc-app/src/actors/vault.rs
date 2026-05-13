use anchor_lang::prelude::*;

use crate::{ CustomError, constants::*, state::* };

#[derive(Accounts)]
pub struct DepositToVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>, // The actor's real wallet

    #[account(
        constraint = sc_actor.authority == authority.key() @ CustomError::InvalidPermission
    )]
    pub sc_actor: Account<'info, SCActor>,

    /// CHECK: This is the deterministic vault PDA. It is a System account that holds SOL.
    #[account(
        mut,
        seeds = [SCA_VAULT_ACCOUNT.as_bytes(), sc_actor.key().as_ref()],
        bump
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn process_deposit_to_vault(ctx: Context<DepositToVault>, amount: u64) -> Result<()> {
    // Transfer from the user's real wallet to their deterministic PDA Vault
    let cpi_context = CpiContext::new(
        ctx.accounts.system_program.to_account_info(),
        anchor_lang::system_program::Transfer {
            from: ctx.accounts.authority.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
        }
    );
    anchor_lang::system_program::transfer(cpi_context, amount)?;

    Ok(())
}

#[derive(Accounts)]
pub struct WithdrawFromVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        constraint = sc_actor.authority == authority.key() @ CustomError::InvalidPermission
    )]
    pub sc_actor: Account<'info, SCActor>,

    /// CHECK: The deterministic vault PDA.
    #[account(
        mut,
        seeds = [SCA_VAULT_ACCOUNT.as_bytes(), sc_actor.key().as_ref()],
        bump // Anchor automatically validates this bump
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn process_withdraw_from_vault(ctx: Context<WithdrawFromVault>, amount: u64) -> Result<()> {
    let sc_actor_key = ctx.accounts.sc_actor.key();
    let vault_bump = ctx.bumps.vault;

    // 1. Create the signature seeds required for the PDA to sign
    let seeds = &[SCA_VAULT_ACCOUNT.as_bytes(), sc_actor_key.as_ref(), &[vault_bump]];
    let signer = &[&seeds[..]];

    // 2. Perform the transfer USING the signer seeds
    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.system_program.to_account_info(),
        anchor_lang::system_program::Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.authority.to_account_info(),
        },
        signer // The program signs on behalf of the Vault!
    );

    anchor_lang::system_program::transfer(cpi_context, amount)?;

    Ok(())
}
