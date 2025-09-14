use crate::{
    error::ErrorCode,
    state::{CreateEvent, CurveInfo, ProgramConfig, QuoteTokenInfo},
    utils::{
        mpl::{create_metadata_accounts_v3, CreateMetadataAccountsV3cpi, Metadata},
        token::create_token_account,
    },
    BONDING_CURVE_BASE_SEED, BONDING_CURVE_QUOTE_SEED, BONDING_CURVE_SEED, FEE_RECIPIENT,
    PROGRAM_CONFIG_SEED, QUOTE_TOKEN_INFO_SEED,
};
use anchor_lang::{prelude::*, system_program};
use anchor_spl::token::{
    self, set_authority, spl_token::instruction::AuthorityType, Mint, MintTo, SetAuthority, Token,
};
use mpl_token_metadata::{accounts, types};

#[derive(AnchorDeserialize, AnchorSerialize, Clone)]
pub struct CreateArgs {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub supply: u64,
    pub target: u64,
    pub init_virtual_quote_reserves: u64,
    pub init_virtual_base_reserves: u64,
    pub fee_bps: u64,
}

#[event_cpi]
#[derive(Accounts)]
pub struct Create<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds = [PROGRAM_CONFIG_SEED.as_bytes()],
        bump = program_config.bump
    )]
    pub program_config: Account<'info, ProgramConfig>,
    /// CHECK: fee recipient account of buy and sell
    #[account(
        mut,
        seeds = [FEE_RECIPIENT.as_bytes()],
        bump = program_config.fee_recipient_bump,
    )]
    pub fee_recipient: UncheckedAccount<'info>,

    pub quote_mint: Account<'info, Mint>,
    /// ensure quote mint is legible
    #[account(
        seeds = [QUOTE_TOKEN_INFO_SEED.as_bytes(), quote_mint.key().as_ref()],
        bump = quote_info.bump,
    )]
    pub quote_info: Account<'info, QuoteTokenInfo>,

    #[account(
        init,
        payer = user,
        mint::decimals = 6,
        mint::authority = base_mint,
    )]
    pub base_mint: Account<'info, Mint>,
    /// CHECK: metadata account of base mint
    #[account(
        mut,
        address = accounts::Metadata::find_pda(&base_mint.key()).0,
    )]
    pub metadata: UncheckedAccount<'info>,

    #[account(
        init,
        seeds = [BONDING_CURVE_SEED.as_bytes(), quote_mint.key().as_ref(), base_mint.key().as_ref()],
        bump,
        payer = user,
        space = 8 + CurveInfo::LEN
    )]
    pub bonding_curve: Account<'info, CurveInfo>,
    /// CHECK: quote tokens stored in bonding curve
    #[account(
        mut,
        seeds = [BONDING_CURVE_QUOTE_SEED.as_bytes(), bonding_curve.key().as_ref()],
        bump
    )]
    pub bonding_curve_quote: UncheckedAccount<'info>,
    /// CHECK: base tokens stored in bonding curve
    #[account(
        mut,
        seeds = [BONDING_CURVE_BASE_SEED.as_bytes(), bonding_curve.key().as_ref()],
        bump
    )]
    pub bonding_curve_base: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub token_metadata_program: Program<'info, Metadata>,
}

impl<'info> Create<'info> {
    pub fn handler(ctx: Context<Create>, args: CreateArgs) -> Result<()> {
        let program_config = &ctx.accounts.program_config;
        let quote_info = &ctx.accounts.quote_info;

        // check if quote token is deleted
        require!(quote_info.is_deleted == false, ErrorCode::QuoteTokenDeleted);

        // check fee_bps is valid
        require!(
            100 <= args.fee_bps && args.fee_bps <= 5000,
            ErrorCode::InvalidFeeBps
        );

        // transfer create fee
        let transfer_fee_cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.user.to_account_info(),
                to: ctx.accounts.fee_recipient.to_account_info(),
            },
        );
        system_program::transfer(transfer_fee_cpi_ctx, program_config.create_fee)?;

        // store bonding curve info
        ctx.accounts.bonding_curve.set_inner(CurveInfo {
            bump: ctx.bumps.bonding_curve,
            quote_bump: ctx.bumps.bonding_curve_quote,
            base_bump: ctx.bumps.bonding_curve_base,
            creator: ctx.accounts.user.key(),
            target: args.target,
            init_virtual_base_reserves: args.init_virtual_base_reserves,
            init_virtual_quote_reserves: args.init_virtual_quote_reserves,
            fee_bps: args.fee_bps,
            quote_balance: 0,
            base_supply: 0,
            is_launch_permitted: false,
            is_on_raydium: false,
        });

        // create metadata for mint
        let data_v2 = types::DataV2 {
            name: args.name.clone(),
            symbol: args.symbol.clone(),
            uri: args.uri.clone(),
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        };
        let create_metadata_cpi_ctx = CpiContext::new(
            ctx.accounts.token_metadata_program.to_account_info(),
            CreateMetadataAccountsV3cpi {
                metadata: ctx.accounts.metadata.to_account_info(),
                mint: ctx.accounts.base_mint.to_account_info(),
                mint_authority: ctx.accounts.base_mint.to_account_info(),
                payer: ctx.accounts.user.to_account_info(),
                update_authority: ctx.accounts.base_mint.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
            },
        );
        create_metadata_accounts_v3(create_metadata_cpi_ctx, data_v2, true, true, None)?;

        let bonding_curve = &ctx.accounts.bonding_curve;
        // create bonding curve quote token account
        let quote_signer: &[&[&[u8]]] = &[&[
            BONDING_CURVE_QUOTE_SEED.as_bytes(),
            bonding_curve.to_account_info().key.as_ref(),
            &[ctx.bumps.bonding_curve_quote],
        ]];
        create_token_account(
            &ctx.accounts.bonding_curve_quote.to_account_info(),
            &ctx.accounts.user.to_account_info(),
            &ctx.accounts.bonding_curve_quote.to_account_info(),
            &ctx.accounts.quote_mint.to_account_info(),
            &ctx.accounts.system_program.to_account_info(),
            &ctx.accounts.token_program.to_account_info(),
            quote_signer,
        )?;

        // create bonding curve base token account
        let base_signer: &[&[&[u8]]] = &[&[
            BONDING_CURVE_BASE_SEED.as_bytes(),
            bonding_curve.to_account_info().key.as_ref(),
            &[ctx.bumps.bonding_curve_base],
        ]];
        create_token_account(
            &ctx.accounts.bonding_curve_base.to_account_info(),
            &ctx.accounts.user.to_account_info(),
            &ctx.accounts.bonding_curve_base.to_account_info(),
            &ctx.accounts.base_mint.to_account_info(),
            &ctx.accounts.system_program.to_account_info(),
            &ctx.accounts.token_program.to_account_info(),
            base_signer,
        )?;

        // mint base token to bonding curve base account at specific supply
        let base_supply = args.supply;
        require!(
            program_config.base_min_supply <= base_supply
                && base_supply <= program_config.base_max_supply,
            ErrorCode::InvalidInputSupply
        );
        let mint_to_cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.base_mint.to_account_info(),
                to: ctx.accounts.bonding_curve_base.to_account_info(),
                authority: ctx.accounts.base_mint.to_account_info(),
            },
        );
        token::mint_to(mint_to_cpi_ctx, base_supply)?;

        // close base mint authority
        let set_authority_cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            SetAuthority {
                current_authority: ctx.accounts.base_mint.to_account_info(),
                account_or_mint: ctx.accounts.base_mint.to_account_info(),
            },
        );
        set_authority(set_authority_cpi_ctx, AuthorityType::MintTokens, None)?;

        emit_cpi!(CreateEvent {
            user: ctx.accounts.user.key(),
            quote_mint: ctx.accounts.quote_mint.key(),
            base_mint: ctx.accounts.base_mint.key(),
            name: args.name.clone(),
            symbol: args.symbol.clone(),
            uri: args.uri.clone(),
            bonding_curve: ctx.accounts.bonding_curve.key(),
            supply: args.supply,
            target: args.target,
            init_virtual_quote_reserves: args.init_virtual_quote_reserves,
            init_virtual_base_reserves: args.init_virtual_base_reserves,
            fee_bps: args.fee_bps,
        });

        emit!(CreateEvent {
            user: ctx.accounts.user.key(),
            quote_mint: ctx.accounts.quote_mint.key(),
            base_mint: ctx.accounts.base_mint.key(),
            name: args.name,
            symbol: args.symbol,
            uri: args.uri,
            bonding_curve: ctx.accounts.bonding_curve.key(),
            supply: args.supply,
            target: args.target,
            init_virtual_quote_reserves: args.init_virtual_quote_reserves,
            init_virtual_base_reserves: args.init_virtual_base_reserves,
            fee_bps: args.fee_bps,
        });

        Ok(())
    }
}
