use anchor_lang::prelude::*;

#[event]
pub struct ApprovedProductEvent {
    pub product: Pubkey,
    pub verification_authority: Pubkey,
    pub verifier: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct RevokedProductEvent {
    pub product: Pubkey,
    pub verification_authority: Pubkey,
    pub revoker: Pubkey,
    pub timestamp: i64,
}
