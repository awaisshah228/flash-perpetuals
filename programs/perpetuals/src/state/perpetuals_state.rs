//! Perpetuals global state and utility functions.

use {
    crate::{error::PerpetualsError, math},
    anchor_lang::prelude::*,
    anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer, MintTo, Burn, CloseAccount},
};

// Re-export constants from math for convenience
pub use crate::math::{
    BPS_DECIMALS, BPS_POWER, LP_DECIMALS, PRICE_DECIMALS, RATE_DECIMALS, RATE_POWER, USD_DECIMALS,
};

impl super::Perpetuals {
    pub const LEN: usize = 8 + // discriminator
        std::mem::size_of::<super::Permissions>() +
        4 + 32 * 10 + // pools vec (estimated max)
        4 + 32 * 10 + // collections vec
        std::mem::size_of::<super::VoltageMultiplier>() +
        8 * 6 + // trading_discount
        8 * 6 + // referral_rebate
        8 + // default_rebate
        8 + // inception_time
        1 + // transfer_authority_bump
        1 + // perpetuals_bump
        1 + // trade_limit
        1 + // trigger_order_limit
        4;  // rebate_limit_usd

    pub fn validate(&self) -> Result<()> {
        Ok(())
    }

    /// Gets the current on-chain time. If test_time is set (for testing), returns that instead.
    pub fn get_time(&self) -> Result<i64> {
        let clock = Clock::get()?;
        Ok(clock.unix_timestamp)
    }

    /// Transfers SPL tokens from an owned PDA token account to a destination.
    pub fn transfer_tokens<'info>(
        from: &Account<'info, TokenAccount>,
        to: &Account<'info, TokenAccount>,
        authority: &AccountInfo<'info>,
        token_program: &Program<'info, Token>,
        amount: u64,
        authority_seeds: &[&[&[u8]]],
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        let cpi_accounts = Transfer {
            from: from.to_account_info(),
            to: to.to_account_info(),
            authority: authority.clone(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            token_program.to_account_info(),
            cpi_accounts,
            authority_seeds,
        );
        token::transfer(cpi_ctx, amount)
    }

    /// Transfers SPL tokens from a user's token account to a PDA-owned account.
    pub fn transfer_tokens_from_user<'info>(
        from: &Account<'info, TokenAccount>,
        to: &Account<'info, TokenAccount>,
        authority: &Signer<'info>,
        token_program: &Program<'info, Token>,
        amount: u64,
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        let cpi_accounts = Transfer {
            from: from.to_account_info(),
            to: to.to_account_info(),
            authority: authority.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, amount)
    }

    /// Mints LP tokens from the pool's mint.
    pub fn mint_tokens<'info>(
        mint: &Account<'info, Mint>,
        to: &Account<'info, TokenAccount>,
        authority: &AccountInfo<'info>,
        token_program: &Program<'info, Token>,
        amount: u64,
        authority_seeds: &[&[&[u8]]],
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        let cpi_accounts = MintTo {
            mint: mint.to_account_info(),
            to: to.to_account_info(),
            authority: authority.clone(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            token_program.to_account_info(),
            cpi_accounts,
            authority_seeds,
        );
        token::mint_to(cpi_ctx, amount)
    }

    /// Burns tokens from the given token account.
    pub fn burn_tokens<'info>(
        mint: &Account<'info, Mint>,
        from: &Account<'info, TokenAccount>,
        authority: &AccountInfo<'info>,
        token_program: &Program<'info, Token>,
        amount: u64,
        authority_seeds: &[&[&[u8]]],
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        let cpi_accounts = Burn {
            mint: mint.to_account_info(),
            from: from.to_account_info(),
            authority: authority.clone(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            token_program.to_account_info(),
            cpi_accounts,
            authority_seeds,
        );
        token::burn(cpi_ctx, amount)
    }

    /// Checks if an account has no data and no lamports.
    pub fn is_empty_account(account_info: &AccountInfo) -> bool {
        account_info.data_is_empty() && account_info.lamports() == 0
    }

    /// Closes a token account by transferring remaining tokens and rent.
    pub fn close_token_account<'info>(
        account: &Account<'info, TokenAccount>,
        destination: &AccountInfo<'info>,
        authority: &AccountInfo<'info>,
        token_program: &Program<'info, Token>,
        authority_seeds: &[&[&[u8]]],
    ) -> Result<()> {
        let cpi_accounts = CloseAccount {
            account: account.to_account_info(),
            destination: destination.clone(),
            authority: authority.clone(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            token_program.to_account_info(),
            cpi_accounts,
            authority_seeds,
        );
        token::close_account(cpi_ctx)
    }

    /// Transfers SOL from an owned PDA to a destination.
    pub fn transfer_sol_from_owned<'info>(
        from: &AccountInfo<'info>,
        to: &AccountInfo<'info>,
        amount: u64,
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        if from.lamports() < amount {
            return err!(PerpetualsError::MathOverflow);
        }
        **from.try_borrow_mut_lamports()? -= amount;
        **to.try_borrow_mut_lamports()? += amount;
        Ok(())
    }

    /// Transfers SOL via system program invoke.
    pub fn transfer_sol<'info>(
        from: &AccountInfo<'info>,
        to: &AccountInfo<'info>,
        amount: u64,
        system_program: &Program<'info, System>,
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            from.key,
            to.key,
            amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                from.clone(),
                to.clone(),
                system_program.to_account_info(),
            ],
        )?;
        Ok(())
    }

    /// Reallocates an account to a new size, adjusting rent if necessary.
    pub fn realloc<'info>(
        account: &AccountInfo<'info>,
        new_len: usize,
        payer: &Signer<'info>,
        system_program: &Program<'info, System>,
    ) -> Result<()> {
        let rent = Rent::get()?;
        let new_minimum_balance = rent.minimum_balance(new_len);
        let current_balance = account.lamports();

        if new_minimum_balance > current_balance {
            let lamports_diff = new_minimum_balance.saturating_sub(current_balance);
            Self::transfer_sol(
                &payer.to_account_info(),
                account,
                lamports_diff,
                system_program,
            )?;
        } else if new_minimum_balance < current_balance {
            let lamports_diff = current_balance.saturating_sub(new_minimum_balance);
            **account.try_borrow_mut_lamports()? -= lamports_diff;
            **payer.to_account_info().try_borrow_mut_lamports()? += lamports_diff;
        }

        account.realloc(new_len, false)?;
        Ok(())
    }
}

impl anchor_lang::Id for super::Perpetuals {
    fn id() -> Pubkey {
        crate::ID
    }
}
