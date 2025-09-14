use anchor_lang::{prelude::*, system_program};
use anchor_spl::token::{self, initialize_account3, InitializeAccount3, TokenAccount};

/// Create custom pda token account
pub fn create_token_account<'info>(
    authority: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    token_account: &AccountInfo<'info>,
    mint_account: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    token_program: &AccountInfo<'info>,
    signer: &[&[&[u8]]],
) -> Result<()> {
    let space = TokenAccount::LEN;
    let lamports = Rent::get()?.minimum_balance(space);

    let create_account_cpi_ctx = CpiContext::new_with_signer(
        system_program.to_account_info(),
        system_program::CreateAccount {
            from: payer.to_account_info(),
            to: token_account.to_account_info(),
        },
        signer,
    );
    system_program::create_account(
        create_account_cpi_ctx,
        lamports,
        space as u64,
        token_program.key,
    )?;

    let initialize_account_cpi_ctx = CpiContext::new(
        token_program.to_account_info(),
        InitializeAccount3 {
            account: token_account.to_account_info(),
            mint: mint_account.to_account_info(),
            authority: authority.to_account_info(),
        },
    );
    initialize_account3(initialize_account_cpi_ctx)
}

/// Transfer sol to wsol account and sync
pub fn transfer_sol_to_wsol<'info>(
    payer: &AccountInfo<'info>,
    wsol: &AccountInfo<'info>,
    amount: u64,
    system_program: &AccountInfo<'info>,
    token_program: &AccountInfo<'info>,
) -> Result<()> {
    let transfer_sol_cpi_ctx = CpiContext::new(
        system_program.to_account_info(),
        system_program::Transfer {
            from: payer.to_account_info(),
            to: wsol.to_account_info(),
        },
    );
    system_program::transfer(transfer_sol_cpi_ctx, amount)?;

    let sync_wsol_cpi_ctx = CpiContext::new(
        token_program.to_account_info(),
        token::SyncNative {
            account: wsol.to_account_info(),
        },
    );
    token::sync_native(sync_wsol_cpi_ctx)?;

    Ok(())
}

/// Transfer wsol and close
pub fn transfer_wsol_and_close<'info>(
    payer: &AccountInfo<'info>,
    from_wsol: &AccountInfo<'info>,
    to_wsol: &AccountInfo<'info>,
    amount: u64,
    token_program: &AccountInfo<'info>,
    signer: &[&[&[u8]]],
) -> Result<()> {
    let transfer_wsol_cpi_ctx = CpiContext::new_with_signer(
        token_program.to_account_info(),
        token::Transfer {
            from: from_wsol.to_account_info(),
            to: to_wsol.to_account_info(),
            authority: from_wsol.to_account_info(),
        },
        signer,
    );
    token::transfer(transfer_wsol_cpi_ctx, amount)?;

    let close_wsol_cpi_ctx = CpiContext::new(
        token_program.to_account_info(),
        token::CloseAccount {
            account: to_wsol.to_account_info(),
            destination: payer.to_account_info(),
            authority: payer.to_account_info(),
        },
    );
    token::close_account(close_wsol_cpi_ctx)?;

    Ok(())
}
