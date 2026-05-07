use anchor_lang::prelude::*;

#[derive(InitSpace, Clone, AnchorDeserialize, AnchorSerialize, Debug, PartialEq)]
pub enum AccountType {
    Organization,
    VerificationAuthority,
    Logistics,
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

#[account]
#[derive(InitSpace, Debug)]
pub struct Product {
    #[max_len(20)]
    pub name: String,
    pub product_id: [u8; 16],
    pub authoriation_status: AuthorizationStatus,
    pub authority: Pubkey,
    pub organization: Pubkey,
    pub prduct_metadata: Pubkey,
    pub authorization_metadata: Pubkey,
    pub collection: Pubkey,
    //Todo: add transferance logic
    pub bump: u8,
}
