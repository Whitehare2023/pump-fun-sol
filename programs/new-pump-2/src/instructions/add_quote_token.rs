use crate::{
    error::ErrorCode,
    state::{ProgramConfig, QuoteTokenInfo},
    utils::token::create_token_account,
    FEE_RECIPIENT_QUOTE_SEED, PROGRAM_CONFIG_SEED, QUOTE_TOKEN_INFO_SEED,
};
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

// #[derive(AnchorDeserialize, AnchorSerialize, Clone)]
// pub struct AddQuoteTokenArgs {
//     pub target: u64,
//     pub default_init_virtual_quote_reserves: u64,
//     pub default_init_virtual_base_reserves: u64,
// }

#[derive(Accounts)]
pub struct AddQuoteToken<'info> {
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
        init,
        seeds = [QUOTE_TOKEN_INFO_SEED.as_bytes(), quote_mint.key().as_ref()],
        bump,
        payer = admin,
        space = 8 + QuoteTokenInfo::LEN
    )]
    pub quote_info: Account<'info, QuoteTokenInfo>,
    /// CHECK: fee recipient quote token account of buy and sell
    #[account(
        mut,
        seeds = [FEE_RECIPIENT_QUOTE_SEED.as_bytes(), quote_mint.key().as_ref()],
        bump,
    )]
    pub fee_recipient_quote: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

impl<'info> AddQuoteToken<'info> {
    pub fn handler(ctx: Context<AddQuoteToken>) -> Result<()> {
        ctx.accounts.quote_info.set_inner(QuoteTokenInfo {
            bump: ctx.bumps.quote_info,
            fee_recipient_quote_bump: ctx.bumps.fee_recipient_quote,
            // target: args.target,
            // default_init_virtual_quote_reserves: args.default_init_virtual_quote_reserves,
            // default_init_virtual_base_reserves: args.default_init_virtual_base_reserves,
            is_deleted: false,
        });

        let fee_signer: &[&[&[u8]]] = &[&[
            FEE_RECIPIENT_QUOTE_SEED.as_bytes(),
            ctx.accounts.quote_mint.to_account_info().key.as_ref(),
            &[ctx.bumps.fee_recipient_quote],
        ]];
        create_token_account(
            &ctx.accounts.fee_recipient_quote.to_account_info(),
            &ctx.accounts.admin.to_account_info(),
            &ctx.accounts.fee_recipient_quote.to_account_info(),
            &ctx.accounts.quote_mint.to_account_info(),
            &ctx.accounts.system_program.to_account_info(),
            &ctx.accounts.token_program.to_account_info(),
            fee_signer,
        )?;

        Ok(())
    }
}
