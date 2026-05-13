use anchor_lang::prelude::*;

#[derive(InitSpace, Clone, AnchorDeserialize, AnchorSerialize, Debug, PartialEq)]
pub enum AccountType {
    Organization,
    VerificationAuthority,
    Logistics,
    //Generic term for end users
    Retailer,
}

#[derive(InitSpace, Clone, AnchorDeserialize, AnchorSerialize, Debug, PartialEq)]
pub enum ContractStatus {
    Pending,
    Accepted,
    Rejected,
    Completed,
}

#[account]
#[derive(InitSpace, Debug)]
pub struct EscrowContract {
    pub product: Pubkey,
    pub proposer: Pubkey,
    pub logistics: Pubkey,
    pub amount: u64,
    pub status: ContractStatus,
    pub bump: u8,
}

#[account]
#[derive(InitSpace, Debug)]
pub struct SCActor {
    #[max_len(20)]
    //Todo: Might need space optimization
    pub name: String,
    pub account_type: AccountType,
    pub authority: Pubkey,
    pub bump: u8,
}

#[derive(InitSpace, Clone, AnchorDeserialize, AnchorSerialize, Debug, PartialEq)]
pub enum SCAUserRole {
    Admin,
    Participant,
}

#[account]
#[derive(InitSpace, Debug)]
pub struct SCAUser {
    pub sca_actor: Pubkey,
    #[max_len(20)]
    pub name: String, // The name of the participant
    pub address: Pubkey, // The wallet address of the participant
    pub role: SCAUserRole, // The role of the participant
    pub bump: u8,
}

#[derive(InitSpace, Clone, AnchorDeserialize, AnchorSerialize, Debug, PartialEq)]
pub enum AuthorizationStatus {
    Authorized,
    Unauthorized,
    Revoked,
}

#[derive(InitSpace, Clone, AnchorDeserialize, AnchorSerialize, Debug, PartialEq)]
pub enum ProductState {
    Created,
    InTransit,
    Delivered,
}

#[account]
#[derive(InitSpace, Debug)]
pub struct Product {
    #[max_len(20)]
    pub name: String,
    pub product_id: [u8; 16],
    pub state: ProductState,
    pub authoriation_status: AuthorizationStatus,
    pub authority: Pubkey,
    pub creator: Pubkey,
    pub owning_actor: Pubkey,
    pub custodian: Pubkey,
    pub prduct_metadata: Pubkey,
    pub authorization_metadata: Pubkey,
    pub collection: Pubkey,
    pub bump: u8,
}
