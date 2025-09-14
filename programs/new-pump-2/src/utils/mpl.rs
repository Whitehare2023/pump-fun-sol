use anchor_lang::prelude::*;
use mpl_token_metadata::{instructions, types, ID as mpl_metadata_id};
use solana_program::program::invoke_signed;

pub struct Metadata;

impl anchor_lang::Id for Metadata {
    fn id() -> Pubkey {
        mpl_metadata_id
    }
}

#[derive(Accounts)]
pub struct CreateMetadataAccountsV3cpi<'info> {
    /// CHECK:
    pub metadata: AccountInfo<'info>,
    /// CHECK:
    pub mint: AccountInfo<'info>,
    /// CHECK:
    pub mint_authority: AccountInfo<'info>,
    /// CHECK:
    pub payer: AccountInfo<'info>,
    /// CHECK:
    pub update_authority: AccountInfo<'info>,
    /// CHECK:
    pub system_program: AccountInfo<'info>,
}

pub fn create_metadata_accounts_v3<'info>(
    ctx: CpiContext<'_, '_, '_, 'info, CreateMetadataAccountsV3cpi<'info>>,
    data: types::DataV2,
    is_mutable: bool,
    update_authority_is_signer: bool,
    collection_details: Option<types::CollectionDetails>,
) -> Result<()> {
    let ix = instructions::CreateMetadataAccountV3 {
        metadata: ctx.accounts.metadata.key(),
        mint: ctx.accounts.mint.key(),
        mint_authority: ctx.accounts.mint_authority.key(),
        payer: ctx.accounts.payer.key(),
        update_authority: (
            ctx.accounts.update_authority.key(),
            update_authority_is_signer,
        ),
        system_program: ctx.accounts.system_program.key(),
        rent: None,
    }
    .instruction(instructions::CreateMetadataAccountV3InstructionArgs {
        data,
        is_mutable,
        collection_details,
    });

    invoke_signed(
        &ix,
        &ToAccountInfos::to_account_infos(&ctx),
        ctx.signer_seeds,
    )
    .map_err(Into::into)
}
