pub mod constants;
pub mod actors;
pub mod error;
pub mod products;
pub mod state;
pub mod event;
pub mod contract;

pub use event::*;
pub use constants::*;
pub use actors::*;
pub use error::*;
pub use products::*;
pub use state::*;
pub use contract::*;

use anchor_lang::prelude::*;

declare_id!("3pN3JTjJMwimG7K4WpwpucTP4kKEikHWEbeeC7pEutA4");

#[program]
pub mod sc_app {
    use super::*;

    pub fn register_actor(
        ctx: Context<RegisterActor>,
        name: String,
        account_type: AccountType
    ) -> Result<()> {
        process_register_actor(ctx, name, account_type)
    }

    pub fn register_with_actor(
        ctx: Context<RegisterWithActor>,
        name: String,
        address: Pubkey,
        role: SCAUserRole
    ) -> Result<()> {
        process_register_with_actor(ctx, name, address, role)
    }

    pub fn create_product(
        ctx: Context<CreateProduct>,
        name: String,
        product_id: [u8; 16],
        uri: String
    ) -> Result<()> {
        process_create_product(ctx, name, product_id, uri)
    }

    pub fn approve_product(ctx: Context<ApproveProduct>, uri: String) -> Result<()> {
        process_approve_product(ctx, uri)
    }

    pub fn revoke_product_approval(ctx: Context<RevokeProductApproval>) -> Result<()> {
        process_revoke_product_approval(ctx)
    }

    pub fn transfer_product(ctx: Context<TransferProduct>) -> Result<()> {
        process_transfer_product(ctx)
    }

    pub fn propose_contract(ctx: Context<ProposeContract>, amount: u64) -> Result<()> {
        process_propose_contract(ctx, amount)
    }

    pub fn accept_contract(ctx: Context<AcceptContract>) -> Result<()> {
        process_accept_contract(ctx)
    }

    pub fn transfer_product_within_organization(
        ctx: Context<TransferProductWithinOrganization>,
        address: Pubkey
    ) -> Result<()> {
        process_transfer_product_within_organization(ctx, address)
    }

    pub fn deposit_to_vault(ctx: Context<DepositToVault>, amount: u64) -> Result<()> {
        process_deposit_to_vault(ctx, amount)
    }

    pub fn withdraw_from_vault(ctx: Context<WithdrawFromVault>, amount: u64) -> Result<()> {
        process_withdraw_from_vault(ctx, amount)
    }
}
