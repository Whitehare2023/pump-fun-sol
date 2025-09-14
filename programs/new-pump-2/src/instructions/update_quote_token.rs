use crate::{
    error::ErrorCode,
    state::{ProgramConfig, QuoteTokenInfo},
    PROGRAM_CONFIG_SEED, QUOTE_TOKEN_INFO_SEED,
};
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

#[derive(AnchorDeserialize, AnchorSerialize, Clone)]
pub struct UpdateQuoteTokenArgs {
    pub param: u8,
    pub value: u64,
}

#[derive(Accounts)]
pub struct UpdateQuoteToken<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        seeds = [PROGRAM_CONFIG_SEED.as_bytes()],
        bump = program_config.bump,
        has_one = admin @ ErrorCode::InvalidAdmin
    )]
    pub program_config: Account<'info, ProgramConfig>,

    pub quote_mint: Account<'info, Mint>,
    #[account(
        mut,
        seeds = [QUOTE_TOKEN_INFO_SEED.as_bytes(), quote_mint.key().as_ref()],
        bump = quote_info.bump,
    )]
    pub quote_info: Account<'info, QuoteTokenInfo>,
}

impl<'info> UpdateQuoteToken<'info> {
    pub fn handler(ctx: Context<UpdateQuoteToken>, args: UpdateQuoteTokenArgs) -> Result<()> {
        let quote_info = &mut ctx.accounts.quote_info;
        let match_param = Some(args.param);
        match match_param {
            // Some(0) => quote_info.target = args.value,
            // Some(1) => quote_info.default_init_virtual_quote_reserves = args.value,
            // Some(2) => quote_info.default_init_virtual_base_reserves = args.value,
            Some(0) => quote_info.is_deleted = true,
            _ => return err!(ErrorCode::InvalidInputUpdateParam),
        }

        Ok(())
    }
}
