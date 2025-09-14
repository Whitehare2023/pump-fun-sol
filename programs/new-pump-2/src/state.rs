use anchor_lang::prelude::*;

#[account]
pub struct ProgramConfig {
    pub bump: u8,
    pub fee_recipient_bump: u8,
    pub admin: Pubkey,
    pub platform: Pubkey,
    pub base_min_supply: u64,
    pub base_max_supply: u64,
    pub create_fee: u64,
}

impl ProgramConfig {
    pub const LEN: usize = 1 + 1 + 32 + 32 + 8 + 8 + 8;
}

#[account]
pub struct QuoteTokenInfo {
    pub bump: u8,
    pub fee_recipient_quote_bump: u8,
    // pub target: u64,
    // pub default_init_virtual_quote_reserves: u64,
    // pub default_init_virtual_base_reserves: u64,
    pub is_deleted: bool,
}

impl QuoteTokenInfo {
    pub const LEN: usize = 1 + 1 + 1;
}

#[account]
pub struct CurveInfo {
    pub bump: u8,
    pub quote_bump: u8,
    pub base_bump: u8,
    pub creator: Pubkey,
    pub target: u64,
    pub init_virtual_quote_reserves: u64,
    pub init_virtual_base_reserves: u64,
    pub fee_bps: u64,
    pub quote_balance: u64,
    pub base_supply: u64,
    pub is_launch_permitted: bool,
    pub is_on_raydium: bool,
}

impl CurveInfo {
    pub const LEN: usize = 1 + 1 + 1 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 1 + 1;
}

#[event]
pub struct CreateEvent {
    pub user: Pubkey,
    pub quote_mint: Pubkey,
    pub base_mint: Pubkey,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub bonding_curve: Pubkey,
    pub supply: u64,
    pub target: u64,
    pub init_virtual_quote_reserves: u64,
    pub init_virtual_base_reserves: u64,
    pub fee_bps: u64,
}

#[event]
pub struct TradeEvent {
    pub quote_mint: Pubkey,
    pub base_mint: Pubkey,
    pub quote_amount: u64,
    pub base_amount: u64,
    pub is_buy: bool,
    pub user: Pubkey,
    pub timestamp: u64,
    pub virtual_quote_reserves: u64,
    pub virtual_base_reserves: u64,
}

#[event]
pub struct WithdrawEvent {
    pub quote_mint: Pubkey,
    pub base_mint: Pubkey,
    pub quote_amount: u64,
    pub base_amount: u64,
    pub timestamp: u64,
}
