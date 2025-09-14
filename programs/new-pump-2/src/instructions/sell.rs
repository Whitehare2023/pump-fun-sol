use crate::{
    error::ErrorCode,
    formula::PumpFormula,
    state::{CurveInfo, QuoteTokenInfo, TradeEvent},
    utils::token::transfer_wsol_and_close,
    BONDING_CURVE_BASE_SEED, BONDING_CURVE_QUOTE_SEED, BONDING_CURVE_SEED,
    FEE_RECIPIENT_QUOTE_SEED, QUOTE_TOKEN_INFO_SEED,
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, spl_token::native_mint, Mint, Token, TokenAccount},
};

#[derive(AnchorDeserialize, AnchorSerialize, Clone)]
pub struct SellArgs {
    pub base_cost: u64,
    pub min_quote_amount: u64,
}

#[event_cpi]
#[derive(Accounts)]
pub struct Sell<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub quote_mint: Box<Account<'info, Mint>>,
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
    pub fee_recipient_quote: Box<Account<'info, TokenAccount>>,

    pub base_mint: Box<Account<'info, Mint>>,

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
        payer = user,
        associated_token::mint = quote_mint,
        associated_token::authority = user
    )]
    pub user_quote_account: Box<Account<'info, TokenAccount>>,
    #[account(
        mut,
        associated_token::mint = base_mint,
        associated_token::authority = user
    )]
    pub user_base_account: Box<Account<'info, TokenAccount>>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl<'info> Sell<'info> {
    pub fn handler(ctx: Context<Sell>, args: SellArgs) -> Result<()> {
        // let quote_info = &ctx.accounts.quote_info;
        let bonding_curve = &mut ctx.accounts.bonding_curve;
        let base_supply = bonding_curve.base_supply;
        let quote_balance = bonding_curve.quote_balance;
        let quote_mint = ctx.accounts.quote_mint.as_ref();

        // check is_on_raydium flag
        require!(bonding_curve.is_on_raydium == false, ErrorCode::OnRaydium);

        // check if base_const is valid
        require_gte!(base_supply - args.base_cost, 0, ErrorCode::NotEnoughTokens);

        // transfer base token from user to bonding_curve_base
        let transfer_base_cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::Transfer {
                from: ctx.accounts.user_base_account.to_account_info(),
                to: ctx.accounts.bonding_curve_base.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        );
        token::transfer(transfer_base_cpi_ctx, args.base_cost)?;

        // calculate quote token get amount
        let curve_formula = PumpFormula {
            init_virtual_quote_reserves: bonding_curve.init_virtual_quote_reserves,
            init_virtual_base_reserves: bonding_curve.init_virtual_base_reserves,
        };
        let destination_quote_amount = curve_formula
            .sell(base_supply, quote_balance, args.base_cost)
            .unwrap();

        // calculate fee amount
        let fee_quote_amount = destination_quote_amount
            .checked_mul(bonding_curve.fee_bps)
            .unwrap()
            .checked_div(10_000)
            .unwrap();
        // calculate actual quote amount
        let actual_quote_amount = destination_quote_amount
            .checked_sub(fee_quote_amount)
            .unwrap();

        // check slippage
        require_gte!(
            actual_quote_amount,
            args.min_quote_amount,
            ErrorCode::ExceededSlippage
        );

        // transfer quote fee to fee_recipient_quote
        let quote_signer: &[&[&[u8]]] = &[&[
            BONDING_CURVE_QUOTE_SEED.as_bytes(),
            bonding_curve.to_account_info().key.as_ref(),
            &[bonding_curve.quote_bump],
        ]];
        let transfer_fee_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::Transfer {
                from: ctx.accounts.bonding_curve_quote.to_account_info(),
                to: ctx.accounts.fee_recipient_quote.to_account_info(),
                authority: ctx.accounts.bonding_curve_quote.to_account_info(),
            },
            quote_signer,
        );
        token::transfer(transfer_fee_cpi_ctx, fee_quote_amount)?;

        // transfer actual_quote_amount to user_quote_account
        if quote_mint.key() == native_mint::id() {
            transfer_wsol_and_close(
                &ctx.accounts.user.to_account_info(),
                &ctx.accounts.bonding_curve_quote.to_account_info(),
                &ctx.accounts.user_quote_account.to_account_info(),
                actual_quote_amount,
                &ctx.accounts.token_program.to_account_info(),
                quote_signer,
            )?;
        } else {
            let transfer_quote_cpi_ctx = CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                token::Transfer {
                    from: ctx.accounts.bonding_curve_quote.to_account_info(),
                    to: ctx.accounts.user_quote_account.to_account_info(),
                    authority: ctx.accounts.bonding_curve_quote.to_account_info(),
                },
                quote_signer,
            );
            token::transfer(transfer_quote_cpi_ctx, actual_quote_amount)?;
        }

        // update quote balance and base supply
        bonding_curve.quote_balance = quote_balance.checked_sub(destination_quote_amount).unwrap();
        bonding_curve.base_supply = base_supply.checked_sub(args.base_cost).unwrap();

        let new_quote_balance = bonding_curve.quote_balance;
        let new_base_supply = bonding_curve.base_supply;

        emit_cpi!(TradeEvent {
            quote_mint: ctx.accounts.quote_mint.key(),
            base_mint: ctx.accounts.base_mint.key(),
            quote_amount: destination_quote_amount,
            base_amount: args.base_cost,
            is_buy: false,
            user: ctx.accounts.user.key(),
            timestamp: Clock::get()?.unix_timestamp as u64,
            virtual_quote_reserves: bonding_curve.init_virtual_quote_reserves + new_quote_balance,
            virtual_base_reserves: bonding_curve.init_virtual_base_reserves - new_base_supply,
        });

        emit!(TradeEvent {
            quote_mint: ctx.accounts.quote_mint.key(),
            base_mint: ctx.accounts.base_mint.key(),
            quote_amount: destination_quote_amount,
            base_amount: args.base_cost,
            is_buy: false,
            user: ctx.accounts.user.key(),
            timestamp: Clock::get()?.unix_timestamp as u64,
            virtual_quote_reserves: bonding_curve.init_virtual_quote_reserves + new_quote_balance,
            virtual_base_reserves: bonding_curve.init_virtual_base_reserves - new_base_supply,
        });

        Ok(())
    }
}
