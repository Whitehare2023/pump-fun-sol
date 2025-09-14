use crate::{error::ErrorCode, state::ProgramConfig, PROGRAM_CONFIG_SEED};
use anchor_lang::prelude::*;

#[derive(AnchorDeserialize, AnchorSerialize, Clone)]
pub struct UpdateConfigArgs {
    pub param: u8,
    pub value: u64,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [PROGRAM_CONFIG_SEED.as_bytes()],
        bump = program_config.bump,
        has_one = admin @ ErrorCode::InvalidAdmin
    )]
    pub program_config: Account<'info, ProgramConfig>,
}

impl<'info> UpdateConfig<'info> {
    pub fn handler(ctx: Context<UpdateConfig>, args: UpdateConfigArgs) -> Result<()> {
        let program_config = &mut ctx.accounts.program_config;
        let match_param = Some(args.param);
        match match_param {
            Some(0) => {
                let new_admin = ctx.remaining_accounts.iter().next().unwrap().key();
                Self::update_admin(program_config, new_admin)?;
            }
            Some(1) => {
                let new_platform = ctx.remaining_accounts.iter().next().unwrap().key();
                Self::update_platform(program_config, new_platform)?;
            }
            Some(2) => program_config.base_min_supply = args.value,
            Some(3) => program_config.base_max_supply = args.value,
            Some(4) => program_config.create_fee = args.value,
            _ => return err!(ErrorCode::InvalidInputUpdateParam),
        }

        Ok(())
    }

    fn update_admin(program_config: &mut Account<ProgramConfig>, new_admin: Pubkey) -> Result<()> {
        require_keys_neq!(new_admin, Pubkey::default(), ErrorCode::InvalidParameters);
        program_config.admin = new_admin;
        Ok(())
    }

    fn update_platform(
        program_config: &mut Account<ProgramConfig>,
        new_platform: Pubkey,
    ) -> Result<()> {
        require_keys_neq!(
            new_platform,
            Pubkey::default(),
            ErrorCode::InvalidParameters
        );
        program_config.platform = new_platform;
        Ok(())
    }
}
