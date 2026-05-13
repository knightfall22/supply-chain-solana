use anchor_lang::prelude::*;

use crate::{ CustomError, constants::*, state::* };

#[derive(Accounts)]
#[instruction(name: String, account_type: AccountType)]
pub struct RegisterActor<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init_if_needed,
        payer = authority,
        seeds = [SCA_ACCOUNT.as_bytes(), authority.key().as_ref()],
        space = 8 + SCActor::INIT_SPACE,
        bump
    )]
    pub sc_actor: Account<'info, SCActor>,

    #[account(
        init_if_needed,
        payer = authority,
        seeds = [SCA_USER_ACCOUNT.as_bytes(), authority.key().as_ref(), sc_actor.key().as_ref()],
        space = 8 + SCAUser::INIT_SPACE,
        bump
    )]
    pub sc_user: Account<'info, SCAUser>,

    /// CHECK: The deterministic vault PDA holding native SOL for this organization.
    /// It is derived from the sc_actor's pubkey.
    #[account(
        mut,
        seeds = [SCA_VAULT_ACCOUNT.as_bytes(), sc_actor.key().as_ref()],
        bump
    )]
    pub sc_vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

/// Register a new actor
pub fn process_register_actor(
    ctx: Context<RegisterActor>,
    name: String,
    account_type: AccountType
) -> Result<()> {
    let sc_actor = &mut ctx.accounts.sc_actor;
    sc_actor.name = name.clone();
    sc_actor.authority = ctx.accounts.authority.key();
    sc_actor.account_type = account_type;
    sc_actor.bump = ctx.bumps.sc_actor;

    let sc_user = &mut ctx.accounts.sc_user;
    sc_user.name = name.clone();
    sc_user.address = ctx.accounts.authority.key();
    sc_user.role = SCAUserRole::Admin;
    sc_user.bump = ctx.bumps.sc_user;
    Ok(())
}

#[derive(Accounts)]
#[instruction(name: String, address: Pubkey, role: SCAUserRole)]
pub struct RegisterWithActor<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut)]
    pub sc_actor: Account<'info, SCActor>,

    #[account(
        mut,
        seeds = [SCA_USER_ACCOUNT.as_bytes(), authority.key().as_ref(), sc_actor.key().as_ref()],
        
        constraint = sc_registrar.address == authority.key() && 
            sc_registrar.role == SCAUserRole::Admin 
            @ CustomError::InvalidPermission,

        bump = sc_registrar.bump
    )]
    pub sc_registrar: Account<'info, SCAUser>,

    #[account(
        init,
        payer = authority,
        seeds = [SCA_USER_ACCOUNT.as_bytes(), address.as_ref(), sc_actor.key().as_ref()],
        space = 8 + SCAUser::INIT_SPACE,
        bump
    )]
    pub sc_user: Account<'info, SCAUser>,

    pub system_program: Program<'info, System>,
}

/// Register a new actor
pub fn process_register_with_actor(
    ctx: Context<RegisterWithActor>,
    name: String,
    address: Pubkey,
    role: SCAUserRole
) -> Result<()> {
    let sc_user = &mut ctx.accounts.sc_user;
    sc_user.name = name;
    sc_user.address = address;
    sc_user.role = role;
    sc_user.bump = ctx.bumps.sc_user;
    Ok(())
}
