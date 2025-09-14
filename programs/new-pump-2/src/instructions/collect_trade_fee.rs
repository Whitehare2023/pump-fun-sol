use crate::{
    error::ErrorCode,
    state::{ProgramConfig, QuoteTokenInfo},
    FEE_RECIPIENT_QUOTE_SEED, PROGRAM_CONFIG_SEED, QUOTE_TOKEN_INFO_SEED,
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, spl_token::native_mint, Mint, Token, TokenAccount},
};

#[derive(Accounts)]
pub struct CollectTradeFee<'info> {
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
        seeds = [QUOTE_TOKEN_INFO_SEED.as_bytes(), quote_mint.key().as_ref()],
        bump = quote_info.bump,
    )]
    pub quote_info: Account<'info, QuoteTokenInfo>,

    #[account(
        mut,
        seeds = [FEE_RECIPIENT_QUOTE_SEED.as_bytes(), quote_mint.key().as_ref()],
        bump = quote_info.fee_recipient_quote_bump,
    )]
    pub fee_recipient_quote: Account<'info, TokenAccount>,

    /// CHECK: acceptor account to accept fee
    #[account(mut)]
    pub acceptor: Signer<'info>,
    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = quote_mint,
        associated_token::authority = acceptor
    )]
    pub acceptor_quote_account: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl<'info> CollectTradeFee<'info> {
    pub fn handler(ctx: Context<CollectTradeFee>, collect_amount: u64) -> Result<()> {
        let quote_mint = &ctx.accounts.quote_mint;

        let fee_recipient_quote_signer: &[&[&[u8]]] = &[&[
            FEE_RECIPIENT_QUOTE_SEED.as_bytes(),
            quote_mint.to_account_info().key.as_ref(),
            &[ctx.accounts.quote_info.fee_recipient_quote_bump],
        ]];
        let transfer_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::Transfer {
                from: ctx.accounts.fee_recipient_quote.to_account_info(),
                to: ctx.accounts.acceptor_quote_account.to_account_info(),
                authority: ctx.accounts.fee_recipient_quote.to_account_info(),
            },
            fee_recipient_quote_signer,
        );
        token::transfer(transfer_cpi_ctx, collect_amount)?;
        if quote_mint.key() == native_mint::id() {
            let close_wsol_cpi_ctx = CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token::CloseAccount {
                    account: ctx.accounts.acceptor_quote_account.to_account_info(),
                    destination: ctx.accounts.acceptor.to_account_info(),
                    authority: ctx.accounts.acceptor.to_account_info(),
                },
            );
            token::close_account(close_wsol_cpi_ctx)?;
        }

        Ok(())
    }
}
