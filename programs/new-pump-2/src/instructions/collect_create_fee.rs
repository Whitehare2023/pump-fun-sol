use crate::{error::ErrorCode, state::ProgramConfig, FEE_RECIPIENT, PROGRAM_CONFIG_SEED};
use anchor_lang::{prelude::*, system_program};

#[derive(Accounts)]
pub struct CollectCreateFee<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        seeds = [PROGRAM_CONFIG_SEED.as_bytes()],
        bump = program_config.bump,
        has_one = admin @ ErrorCode::InvalidAdmin
    )]
    pub program_config: Account<'info, ProgramConfig>,
    /// CHECK: fee recipient account
    #[account(
        mut,
        seeds = [FEE_RECIPIENT.as_bytes()],
        bump = program_config.fee_recipient_bump,
    )]
    pub fee_recipient: UncheckedAccount<'info>,

    /// CHECK: acceptor account to accept fee
    #[account(mut)]
    pub acceptor: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> CollectCreateFee<'info> {
    pub fn handler(ctx: Context<CollectCreateFee>, collect_amount: u64) -> Result<()> {
        let program_config = &ctx.accounts.program_config;
        let fee_recipient_signer: &[&[&[u8]]] = &[&[
            FEE_RECIPIENT.as_bytes(),
            &[program_config.fee_recipient_bump],
        ]];
        let transfer_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.fee_recipient.to_account_info(),
                to: ctx.accounts.acceptor.to_account_info(),
            },
            fee_recipient_signer,
        );
        system_program::transfer(transfer_cpi_ctx, collect_amount)?;

        Ok(())
    }
}
