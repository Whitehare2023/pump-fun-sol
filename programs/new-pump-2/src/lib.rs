pub mod constants;
pub mod error;
pub mod formula;
pub mod instructions;
pub mod state;
pub mod utils;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
// pub use state::*;

declare_id!("3uYAyGaLCPnd6KuRfrvuzgKRoqS62vk11QY6LZsbpapP");

#[program]
pub mod new_pump_2 {
    use super::*;

    /// Initialize program config
    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        args: InitializeConfigArgs,
    ) -> Result<()> {
        initialize_config::InitializeConfig::handler(ctx, args)
    }

    /// Update program config
    pub fn update_config(ctx: Context<UpdateConfig>, args: UpdateConfigArgs) -> Result<()> {
        update_config::UpdateConfig::handler(ctx, args)
    }

    /// Add new quote token
    pub fn add_quote_token(ctx: Context<AddQuoteToken>) -> Result<()> {
        add_quote_token::AddQuoteToken::handler(ctx)
    }

    /// Update quote token
    pub fn update_quote_token(
        ctx: Context<UpdateQuoteToken>,
        args: UpdateQuoteTokenArgs,
    ) -> Result<()> {
        update_quote_token::UpdateQuoteToken::handler(ctx, args)
    }

    /// Creator creates new token
    pub fn create(ctx: Context<Create>, args: CreateArgs) -> Result<()> {
        create::Create::handler(ctx, args)
    }

    /// Buy token on the bonding curve
    pub fn buy(ctx: Context<Buy>, args: BuyArgs) -> Result<()> {
        buy::Buy::handler(ctx, args)
    }

    /// Sell token on the bonding curve
    pub fn sell(ctx: Context<Sell>, args: SellArgs) -> Result<()> {
        sell::Sell::handler(ctx, args)
    }

    /// Creator permits launching when token is set
    pub fn permit(ctx: Context<Permit>) -> Result<()> {
        permit::Permit::handler(ctx)
    }

    /// Withdraw liquidity of bonding curve
    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        withdraw::Withdraw::handler(ctx)
    }

    /// Collect create fee
    pub fn collect_create_fee(ctx: Context<CollectCreateFee>, collect_amount: u64) -> Result<()> {
        collect_create_fee::CollectCreateFee::handler(ctx, collect_amount)
    }

    /// Collect trade fee
    pub fn collect_trade_fee(ctx: Context<CollectTradeFee>, collect_amount: u64) -> Result<()> {
        collect_trade_fee::CollectTradeFee::handler(ctx, collect_amount)
    }
}
