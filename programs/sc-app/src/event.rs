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

#[event]
pub struct TransferredProductEvent {
    pub product: Pubkey,
    pub sender: Pubkey,
    pub receiver: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct DeliveredProductEvent {
    pub product: Pubkey,
    pub sender: Pubkey,
    pub receiver: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct AcceptedContractEvent {
    pub contract: Pubkey,
    pub proposer: Pubkey,
    pub product: Pubkey,
    pub logistics: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct RejectedContractEvent {
    pub contract: Pubkey,
    pub proposer: Pubkey,
    pub product: Pubkey,
    pub logistics: Pubkey,
    pub timestamp: i64,
}
