use anchor_lang::prelude::*;

#[error_code]
pub enum CustomError {
    #[msg("Invalid permission")]
    InvalidPermission,

    #[msg("Invalid role")]
    InvalidRole,

    #[msg("Invalid account type")]
    InvalidAccountType,

    #[msg("Product already approved")]
    ProductAlreadyApproved,

    #[msg("Product already revoked")]
    ProductAlreadyRevoked,
}
