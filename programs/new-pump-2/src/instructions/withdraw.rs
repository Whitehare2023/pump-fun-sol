use crate::{
    error::ErrorCode,
    state::{CurveInfo, ProgramConfig, QuoteTokenInfo, WithdrawEvent},
    utils::token::transfer_wsol_and_close,
    BONDING_CURVE_BASE_SEED, BONDING_CURVE_QUOTE_SEED, BONDING_CURVE_SEED, PROGRAM_CONFIG_SEED,
    QUOTE_TOKEN_INFO_SEED,
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, spl_token::native_mint, Mint, Token, TokenAccount},
};

#[event_cpi]
#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        constraint = platform.key() == program_config.platform @ ErrorCode::InvalidPlatform
    )]
    pub platform: Signer<'info>,

    #[account(
        seeds = [PROGRAM_CONFIG_SEED.as_bytes()],
        bump = program_config.bump
    )]
    pub program_config: Account<'info, ProgramConfig>,

    pub quote_mint: Box<Account<'info, Mint>>,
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
    #[account(
        mut,
        seeds = [BONDING_CURVE_QUOTE_SEED.as_bytes(), bonding_curve.key().as_ref()],
        bump = bonding_curve.quote_bump,
    )]
    pub bonding_curve_quote: Box<Account<'info, TokenAccount>>,
    #[account(
        mut,
        seeds = [BONDING_CURVE_BASE_SEED.as_bytes(), bonding_curve.key().as_ref()],
        bump = bonding_curve.base_bump,
    )]
    pub bonding_curve_base: Box<Account<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = platform,
        associated_token::mint = quote_mint,
        associated_token::authority = platform
    )]
    pub platform_quote_account: Box<Account<'info, TokenAccount>>,
    #[account(
        init_if_needed,
        payer = platform,
        associated_token::mint = base_mint,
        associated_token::authority = platform
    )]
    pub platform_base_account: Box<Account<'info, TokenAccount>>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl<'info> Withdraw<'info> {
    pub fn handler(ctx: Context<Withdraw>) -> Result<()> {
        let bonding_curve = &mut ctx.accounts.bonding_curve;
        let quote_mint = ctx.accounts.quote_mint.as_ref();

        // check is_on_raydium flag
        require!(
            bonding_curve.is_on_raydium == true,
            ErrorCode::OnBondingCurve
        );

        // transfer all quote tokens to platform
        let quote_signer: &[&[&[u8]]] = &[&[
            BONDING_CURVE_QUOTE_SEED.as_bytes(),
            bonding_curve.to_account_info().key.as_ref(),
            &[bonding_curve.quote_bump],
        ]];
        let quote_amount = ctx.accounts.bonding_curve_quote.amount;
        if quote_mint.key() == native_mint::id() {
            transfer_wsol_and_close(
                &&ctx.accounts.platform.to_account_info(),
                &ctx.accounts.bonding_curve_quote.to_account_info(),
                &ctx.accounts.platform_quote_account.to_account_info(),
                quote_amount,
                &ctx.accounts.token_program.to_account_info(),
                quote_signer,
            )?;
        } else {
            let transfer_quote_cpi_ctx = CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                token::Transfer {
                    from: ctx.accounts.bonding_curve_quote.to_account_info(),
                    to: ctx.accounts.platform_quote_account.to_account_info(),
                    authority: ctx.accounts.bonding_curve_quote.to_account_info(),
                },
                quote_signer,
            );
            token::transfer(transfer_quote_cpi_ctx, quote_amount)?;
        }

        // close bonding_curve_quote account
        let close_quote_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::CloseAccount {
                account: ctx.accounts.bonding_curve_quote.to_account_info(),
                destination: ctx.accounts.platform.to_account_info(),
                authority: ctx.accounts.bonding_curve_quote.to_account_info(),
            },
            quote_signer,
        );
        token::close_account(close_quote_cpi_ctx)?;

        // transfer all base tokens to platform
        let base_amount = ctx.accounts.bonding_curve_base.amount;
        let base_signer: &[&[&[u8]]] = &[&[
            BONDING_CURVE_BASE_SEED.as_bytes(),
            bonding_curve.to_account_info().key.as_ref(),
            &[bonding_curve.base_bump],
        ]];
        let transfer_base_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::Transfer {
                from: ctx.accounts.bonding_curve_base.to_account_info(),
                to: ctx.accounts.platform_base_account.to_account_info(),
                authority: ctx.accounts.bonding_curve_base.to_account_info(),
            },
            base_signer,
        );
        token::transfer(transfer_base_cpi_ctx, base_amount)?;

        // close bonding_curve_base account
        let close_base_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::CloseAccount {
                account: ctx.accounts.bonding_curve_base.to_account_info(),
                destination: ctx.accounts.platform.to_account_info(),
                authority: ctx.accounts.bonding_curve_base.to_account_info(),
            },
            base_signer,
        );
        token::close_account(close_base_cpi_ctx)?;

        // close bonding_curve
        bonding_curve.close(ctx.accounts.platform.to_account_info())?;

        emit_cpi!(WithdrawEvent {
            quote_mint: ctx.accounts.quote_mint.key(),
            base_mint: ctx.accounts.base_mint.key(),
            quote_amount,
            base_amount,
            timestamp: Clock::get()?.unix_timestamp as u64,
        });

        emit!(WithdrawEvent {
            quote_mint: ctx.accounts.quote_mint.key(),
            base_mint: ctx.accounts.base_mint.key(),
            quote_amount,
            base_amount,
            timestamp: Clock::get()?.unix_timestamp as u64,
        });

        Ok(())
    }
}
