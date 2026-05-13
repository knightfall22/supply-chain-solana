use anchor_lang::prelude::*;
use mpl_core::{
    ID as MPL_CORE_ID,
    instructions::CreateV2CpiBuilder,
    instructions::CreateCollectionV2CpiBuilder,
    instructions::BurnV1CpiBuilder,
};

use crate::{ event::*, CustomError, constants::*, state::* };

#[derive(Accounts)]
#[instruction(name: String, product_id: [u8; 16])]
pub struct CreateProduct<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut)]
    pub asset: Signer<'info>,

    #[account(mut)]
    pub sc_actor: Account<'info, SCActor>,

    #[account(mut)]
    pub collection: Signer<'info>,

    #[account(
        init,
        payer = authority,
        seeds = [PRODUCT_ACCOUNT.as_bytes(), sc_actor.key().as_ref(), product_id.as_ref()],
        space = 8 + Product::INIT_SPACE,
        bump
    )]
    pub product: Account<'info, Product>,

    #[account(address = MPL_CORE_ID)]
    /// CHECK: this account is checked by the address constraint
    pub mpl_core_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct CreateProductArgs {
    pub name: String,
    pub product_id: [u8; 16],
    pub uri: String,
}

pub fn process_create_product(
    ctx: Context<CreateProduct>,
    name: String,
    product_id: [u8; 16],
    uri: String
) -> Result<()> {
    let product = &mut ctx.accounts.product;
    product.name = name.clone();
    product.product_id = product_id;
    product.authority = ctx.accounts.authority.key();
    product.prduct_metadata = ctx.accounts.asset.key();

    product.creator = ctx.accounts.sc_actor.key();
    product.owning_actor = ctx.accounts.sc_actor.key();

    product.bump = ctx.bumps.product;
    product.authoriation_status = AuthorizationStatus::Unauthorized;
    product.collection = ctx.accounts.collection.key();
    product.state = ProductState::Created;

    let org_name = ctx.accounts.sc_actor.name.clone();
    let collection_name = format!("{org_name} collection");

    CreateCollectionV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .name(collection_name)
        .payer(&ctx.accounts.authority)
        .collection(&ctx.accounts.collection.to_account_info())
        .system_program(&ctx.accounts.system_program.to_account_info())
        .uri(uri.clone())
        .update_authority(Some(&ctx.accounts.product.to_account_info()))
        .invoke()?;

    let sc_actor_key = ctx.accounts.sc_actor.key();
    let bump = [ctx.bumps.product];
    let signer_seeds = &[
        PRODUCT_ACCOUNT.as_bytes(),
        sc_actor_key.as_ref(),
        product_id.as_ref(),
        &bump,
    ];

    CreateV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset)
        .authority(Some(&ctx.accounts.product.to_account_info()))
        .collection(Some(&ctx.accounts.collection.to_account_info()))
        .payer(&ctx.accounts.authority)
        .owner(Some(&ctx.accounts.product.to_account_info()))
        .system_program(&ctx.accounts.system_program.to_account_info())
        // .update_authority(Some(&ctx.accounts.product.to_account_info()))
        .name(name)
        .uri(uri)
        .invoke_signed(&[signer_seeds])?;
    Ok(())
}

#[derive(Accounts)]
pub struct ApproveProduct<'info> {
    #[account(mut)]
    pub asset: Signer<'info>,

    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        address = product.collection 
    )]
    /// CHECK: Validated by the address constraint above
    pub collection: UncheckedAccount<'info>,

    #[account(
        mut,
        constraint = product.authoriation_status == AuthorizationStatus::Unauthorized
            @ CustomError::ProductAlreadyApproved
    )]
    pub product: Account<'info, Product>,

    #[account(
        mut,
        constraint = sc_actor.account_type == AccountType::VerificationAuthority
            @ CustomError::InvalidAccountType,
        
    )]
    pub sc_actor: Account<'info, SCActor>,

    #[account(
        mut,
        seeds = [SCA_USER_ACCOUNT.as_bytes(), authority.key().as_ref(), sc_actor.key().as_ref()],
        constraint = sc_user.role == SCAUserRole::Admin @ CustomError::InvalidPermission,
        bump = sc_user.bump
    )]
    pub sc_user: Account<'info, SCAUser>,

    #[account(address = MPL_CORE_ID)]
    /// CHECK: this account is checked by the address constraint
    pub mpl_core_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn process_approve_product(ctx: Context<ApproveProduct>, uri: String) -> Result<()> {
    let product = &mut ctx.accounts.product;
    product.authoriation_status = AuthorizationStatus::Authorized;
    product.authorization_metadata = ctx.accounts.asset.key();

    let name = product.name.clone() + " Approved";

    let sc_actor_key = product.creator;
    let bump = [product.bump];
    let signer_seeds = &[
        PRODUCT_ACCOUNT.as_bytes(),
        sc_actor_key.as_ref(),
        product.product_id.as_ref(),
        &bump,
    ];

    CreateV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset)
        .authority(Some(&product.to_account_info()))
        .collection(Some(&ctx.accounts.collection.to_account_info()))
        .payer(&ctx.accounts.authority)
        .owner(Some(&product.to_account_info()))
        .system_program(&ctx.accounts.system_program.to_account_info())
        // .update_authority(Some(&ctx.accounts.product.to_account_info()))
        .name(name)
        .uri(uri)
        .invoke_signed(&[signer_seeds])?;

    emit!(ApprovedProductEvent {
        product: product.key(),
        verification_authority: sc_actor_key,
        verifier: ctx.accounts.sc_user.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct RevokeProductApproval<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        address = product.authorization_metadata
    )]
    /// CHECK: Validated by the address constraint above
    pub asset: UncheckedAccount<'info>,

    #[account(
        mut,
        address = product.collection 
    )]
    /// CHECK: Validated by the address constraint above
    pub collection: UncheckedAccount<'info>,

    #[account(
        mut,
        constraint = product.authoriation_status == AuthorizationStatus::Authorized
            @ CustomError::ProductAlreadyRevoked
    )]
    pub product: Account<'info, Product>,

    #[account(
        mut,
        constraint = sc_actor.account_type == AccountType::VerificationAuthority
            @ CustomError::InvalidAccountType,
        
    )]
    pub sc_actor: Account<'info, SCActor>,

    #[account(
        mut,
        seeds = [SCA_USER_ACCOUNT.as_bytes(), authority.key().as_ref(), sc_actor.key().as_ref()],
        constraint = sc_user.role == SCAUserRole::Admin @ CustomError::InvalidPermission,
        bump = sc_user.bump
    )]
    pub sc_user: Account<'info, SCAUser>,

    #[account(address = MPL_CORE_ID)]
    /// CHECK: this account is checked by the address constraint
    pub mpl_core_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn process_revoke_product_approval(ctx: Context<RevokeProductApproval>) -> Result<()> {
    let product = &mut ctx.accounts.product;
    product.authoriation_status = AuthorizationStatus::Revoked;
    product.authorization_metadata = Pubkey::default();

    let org_key = product.creator;
    let bump = [product.bump];
    let signer_seeds = &[
        PRODUCT_ACCOUNT.as_bytes(),
        org_key.as_ref(),
        product.product_id.as_ref(),
        &bump,
    ];

    BurnV1CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset.to_account_info())
        .authority(Some(&product.to_account_info()))
        .collection(Some(&ctx.accounts.collection.to_account_info()))
        .payer(&ctx.accounts.authority.to_account_info())
        .system_program(Some(&ctx.accounts.system_program.to_account_info()))
        .invoke_signed(&[signer_seeds])?;

    emit!(RevokedProductEvent {
        product: product.key(),
        verification_authority: org_key,
        revoker: ctx.accounts.sc_user.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct TransferProduct<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        constraint = product.authoriation_status == AuthorizationStatus::Authorized
                @ CustomError::ProductTransferNotApproved,
        constraint = product.owning_actor == sc_actor.key() 
                @ CustomError::InvalidRole 
    )]
    pub product: Account<'info, Product>,

    pub sc_actor: Account<'info, SCActor>,

    #[account(
        seeds = [SCA_USER_ACCOUNT.as_bytes(), authority.key().as_ref(), sc_actor.key().as_ref()],
        bump
    )]
    pub sc_user: Account<'info, SCAUser>,

    #[account(
        constraint = receiver.account_type != AccountType::VerificationAuthority 
                @ CustomError::InvalidAccountType
    )]
    pub receiver: Account<'info, SCActor>,

    #[account(
        mut,
        seeds = [CONTRACT_ACCOUNT.as_bytes(), product.key().as_ref()],
        constraint = contract.status == ContractStatus::Accepted @ CustomError::ContractNotAccepted,
        bump = contract.bump
    )]
    pub contract: Account<'info, EscrowContract>,

    #[account(mut)]
    pub logistics_vault: SystemAccount<'info>,

    #[account(mut)]
    pub retailer_wallet: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn process_transfer_product(ctx: Context<TransferProduct>) -> Result<()> {
    let sc_actor = &ctx.accounts.sc_actor;
    let receiver = &ctx.accounts.receiver;
    let product = &mut ctx.accounts.product;
    let contract = &ctx.accounts.contract;

    if receiver.account_type == AccountType::Logistics {
        require!(contract.status == ContractStatus::Accepted, CustomError::ContractNotAccepted);

        product.state = ProductState::InTransit;
    } else if receiver.account_type == AccountType::Retailer {
        require!(sc_actor.account_type == AccountType::Logistics, CustomError::InvalidRole);

        product.state = ProductState::Delivered;

        **ctx.accounts.contract.to_account_info().try_borrow_mut_lamports()? -= contract.amount;
        **ctx.accounts.logistics_vault.to_account_info().try_borrow_mut_lamports()? +=
            contract.amount;

        ctx.accounts.contract.close(ctx.accounts.retailer_wallet.to_account_info())?;

        emit!(DeliveredProductEvent {
            product: product.key(),
            sender: sc_actor.key(),
            receiver: receiver.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });
    }

    product.owning_actor = receiver.key();
    product.custodian = Pubkey::default();

    emit!(TransferredProductEvent {
        product: product.key(),
        sender: sc_actor.key(),
        receiver: receiver.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
#[derive(Accounts)]
#[instruction(address: Pubkey)]
pub struct TransferProductWithinOrganization<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        constraint = product.authoriation_status == AuthorizationStatus::Authorized @ CustomError::ProductTransferNotApproved,
        constraint = product.state != ProductState::Delivered @ CustomError::ProductDelivered,
        constraint = product.owning_actor == sc_actor.key() @ CustomError::InvalidRole // Ensure it belongs to the current org
    )]
    pub product: Account<'info, Product>,

    #[account(
        mut,
        constraint = sc_actor.account_type != AccountType::Organization @ CustomError::InvalidAccountType
    )]
    pub sc_actor: Account<'info, SCActor>,

    #[account(
        mut,
        seeds = [CONTRACT_ACCOUNT.as_bytes(), product.key().as_ref()],
        constraint = contract.status == ContractStatus::Accepted @ CustomError::ContractNotAccepted,
        bump = contract.bump
    )]
    pub contract: Account<'info, EscrowContract>,

    #[account(
        mut,
        seeds = [SCA_USER_ACCOUNT.as_bytes(), authority.key().as_ref(), sc_actor.key().as_ref()],
        bump = sc_user.bump // Removed Admin constraint here to handle it in logic
    )]
    pub sc_user: Account<'info, SCAUser>,

    #[account(
        mut,
        seeds = [SCA_USER_ACCOUNT.as_bytes(), address.as_ref(), sc_actor.key().as_ref()],
        bump = receiver.bump
    )]
    pub receiver: Account<'info, SCAUser>,

    pub system_program: Program<'info, System>,
}

pub fn process_transfer_product_within_organization(
    ctx: Context<TransferProductWithinOrganization>,
    address: Pubkey
) -> Result<()> {
    let sc_user = &ctx.accounts.sc_user;
    let receiver = &ctx.accounts.receiver;
    let product = &mut ctx.accounts.product;

    if product.custodian != sc_user.key() {
        require!(sc_user.role == SCAUserRole::Admin, CustomError::InvalidPermission);
    }

    product.custodian = receiver.key();

    emit!(TransferredProductEvent {
        product: product.key(),
        sender: sc_user.key(),
        receiver: receiver.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
