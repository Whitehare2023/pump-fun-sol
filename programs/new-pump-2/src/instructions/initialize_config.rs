use crate::{state::ProgramConfig, FEE_RECIPIENT, PROGRAM_CONFIG_SEED};
use anchor_lang::{prelude::*, system_program};

#[derive(AnchorDeserialize, AnchorSerialize, Clone)]
pub struct InitializeConfigArgs {
    pub platform: Pubkey,
    pub base_min_supply: u64,
    pub base_max_supply: u64,
    pub create_fee: u64,
}

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        seeds = [PROGRAM_CONFIG_SEED.as_bytes()],
        bump,
        payer = admin,
        space = 8 + ProgramConfig::LEN
    )]
    pub program_config: Account<'info, ProgramConfig>,

    /// CHECK: fee recipient account of buy and sell
    #[account(
        mut,
        seeds = [FEE_RECIPIENT.as_bytes()],
        bump,
    )]
    pub fee_recipient: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializeConfig<'info> {
    pub fn handler(ctx: Context<InitializeConfig>, args: InitializeConfigArgs) -> Result<()> {
        ctx.accounts.program_config.set_inner(ProgramConfig {
            bump: ctx.bumps.program_config,
            fee_recipient_bump: ctx.bumps.fee_recipient,
            admin: ctx.accounts.admin.key(),
            platform: args.platform,
            base_min_supply: args.base_min_supply,
            base_max_supply: args.base_max_supply,
            create_fee: args.create_fee,
        });

        let fee_recipient_signer: &[&[&[u8]]] =
            &[&[FEE_RECIPIENT.as_bytes(), &[ctx.bumps.fee_recipient]]];
        let create_account_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            system_program::CreateAccount {
                from: ctx.accounts.admin.to_account_info(),
                to: ctx.accounts.fee_recipient.to_account_info(),
            },
            fee_recipient_signer,
        );
        system_program::create_account(create_account_cpi_ctx, 0, 0, &system_program::ID)?;

        Ok(())
    }
}
