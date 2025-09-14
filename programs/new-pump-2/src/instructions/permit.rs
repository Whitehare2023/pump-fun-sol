use crate::{
    error::ErrorCode,
    state::{CurveInfo, QuoteTokenInfo},
    BONDING_CURVE_SEED, QUOTE_TOKEN_INFO_SEED,
};
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

#[derive(Accounts)]
pub struct Permit<'info> {
    #[account(
        mut,
        constraint = user.key() == bonding_curve.creator @ ErrorCode::InvalidCreator,
    )]
    pub user: Signer<'info>,

    pub quote_mint: Account<'info, Mint>,
    /// ensure quote mint is legible
    #[account(
        seeds = [QUOTE_TOKEN_INFO_SEED.as_bytes(), quote_mint.key().as_ref()],
        bump = quote_info.bump,
    )]
    pub quote_info: Account<'info, QuoteTokenInfo>,

    pub base_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [BONDING_CURVE_SEED.as_bytes(), quote_mint.key().as_ref(), base_mint.key().as_ref()],
        bump = bonding_curve.bump,
    )]
    pub bonding_curve: Account<'info, CurveInfo>,
}

impl<'info> Permit<'info> {
    pub fn handler(ctx: Context<Permit>) -> Result<()> {
        let bonding_curve = &mut ctx.accounts.bonding_curve;
        // let quote_info = &ctx.accounts.quote_info;
        bonding_curve.is_launch_permitted = true;

        if bonding_curve.quote_balance >= bonding_curve.target {
            bonding_curve.is_on_raydium = true;
        }

        Ok(())
    }
}
