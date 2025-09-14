use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid admin.")]
    InvalidAdmin,
    #[msg("Invalid parameters.")]
    InvalidParameters,
    #[msg("Invalid input update param.")]
    InvalidInputUpdateParam,
    #[msg("Quote token is deleted.")]
    QuoteTokenDeleted,
    #[msg("Invalid input supply.")]
    InvalidInputSupply,
    #[msg("This token is on the raydium, please swap on the raydium")]
    OnRaydium,
    #[msg("Exceeds desired slippage limit")]
    ExceededSlippage,
    #[msg("Not enough tokens to sell")]
    NotEnoughTokens,
    #[msg("Invalid creator")]
    InvalidCreator,
    #[msg("Invalid platform")]
    InvalidPlatform,
    #[msg("This token is on the bonding curve.")]
    OnBondingCurve,
    #[msg("Invalid fee bps.")]
    InvalidFeeBps,
}
