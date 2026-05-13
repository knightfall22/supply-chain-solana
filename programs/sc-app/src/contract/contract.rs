use anchor_lang::prelude::*;
use anchor_lang::system_program::{ transfer, Transfer };
use crate::{ CustomError, constants::*, state::*, event::* };

#[derive(Accounts)]
pub struct ProposeContract<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        constraint = sc_actor.account_type == AccountType::Organization @ CustomError::InvalidAccountType,
        constraint = sc_actor.authority == authority.key() @ CustomError::InvalidPermission
    )]
    pub sc_actor: Account<'info, SCActor>,

    // The Organization's deterministic Vault PDA
    #[account(
        mut,
        seeds = [SCA_VAULT_ACCOUNT.as_bytes(), sc_actor.key().as_ref()],
        bump
    )]
    pub proposer_vault: SystemAccount<'info>,

    #[account(
        constraint = product.owning_actor == sc_actor.key() @ CustomError::InvalidRole
    )]
    pub product: Account<'info, Product>,

    #[account(
        constraint = logistics_actor.account_type == AccountType::Logistics @ CustomError::InvalidAccountType
    )]
    pub logistics_actor: Account<'info, SCActor>,

    #[account(
        init,
        payer = authority, // The authority pays the rent to initialize the account
        seeds = [CONTRACT_ACCOUNT.as_bytes(), product.key().as_ref()],
        space = 8 + EscrowContract::INIT_SPACE,
        bump
    )]
    pub escrow_contract: Account<'info, EscrowContract>,

    pub system_program: Program<'info, System>,
}

pub fn process_propose_contract(ctx: Context<ProposeContract>, amount: u64) -> Result<()> {
    let sc_actor_key = ctx.accounts.sc_actor.key();
    let vault_bump = ctx.bumps.proposer_vault;

    // 1. Create the signature seeds for the Vault PDA to authorize the transfer
    let seeds = &[SCA_VAULT_ACCOUNT.as_bytes(), sc_actor_key.as_ref(), &[vault_bump]];
    let signer = &[&seeds[..]];

    // 2. Transfer SOL from Proposer's VAULT to the Escrow PDA
    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.system_program.to_account_info(),
        Transfer {
            from: ctx.accounts.proposer_vault.to_account_info(),
            to: ctx.accounts.escrow_contract.to_account_info(),
        },
        signer
    );
    transfer(cpi_context, amount)?;

    // 3. Initialize Contract State
    let contract = &mut ctx.accounts.escrow_contract;
    contract.product = ctx.accounts.product.key();
    contract.proposer = ctx.accounts.sc_actor.key();
    contract.logistics = ctx.accounts.logistics_actor.key();
    contract.amount = amount;
    contract.status = ContractStatus::Pending;
    contract.bump = ctx.bumps.escrow_contract;

    Ok(())
}

#[derive(Accounts)]
pub struct AcceptContract<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        constraint = logistics_actor.account_type == AccountType::Logistics @ CustomError::InvalidAccountType,
    )]
    pub logistics_actor: Account<'info, SCActor>,

    #[account(
        seeds = [SCA_USER_ACCOUNT.as_bytes(), authority.key().as_ref(), logistics_actor.key().as_ref()],
        bump = logistics_user.bump,
        constraint = logistics_user.role == SCAUserRole::Admin @ CustomError::InvalidRole
    )]
    pub logistics_user: Account<'info, SCAUser>,

    #[account(
        mut,
        constraint = contract.logistics == logistics_actor.key() @ CustomError::InvalidPermission,
        constraint = contract.status == ContractStatus::Pending @ CustomError::ContractNotPending
    )]
    pub contract: Account<'info, EscrowContract>,
}

pub fn process_accept_contract(ctx: Context<AcceptContract>) -> Result<()> {
    ctx.accounts.contract.status = ContractStatus::Accepted;

    emit!(AcceptedContractEvent {
        contract: ctx.accounts.contract.key(),
        timestamp: Clock::get()?.unix_timestamp,
        proposer: ctx.accounts.contract.proposer,
        product: ctx.accounts.contract.product,
        logistics: ctx.accounts.logistics_actor.key(),
    });
    Ok(())
}

#[derive(Accounts)]
pub struct RejectContract<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    // We pass the original proposer actor just to derive their vault seed securely
    pub proposer_actor: Account<'info, SCActor>,

    // We automatically return funds directly to the proposer's vault
    #[account(
        mut,
        seeds = [SCA_VAULT_ACCOUNT.as_bytes(), proposer_actor.key().as_ref()],
        bump
    )]
    pub proposer_vault: SystemAccount<'info>,

    #[account(
        mut,
        close = proposer_vault, // Anchor magic: Closes the account and sends ALL lamports (funds + rent) to the vault
        seeds = [CONTRACT_ACCOUNT.as_bytes(), contract.product.as_ref()],
        bump = contract.bump,
        constraint = contract.proposer == proposer_actor.key() @ CustomError::InvalidPermission,
        constraint = contract.status == ContractStatus::Pending @ CustomError::ContractNotPending
    )]
    pub contract: Account<'info, EscrowContract>,
}

pub fn process_reject_contract(_ctx: Context<RejectContract>) -> Result<()> {
    // Because we used `close = proposer_vault` in the macro,
    // Anchor handles the lamport transfer and account closing automatically!

    // 1. Emit event
    emit!(RejectedContractEvent {
        contract: _ctx.accounts.contract.key(),
        timestamp: Clock::get()?.unix_timestamp,
        proposer: _ctx.accounts.contract.proposer,
        product: _ctx.accounts.contract.product,
        logistics: _ctx.accounts.contract.logistics,
    });
    Ok(())
}
