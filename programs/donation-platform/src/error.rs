use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the counter authority can update this counter")]
    Unauthorized,
    #[msg("invalid value for timestamp")]
    InvalidTimestamp,
    #[msg("Invalid amount for goal")]
    InvalidAmount,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Timestamp not yet reached")]
    ActionNotYetAvailable,
    #[msg("Funds have already been claimed")]
    AlreadyClaimed,
}
