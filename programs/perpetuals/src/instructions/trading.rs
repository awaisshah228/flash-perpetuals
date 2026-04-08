//! Trading instruction handlers for Flash Trade Perpetuals.
//!
//! Includes: open_position, close_position, add_collateral, remove_collateral,
//! swap, liquidate, increase_size, decrease_size, close_and_swap, swap_and_open,
//! swap_and_add_collateral, remove_collateral_and_swap, force_settle_position,
//! force_settle_order, execute_limit_with_swap, execute_trigger_with_swap.

use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};
use anchor_lang::solana_program::program_error::ProgramError;

use crate::{
    error::PerpetualsError,
    math,
    state::*,
};

// ---------------------------------------------------------------------------
// Helper: log event via sol_log_data (used instead of emit! for UncheckedAccount ctx)
// ---------------------------------------------------------------------------
macro_rules! log_event {
    ($event:expr) => {{
        let data = anchor_lang::AnchorSerialize::try_to_vec(&$event)
            .map_err(|_| ProgramError::InvalidAccountData)?;
        anchor_lang::solana_program::log::sol_log_data(&[&data]);
    }};
}

// ---------------------------------------------------------------------------
// Helper: deserialize an Anchor account from an UncheckedAccount
// ---------------------------------------------------------------------------
fn load_account<T: AccountDeserialize>(acc: &AccountInfo) -> Result<T> {
    let mut data: &[u8] = &acc.try_borrow_data()?;
    T::try_deserialize(&mut data).map_err(|_| error!(PerpetualsError::InvalidPositionState))
}

fn load_mut_account<'a, T: AccountDeserialize + AccountSerialize>(
    acc: &'a AccountInfo,
) -> Result<(T, std::cell::Ref<'a, &'a mut [u8]>)> {
    let data = acc.try_borrow_data()?;
    let mut slice: &[u8] = &data;
    let account = T::try_deserialize(&mut slice)
        .map_err(|_| error!(PerpetualsError::InvalidPositionState))?;
    Ok((account, data))
}

fn save_account<T: AccountSerialize>(acc: &AccountInfo, data: &T) -> Result<()> {
    let mut buf = acc.try_borrow_mut_data()?;
    let mut writer: &mut [u8] = &mut buf;
    data.try_serialize(&mut writer)
        .map_err(|_| error!(PerpetualsError::InvalidPositionState))
}

// ---------------------------------------------------------------------------
// Account contexts (Anchor derive structs)
// ---------------------------------------------------------------------------

#[derive(Accounts)]
pub struct AddCollateral<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CloseAndSwap<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ClosePosition<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct DecreaseSize<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ExecuteLimitWithSwap<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position_owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reserve_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reserve_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ExecuteTriggerWithSwap<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position_owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_token_program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ForceSettleOrder<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub admin: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reserve_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reserve_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reserve_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reserve_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ForceSettlePosition<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub admin: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct IncreaseSize<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct Liquidate<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub signer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    /// CHECK: Validated in instruction handler
    pub funding_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RemoveCollateral<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RemoveCollateralAndSwap<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub dispensing_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_token_program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_token_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct SwapAndAddCollateral<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct SwapAndOpen<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub collateral_custody_token_account: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    /// CHECK: Validated in instruction handler
    pub funding_token_program: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub funding_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_token_program: UncheckedAccount<'info>,
}

// ===========================================================================
// Internal helpers for common trading patterns
// ===========================================================================

/// Fetches the oracle price for a custody from its oracle account.
fn get_oracle_price(
    custody: &Custody,
    oracle_account: &AccountInfo,
    cur_time: i64,
    use_ema: bool,
) -> Result<OraclePrice> {
    OraclePrice::new_from_oracle(oracle_account, &custody.oracle, cur_time, use_ema)
}

/// Validates that the market's target and collateral custodies match the provided accounts.
fn validate_market_custodies(
    market: &Market,
    target_custody_key: &Pubkey,
    collateral_custody_key: &Pubkey,
    pool_key: &Pubkey,
) -> Result<()> {
    require!(
        market.target_custody == *target_custody_key,
        PerpetualsError::InvalidMarketState
    );
    require!(
        market.collateral_custody == *collateral_custody_key,
        PerpetualsError::InvalidCollateralCustody
    );
    require!(
        market.pool == *pool_key,
        PerpetualsError::InvalidMarketState
    );
    Ok(())
}

/// Validates position ownership.
fn validate_position_owner(position: &Position, owner: &Pubkey) -> Result<()> {
    require!(
        position.owner == *owner,
        PerpetualsError::InvalidPositionState
    );
    Ok(())
}

/// Computes the maximum payoff locked amount for a given size in tokens.
fn compute_locked_amount(
    size_amount: u64,
    max_payoff_bps: u64,
) -> Result<u64> {
    math::checked_as_u64(math::checked_decimal_mul(
        size_amount as u128,
        0,
        max_payoff_bps as u128,
        math::BPS_DECIMALS,
        0,
    )?)
}

/// Transfer tokens from user to custody via SPL token CPI.
fn transfer_tokens_from_user<'info>(
    from: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    token_program: &AccountInfo<'info>,
    amount: u64,
) -> Result<()> {
    if amount == 0 {
        return Ok(());
    }
    let ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: *token_program.key,
        accounts: vec![
            anchor_lang::solana_program::instruction::AccountMeta::new(*from.key, false),
            anchor_lang::solana_program::instruction::AccountMeta::new(*to.key, false),
            anchor_lang::solana_program::instruction::AccountMeta::new_readonly(*authority.key, true),
        ],
        data: {
            let mut data = vec![3u8]; // SPL Token Transfer instruction
            data.extend_from_slice(&amount.to_le_bytes());
            data
        },
    };
    anchor_lang::solana_program::program::invoke(
        &ix,
        &[from.clone(), to.clone(), authority.clone(), token_program.clone()],
    )?;
    Ok(())
}

/// Transfer tokens from custody (PDA-owned) to user via SPL token CPI.
fn transfer_tokens_from_custody<'info>(
    from: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    token_program: &AccountInfo<'info>,
    amount: u64,
    authority_seeds: &[&[u8]],
) -> Result<()> {
    if amount == 0 {
        return Ok(());
    }
    let ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: *token_program.key,
        accounts: vec![
            anchor_lang::solana_program::instruction::AccountMeta::new(*from.key, false),
            anchor_lang::solana_program::instruction::AccountMeta::new(*to.key, false),
            anchor_lang::solana_program::instruction::AccountMeta::new_readonly(*authority.key, false),
        ],
        data: {
            let mut data = vec![3u8]; // SPL Token Transfer instruction
            data.extend_from_slice(&amount.to_le_bytes());
            data
        },
    };
    anchor_lang::solana_program::program::invoke_signed(
        &ix,
        &[from.clone(), to.clone(), authority.clone(), token_program.clone()],
        &[authority_seeds],
    )?;
    Ok(())
}

/// Checks slippage for entry (long: market price <= user price; short: market price >= user price).
fn check_entry_slippage(
    side: &Side,
    entry_price: &OraclePrice,
    user_price: &OraclePrice,
) -> Result<()> {
    match side {
        Side::Long => {
            // For longs, entry price should not exceed user's max price
            require!(
                entry_price.price <= user_price.price || entry_price.exponent != user_price.exponent,
                PerpetualsError::MaxPriceSlippage
            );
        }
        Side::Short => {
            // For shorts, entry price should not be below user's min price
            require!(
                entry_price.price >= user_price.price || entry_price.exponent != user_price.exponent,
                PerpetualsError::MaxPriceSlippage
            );
        }
        Side::None => return Err(ProgramError::InvalidArgument.into()),
    }
    Ok(())
}

/// Checks slippage for exit (long: market price >= user price; short: market price <= user price).
fn check_exit_slippage(
    side: &Side,
    exit_price: &OraclePrice,
    user_price: &OraclePrice,
) -> Result<()> {
    match side {
        Side::Long => {
            require!(
                exit_price.price >= user_price.price || exit_price.exponent != user_price.exponent,
                PerpetualsError::MaxPriceSlippage
            );
        }
        Side::Short => {
            require!(
                exit_price.price <= user_price.price || exit_price.exponent != user_price.exponent,
                PerpetualsError::MaxPriceSlippage
            );
        }
        Side::None => return Err(ProgramError::InvalidArgument.into()),
    }
    Ok(())
}

/// Updates market collective position stats after opening/increasing a position.
fn market_add_position(
    market: &mut Market,
    size_amount: u64,
    size_usd: u64,
    locked_amount: u64,
    locked_usd: u64,
    collateral_usd: u64,
    entry_price: &OraclePrice,
    cur_time: i64,
) -> Result<()> {
    let cp = &mut market.collective_position;
    cp.open_positions = cp.open_positions.saturating_add(1);
    cp.size_amount = math::checked_add(cp.size_amount, size_amount)?;
    cp.size_usd = math::checked_add(cp.size_usd, size_usd)?;
    cp.locked_amount = math::checked_add(cp.locked_amount, locked_amount)?;
    cp.locked_usd = math::checked_add(cp.locked_usd, locked_usd)?;
    cp.collateral_liability_usd = math::checked_add(cp.collateral_liability_usd, collateral_usd)?;
    cp.update_time = cur_time;
    // Weighted average entry price
    if cp.size_usd > 0 {
        let old_weighted = math::checked_decimal_mul(
            cp.average_entry_price.price as u128,
            entry_price.exponent.unsigned_abs() as u8,
            (cp.size_usd - size_usd) as u128,
            math::USD_DECIMALS,
            entry_price.exponent.unsigned_abs() as u8,
        )?;
        let new_weighted = math::checked_decimal_mul(
            entry_price.price as u128,
            entry_price.exponent.unsigned_abs() as u8,
            size_usd as u128,
            math::USD_DECIMALS,
            entry_price.exponent.unsigned_abs() as u8,
        )?;
        let total = math::checked_add(old_weighted, new_weighted)?;
        cp.average_entry_price.price = math::checked_as_u64(math::checked_decimal_div(
            total,
            entry_price.exponent.unsigned_abs() as u8,
            cp.size_usd as u128,
            math::USD_DECIMALS,
            entry_price.exponent.unsigned_abs() as u8,
        )?)?;
        cp.average_entry_price.exponent = entry_price.exponent;
    }
    Ok(())
}

/// Updates market collective position stats after closing/decreasing a position.
fn market_remove_position(
    market: &mut Market,
    size_amount: u64,
    size_usd: u64,
    locked_amount: u64,
    locked_usd: u64,
    collateral_usd: u64,
    fully_closed: bool,
    cur_time: i64,
) -> Result<()> {
    let cp = &mut market.collective_position;
    if fully_closed {
        cp.open_positions = cp.open_positions.saturating_sub(1);
    }
    cp.size_amount = cp.size_amount.saturating_sub(size_amount);
    cp.size_usd = cp.size_usd.saturating_sub(size_usd);
    cp.locked_amount = cp.locked_amount.saturating_sub(locked_amount);
    cp.locked_usd = cp.locked_usd.saturating_sub(locked_usd);
    cp.collateral_liability_usd = cp.collateral_liability_usd.saturating_sub(collateral_usd);
    cp.update_time = cur_time;
    Ok(())
}

// ===========================================================================
// 1. open_position
// ===========================================================================
pub fn open_position<'info>(
    ctx: Context<'_, '_, '_, 'info, OpenPosition<'info>>,
    params: OpenPositionParams,
) -> Result<()> {
    msg!("Instruction: OpenPosition");

    // Load accounts
    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_open_position
            && target_custody.permissions.allow_open_position
            && market.permissions.allow_open_position,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    require!(
        params.collateral_amount > 0 && params.size_amount > 0,
        PerpetualsError::InvalidPositionState
    );
    require!(
        market.side != Side::None,
        PerpetualsError::InvalidMarketState
    );

    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    // Fetch oracle prices
    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute entry price with spread
    let entry_price = pool.get_entry_price(&target_price, &market.side, &target_custody)?;
    msg!("Entry price: {} exp {}", entry_price.price, entry_price.exponent);

    // Check slippage
    check_entry_slippage(&market.side, &entry_price, &params.price_with_slippage)?;

    // Compute sizes in USD
    let size_usd = target_price.get_asset_amount_usd(params.size_amount, target_custody.decimals)?;
    let collateral_usd = collateral_price.get_asset_amount_usd(params.collateral_amount, collateral_custody.decimals)?;

    // Compute entry fee
    let fee_usd = pool.get_entry_fee(size_usd, &target_custody)?;
    let fee_amount = collateral_price.get_token_amount(fee_usd, collateral_custody.decimals)?;
    msg!("Entry fee: {} USD, {} tokens", fee_usd, fee_amount);

    // Compute locked amount (max payoff)
    let locked_amount = compute_locked_amount(params.size_amount, market.max_payoff_bps)?;
    let locked_usd = target_price.get_asset_amount_usd(locked_amount, target_custody.decimals)?;

    // Transfer collateral + fee from user
    let transfer_amount = math::checked_add(params.collateral_amount, fee_amount)?;
    msg!("Transfer in: {}", transfer_amount);

    transfer_tokens_from_user(
        &ctx.accounts.funding_account.to_account_info(),
        &ctx.accounts.collateral_custody_token_account.to_account_info(),
        &ctx.accounts.owner.to_account_info(),
        &ctx.accounts.funding_token_program.to_account_info(),
        transfer_amount,
    )?;

    // Initialize or update position
    let mut position: Position = if ctx.accounts.position.data_is_empty() {
        Position::default()
    } else {
        load_account(&ctx.accounts.position.to_account_info()).unwrap_or_default()
    };

    let cumulative_interest = collateral_custody.get_cumulative_interest()?;

    position.owner = ctx.accounts.owner.key();
    position.market = ctx.accounts.market.key();
    position.open_time = curtime;
    position.update_time = curtime;
    position.entry_price = entry_price.clone();
    position.size_amount = params.size_amount;
    position.size_usd = size_usd;
    position.locked_amount = locked_amount;
    position.locked_usd = locked_usd;
    position.collateral_usd = collateral_usd;
    position.cumulative_lock_fee_snapshot = cumulative_interest;
    position.is_active = true;
    position.size_decimals = target_custody.decimals;
    position.locked_decimals = target_custody.decimals;
    position.collateral_decimals = collateral_custody.decimals;

    // Validate leverage
    let leverage = position.get_initial_leverage()?;
    pool.check_leverage(leverage, &target_custody.pricing, true)?;

    // Lock funds in collateral custody
    collateral_custody.lock_funds(locked_amount)?;

    // Update custody stats
    collateral_custody.add_position(&market.side, params.collateral_amount, locked_amount)?;
    collateral_custody.assets.owned = math::checked_add(collateral_custody.assets.owned, transfer_amount)?;

    let protocol_fee_usd = math::checked_as_u64(math::checked_decimal_mul(
        fee_usd as u128,
        0,
        collateral_custody.fees_stats.protocol_fee as u128,
        math::BPS_DECIMALS,
        0,
    )?)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;

    collateral_custody.update_borrow_rate(curtime)?;

    // Update market collective position
    market_add_position(
        &mut market,
        params.size_amount,
        size_usd,
        locked_amount,
        locked_usd,
        collateral_usd,
        &entry_price,
        curtime,
    )?;

    // Save modified accounts
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    // Emit event
    log_event!(OpenPositionQuoteData {
        amount_in: transfer_amount,
        swap_required: false,
        collateral_amount: params.collateral_amount,
        collateral_usd,
        size_amount: params.size_amount,
        size_usd,
        entry_price: entry_price.clone(),
        liquidation_price: OraclePrice::default(),
        entry_fee_usd: fee_usd,
        entry_fee_before_discount_usd: fee_usd,
        volatility_fee_usd: 0,
        total_fee_usd: fee_usd,
        fee_rate: target_custody.fees.open_position,
        leverage,
        available_liquidity_usd: 0,
        borrow_fee_rate: collateral_custody.borrow_rate_state.current_rate,
        has_existing_position: false,
        old_leverage: 0,
        old_entry_price: OraclePrice::default(),
        old_liquidation_price: OraclePrice::default(),
        final_leverage: leverage,
        final_entry_price: entry_price,
        final_liquidation_price: OraclePrice::default(),
        take_profit_quote: TriggerQuote::default(),
        stop_loss_quote: TriggerQuote::default(),
    });

    Ok(())
}

// ===========================================================================
// 2. close_position
// ===========================================================================
pub fn close_position<'info>(
    ctx: Context<'_, '_, '_, 'info, ClosePosition<'info>>,
    params: ClosePositionParams,
) -> Result<u64> {
    msg!("Instruction: ClosePosition");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_close_position
            && target_custody.permissions.allow_close_position
            && market.permissions.allow_close_position,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate
    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    // Fetch oracle prices
    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute exit price
    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;
    msg!("Exit price: {} exp {}", exit_price.price, exit_price.exponent);

    // Check slippage
    check_exit_slippage(&market.side, &exit_price, &params.price_with_slippage)?;

    // Compute PnL
    let (profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;

    // Compute exit fee
    let exit_fee_usd = pool.get_exit_fee(position.size_usd, &target_custody)?;

    // Compute borrow fee
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;

    let total_fee_usd = math::checked_add(exit_fee_usd, borrow_fee_usd)?;

    msg!("PnL: profit={}, loss={}, fees={}", profit_usd, loss_usd, total_fee_usd);

    // Compute transfer amount
    let transfer_amount = pool.get_close_amount(
        &collateral_price,
        position.size_usd,
        position.collateral_usd,
        profit_usd,
        loss_usd,
        total_fee_usd,
        &collateral_custody,
    )?;
    msg!("Amount out: {}", transfer_amount);

    // Unlock funds
    collateral_custody.unlock_funds(position.locked_amount)?;

    // Check pool has enough available funds
    pool.check_available_amount(transfer_amount, &collateral_custody)?;

    // Transfer tokens to user
    let perpetuals_for_seeds: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let authority_bump = perpetuals_for_seeds.transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[authority_bump]];

    transfer_tokens_from_custody(
        &ctx.accounts.collateral_custody_token_account.to_account_info(),
        &ctx.accounts.receiving_account.to_account_info(),
        &ctx.accounts.transfer_authority.to_account_info(),
        &ctx.accounts.collateral_token_program.to_account_info(),
        transfer_amount,
        authority_seeds,
    )?;

    // Update custody stats
    let collateral_amount_token = collateral_price.get_token_amount(position.collateral_usd, collateral_custody.decimals)?;
    collateral_custody.remove_position(&market.side, collateral_amount_token, position.locked_amount)?;

    if transfer_amount > collateral_amount_token {
        let amount_lost = transfer_amount.saturating_sub(collateral_amount_token);
        collateral_custody.assets.owned = collateral_custody.assets.owned.saturating_sub(amount_lost);
    }
    collateral_custody.assets.owned = collateral_custody.assets.owned.saturating_sub(collateral_amount_token);

    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(total_fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;

    collateral_custody.update_borrow_rate(curtime)?;

    // Update market
    market_remove_position(
        &mut market,
        position.size_amount,
        position.size_usd,
        position.locked_amount,
        position.locked_usd,
        position.collateral_usd,
        true,
        curtime,
    )?;

    // Mark position inactive
    position.is_active = false;
    position.size_amount = 0;
    position.size_usd = 0;
    position.collateral_usd = 0;
    position.locked_amount = 0;
    position.locked_usd = 0;
    position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    Ok(transfer_amount)
}

// ===========================================================================
// 3. add_collateral
// ===========================================================================
pub fn add_collateral<'info>(
    ctx: Context<'_, '_, '_, 'info, AddCollateral<'info>>,
    params: AddCollateralParams,
) -> Result<()> {
    msg!("Instruction: AddCollateral");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Validate
    require!(params.collateral_delta > 0, PerpetualsError::InvalidPositionState);
    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute collateral delta in USD
    let collateral_delta_usd = collateral_price.get_asset_amount_usd(
        params.collateral_delta,
        collateral_custody.decimals,
    )?;

    // Transfer tokens from user
    transfer_tokens_from_user(
        &ctx.accounts.funding_account.to_account_info(),
        &ctx.accounts.collateral_custody_token_account.to_account_info(),
        &ctx.accounts.owner.to_account_info(),
        &ctx.accounts.funding_token_program.to_account_info(),
        params.collateral_delta,
    )?;

    // Update position
    position.collateral_usd = math::checked_add(position.collateral_usd, collateral_delta_usd)?;
    position.update_time = curtime;

    // Validate leverage still OK
    let leverage = position.get_initial_leverage()?;
    pool.check_leverage(leverage, &target_custody.pricing, true)?;

    // Update custody
    collateral_custody.add_collateral(params.collateral_delta)?;
    collateral_custody.assets.owned = math::checked_add(collateral_custody.assets.owned, params.collateral_delta)?;

    // Update market collective position collateral
    market.collective_position.collateral_liability_usd = math::checked_add(
        market.collective_position.collateral_liability_usd,
        collateral_delta_usd,
    )?;
    market.collective_position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    log_event!(AddCollateralLog {
        owner: position.owner,
        market: position.market,
        collateral_amount: params.collateral_delta,
        collateral_price_usd: collateral_price.price,
    });

    Ok(())
}

// ===========================================================================
// 4. remove_collateral
// ===========================================================================
pub fn remove_collateral<'info>(
    ctx: Context<'_, '_, '_, 'info, RemoveCollateral<'info>>,
    params: RemoveCollateralParams,
) -> Result<u64> {
    msg!("Instruction: RemoveCollateral");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_collateral_withdrawal
            && market.permissions.allow_collateral_withdrawal,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate
    require!(
        params.collateral_delta_usd > 0 && params.collateral_delta_usd < position.collateral_usd,
        PerpetualsError::InvalidPositionState
    );
    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute token amount to withdraw
    let collateral_token_amount = collateral_price.get_token_amount(
        params.collateral_delta_usd,
        collateral_custody.decimals,
    )?;

    // Update position
    position.collateral_usd = math::checked_sub(position.collateral_usd, params.collateral_delta_usd)?;
    position.update_time = curtime;

    // Validate leverage
    let target_oracle_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let exit_price = pool.get_exit_price(&target_oracle_price, &market.side, &target_custody)?;
    let (_profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;
    let borrow_fee = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;
    let leverage = pool.get_leverage(position.size_usd, position.collateral_usd, loss_usd, borrow_fee)?;
    pool.check_leverage(leverage, &target_custody.pricing, false)?;

    // Check available amount
    pool.check_available_amount(collateral_token_amount, &collateral_custody)?;

    // Transfer tokens to user
    let authority_bump = perpetuals.transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[authority_bump]];

    transfer_tokens_from_custody(
        &ctx.accounts.collateral_custody_token_account.to_account_info(),
        &ctx.accounts.receiving_account.to_account_info(),
        &ctx.accounts.transfer_authority.to_account_info(),
        &ctx.accounts.receiving_token_program.to_account_info(),
        collateral_token_amount,
        authority_seeds,
    )?;

    // Update custody
    collateral_custody.remove_collateral(collateral_token_amount)?;
    collateral_custody.assets.owned = collateral_custody.assets.owned.saturating_sub(collateral_token_amount);

    // Update market
    market.collective_position.collateral_liability_usd = market
        .collective_position
        .collateral_liability_usd
        .saturating_sub(params.collateral_delta_usd);
    market.collective_position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    log_event!(RemoveCollateralQuoteData {
        collateral_delta_usd: params.collateral_delta_usd,
        receive_token_amount: collateral_token_amount,
        receive_token_amount_usd: params.collateral_delta_usd,
        existing_collateral_usd: math::checked_add(position.collateral_usd, params.collateral_delta_usd)?,
        existing_leverage: 0,
        existing_liquidation_price: OraclePrice::default(),
        new_collateral_usd: position.collateral_usd,
        new_leverage: leverage,
        new_liquidation_price: OraclePrice::default(),
        max_withdrawable_usd: 0,
        swap_required: false,
        swap_possible: false,
        passes_min_collateral: true,
        passes_leverage_check: true,
    });

    Ok(collateral_token_amount)
}

// ===========================================================================
// 5. swap
// ===========================================================================
pub fn swap<'info>(
    ctx: Context<'_, '_, '_, 'info, Swap<'info>>,
    params: SwapParams,
) -> Result<u64> {
    msg!("Instruction: Swap");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut receiving_custody: Custody = load_account(&ctx.accounts.receiving_custody.to_account_info())?;
    let mut dispensing_custody: Custody = load_account(&ctx.accounts.dispensing_custody.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_swap
            && receiving_custody.permissions.allow_swap
            && dispensing_custody.permissions.allow_swap,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate
    require!(params.amount_in > 0, PerpetualsError::InvalidPositionState);
    require_keys_neq!(
        ctx.accounts.receiving_custody.key(),
        ctx.accounts.dispensing_custody.key()
    );

    let curtime = perpetuals.get_time()?;

    let received_token_price = get_oracle_price(
        &receiving_custody,
        &ctx.accounts.receiving_custody_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    let dispensed_token_price = get_oracle_price(
        &dispensing_custody,
        &ctx.accounts.dispensing_custody_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute swap amount and fees
    let (amount_out, fee_in, fee_out) = pool.get_swap_amount(
        &received_token_price,
        &dispensed_token_price,
        params.amount_in,
        &receiving_custody,
        &dispensing_custody,
    )?;

    msg!("Swap: amount_out={}, fee_in={}, fee_out={}", amount_out, fee_in, fee_out);

    // Check minimum output
    require_gte!(
        amount_out,
        params.min_amount_out,
        PerpetualsError::InsufficientAmountReturned
    );

    // Check available liquidity
    pool.check_available_amount(amount_out, &dispensing_custody)?;

    // Transfer tokens in from user
    transfer_tokens_from_user(
        &ctx.accounts.funding_account.to_account_info(),
        &ctx.accounts.receiving_custody_token_account.to_account_info(),
        &ctx.accounts.owner.to_account_info(),
        &ctx.accounts.funding_token_program.to_account_info(),
        params.amount_in,
    )?;

    // Transfer tokens out to user
    let authority_bump = perpetuals.transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[authority_bump]];

    transfer_tokens_from_custody(
        &ctx.accounts.dispensing_custody_token_account.to_account_info(),
        &ctx.accounts.receiving_account.to_account_info(),
        &ctx.accounts.transfer_authority.to_account_info(),
        &ctx.accounts.receiving_token_program.to_account_info(),
        amount_out,
        authority_seeds,
    )?;

    // Update custody stats
    receiving_custody.assets.owned = math::checked_add(receiving_custody.assets.owned, params.amount_in)?;
    dispensing_custody.assets.owned = dispensing_custody.assets.owned.saturating_sub(amount_out);

    let fee_in_usd = received_token_price.get_asset_amount_usd(fee_in, receiving_custody.decimals)?;
    let fee_out_usd = dispensed_token_price.get_asset_amount_usd(fee_out, dispensing_custody.decimals)?;

    receiving_custody.fees_stats.accrued = receiving_custody.fees_stats.accrued
        .checked_add(fee_in_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    dispensing_custody.fees_stats.accrued = dispensing_custody.fees_stats.accrued
        .checked_add(fee_out_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;

    receiving_custody.update_borrow_rate(curtime)?;
    dispensing_custody.update_borrow_rate(curtime)?;

    // Save
    save_account(&ctx.accounts.receiving_custody.to_account_info(), &receiving_custody)?;
    save_account(&ctx.accounts.dispensing_custody.to_account_info(), &dispensing_custody)?;

    log_event!(SwapAmountAndFees {
        amount_out,
        fee_in,
        fee_out,
    });

    Ok(amount_out)
}

// ===========================================================================
// 6. liquidate
// ===========================================================================
pub fn liquidate<'info>(
    ctx: Context<'_, '_, '_, 'info, Liquidate<'info>>,
    _params: LiquidateParams,
) -> Result<()> {
    msg!("Instruction: Liquidate");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_liquidation
            && target_custody.permissions.allow_close_position
            && market.permissions.allow_close_position,
        PerpetualsError::InstructionNotAllowed
    );

    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    // Fetch prices
    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Check if position is liquidatable
    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;
    let (_profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;
    let borrow_fee = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;
    let leverage = pool.get_leverage(
        position.size_usd,
        position.collateral_usd,
        loss_usd,
        borrow_fee,
    )?;

    // Position must exceed max leverage to be liquidatable
    let max_leverage = target_custody.pricing.max_leverage as u64;
    require!(
        leverage > max_leverage,
        PerpetualsError::InvalidPositionState
    );

    msg!("Position is liquidatable: leverage={} > max={}", leverage, max_leverage);

    // Unlock funds
    collateral_custody.unlock_funds(position.locked_amount)?;

    // Update custody
    let collateral_amount_token = collateral_price.get_token_amount(position.collateral_usd, collateral_custody.decimals)?;
    collateral_custody.remove_position(&market.side, collateral_amount_token, position.locked_amount)?;
    collateral_custody.update_borrow_rate(curtime)?;

    // Update market
    market_remove_position(
        &mut market,
        position.size_amount,
        position.size_usd,
        position.locked_amount,
        position.locked_usd,
        position.collateral_usd,
        true,
        curtime,
    )?;

    // Mark position inactive
    position.is_active = false;
    position.size_amount = 0;
    position.size_usd = 0;
    position.collateral_usd = 0;
    position.locked_amount = 0;
    position.locked_usd = 0;
    position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    Ok(())
}

// ===========================================================================
// 7. increase_size
// ===========================================================================
pub fn increase_size<'info>(
    ctx: Context<'_, '_, '_, 'info, IncreaseSize<'info>>,
    params: IncreaseSizeParams,
) -> Result<()> {
    msg!("Instruction: IncreaseSize");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_open_position
            && target_custody.permissions.allow_open_position
            && market.permissions.allow_size_change,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate
    require!(params.size_delta > 0, PerpetualsError::InvalidPositionState);
    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute new entry price (weighted average)
    let entry_price = pool.get_entry_price(&target_price, &market.side, &target_custody)?;

    // Check slippage
    check_entry_slippage(&market.side, &entry_price, &params.price_with_slippage)?;

    // Compute delta values
    let size_delta_usd = target_price.get_asset_amount_usd(params.size_delta, target_custody.decimals)?;
    let locked_delta = compute_locked_amount(params.size_delta, market.max_payoff_bps)?;
    let locked_delta_usd = target_price.get_asset_amount_usd(locked_delta, target_custody.decimals)?;

    // Compute fee
    let fee_usd = pool.get_entry_fee(size_delta_usd, &target_custody)?;

    // Weighted average entry price
    let old_size_usd = position.size_usd;
    let new_size_usd = math::checked_add(old_size_usd, size_delta_usd)?;

    if new_size_usd > 0 {
        let old_weighted = math::checked_decimal_mul(
            position.entry_price.price as u128,
            position.entry_price.exponent.unsigned_abs() as u8,
            old_size_usd as u128,
            math::USD_DECIMALS,
            position.entry_price.exponent.unsigned_abs() as u8,
        )?;
        let new_weighted = math::checked_decimal_mul(
            entry_price.price as u128,
            entry_price.exponent.unsigned_abs() as u8,
            size_delta_usd as u128,
            math::USD_DECIMALS,
            entry_price.exponent.unsigned_abs() as u8,
        )?;
        let total = math::checked_add(old_weighted, new_weighted)?;
        let avg_price = math::checked_as_u64(math::checked_decimal_div(
            total,
            entry_price.exponent.unsigned_abs() as u8,
            new_size_usd as u128,
            math::USD_DECIMALS,
            entry_price.exponent.unsigned_abs() as u8,
        )?)?;
        position.entry_price = OraclePrice {
            price: avg_price,
            exponent: entry_price.exponent,
        };
    }

    // Update position
    position.size_amount = math::checked_add(position.size_amount, params.size_delta)?;
    position.size_usd = new_size_usd;
    position.locked_amount = math::checked_add(position.locked_amount, locked_delta)?;
    position.locked_usd = math::checked_add(position.locked_usd, locked_delta_usd)?;
    // Deduct fee from collateral
    position.collateral_usd = position.collateral_usd.saturating_sub(fee_usd);
    position.unsettled_fees_usd = math::checked_add(position.unsettled_fees_usd, fee_usd)?;
    position.update_time = curtime;

    // Validate leverage
    let leverage = position.get_initial_leverage()?;
    pool.check_leverage(leverage, &target_custody.pricing, true)?;

    // Lock additional funds
    collateral_custody.lock_funds(locked_delta)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    collateral_custody.update_borrow_rate(curtime)?;

    // Update market
    market_add_position(
        &mut market,
        params.size_delta,
        size_delta_usd,
        locked_delta,
        locked_delta_usd,
        0, // no additional collateral
        &entry_price,
        curtime,
    )?;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    Ok(())
}

// ===========================================================================
// 8. decrease_size
// ===========================================================================
pub fn decrease_size<'info>(
    ctx: Context<'_, '_, '_, 'info, DecreaseSize<'info>>,
    params: DecreaseSizeParams,
) -> Result<()> {
    msg!("Instruction: DecreaseSize");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_close_position
            && target_custody.permissions.allow_close_position
            && market.permissions.allow_size_change,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate
    require!(
        params.size_delta > 0 && params.size_delta < position.size_amount,
        PerpetualsError::InvalidPositionState
    );
    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute exit price for the partial close
    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;

    // Check slippage
    check_exit_slippage(&market.side, &exit_price, &params.price_with_slippage)?;

    // Compute proportional reduction
    let size_ratio = math::checked_decimal_div(
        params.size_delta as u128,
        0,
        position.size_amount as u128,
        0,
        math::BPS_DECIMALS,
    )?;

    let size_delta_usd = math::checked_as_u64(math::checked_decimal_mul(
        position.size_usd as u128,
        0,
        size_ratio,
        math::BPS_DECIMALS,
        0,
    )?)?;
    let locked_delta = math::checked_as_u64(math::checked_decimal_mul(
        position.locked_amount as u128,
        0,
        size_ratio,
        math::BPS_DECIMALS,
        0,
    )?)?;
    let locked_delta_usd = math::checked_as_u64(math::checked_decimal_mul(
        position.locked_usd as u128,
        0,
        size_ratio,
        math::BPS_DECIMALS,
        0,
    )?)?;

    // Compute PnL on the portion being closed
    let (profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        size_delta_usd,
    )?;

    // Compute exit fee on closed portion
    let exit_fee_usd = pool.get_exit_fee(size_delta_usd, &target_custody)?;

    // Settle PnL: adjust collateral
    if profit_usd > 0 {
        position.collateral_usd = math::checked_add(position.collateral_usd, profit_usd)?;
    }
    if loss_usd > 0 {
        position.collateral_usd = position.collateral_usd.saturating_sub(loss_usd);
    }
    position.collateral_usd = position.collateral_usd.saturating_sub(exit_fee_usd);

    // Update position
    position.size_amount = math::checked_sub(position.size_amount, params.size_delta)?;
    position.size_usd = math::checked_sub(position.size_usd, size_delta_usd)?;
    position.locked_amount = position.locked_amount.saturating_sub(locked_delta);
    position.locked_usd = position.locked_usd.saturating_sub(locked_delta_usd);
    position.update_time = curtime;

    // Validate leverage on remaining position
    let leverage = position.get_initial_leverage()?;
    pool.check_leverage(leverage, &target_custody.pricing, false)?;

    // Unlock funds
    collateral_custody.unlock_funds(locked_delta)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(exit_fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    collateral_custody.update_borrow_rate(curtime)?;

    // Update market
    market_remove_position(
        &mut market,
        params.size_delta,
        size_delta_usd,
        locked_delta,
        locked_delta_usd,
        0, // collateral stays with remaining position
        false,
        curtime,
    )?;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    Ok(())
}

// ===========================================================================
// 9. close_and_swap
// ===========================================================================
pub fn close_and_swap<'info>(
    ctx: Context<'_, '_, '_, 'info, CloseAndSwap<'info>>,
    params: CloseAndSwapParams,
) -> Result<()> {
    msg!("Instruction: CloseAndSwap");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut dispensing_custody: Custody = load_account(&ctx.accounts.dispensing_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_close_position
            && perpetuals.permissions.allow_swap
            && target_custody.permissions.allow_close_position
            && market.permissions.allow_close_position,
        PerpetualsError::InstructionNotAllowed
    );

    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    // Fetch prices
    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let dispensing_price = get_oracle_price(
        &dispensing_custody,
        &ctx.accounts.dispensing_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Compute exit
    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;
    check_exit_slippage(&market.side, &exit_price, &params.price_with_slippage)?;

    let (profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;

    let exit_fee_usd = pool.get_exit_fee(position.size_usd, &target_custody)?;
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;
    let total_fee_usd = math::checked_add(exit_fee_usd, borrow_fee_usd)?;

    // Get close amount in collateral tokens
    let close_amount = pool.get_close_amount(
        &collateral_price,
        position.size_usd,
        position.collateral_usd,
        profit_usd,
        loss_usd,
        total_fee_usd,
        &collateral_custody,
    )?;

    // Unlock funds
    collateral_custody.unlock_funds(position.locked_amount)?;

    // Now swap the collateral tokens to dispensing tokens
    let (swap_amount_out, swap_fee_in, swap_fee_out) = pool.get_swap_amount(
        &collateral_price,
        &dispensing_price,
        close_amount,
        &collateral_custody,
        &dispensing_custody,
    )?;

    pool.check_available_amount(swap_amount_out, &dispensing_custody)?;

    // Transfer dispensing tokens to user
    let authority_bump = perpetuals.transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[authority_bump]];

    transfer_tokens_from_custody(
        &ctx.accounts.dispensing_custody_token_account.to_account_info(),
        &ctx.accounts.receiving_account.to_account_info(),
        &ctx.accounts.transfer_authority.to_account_info(),
        &ctx.accounts.receiving_token_program.to_account_info(),
        swap_amount_out,
        authority_seeds,
    )?;

    // Update collateral custody
    let collateral_amount_token = collateral_price.get_token_amount(position.collateral_usd, collateral_custody.decimals)?;
    collateral_custody.remove_position(&market.side, collateral_amount_token, position.locked_amount)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(total_fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    // The close amount stays in collateral custody (internal swap), add it
    collateral_custody.assets.owned = collateral_custody.assets.owned.saturating_sub(collateral_amount_token);
    collateral_custody.update_borrow_rate(curtime)?;

    // Update dispensing custody
    dispensing_custody.assets.owned = dispensing_custody.assets.owned.saturating_sub(swap_amount_out);
    dispensing_custody.update_borrow_rate(curtime)?;

    // Update market
    market_remove_position(
        &mut market,
        position.size_amount,
        position.size_usd,
        position.locked_amount,
        position.locked_usd,
        position.collateral_usd,
        true,
        curtime,
    )?;

    // Mark position inactive
    position.is_active = false;
    position.size_amount = 0;
    position.size_usd = 0;
    position.collateral_usd = 0;
    position.locked_amount = 0;
    position.locked_usd = 0;
    position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;
    save_account(&ctx.accounts.dispensing_custody.to_account_info(), &dispensing_custody)?;

    Ok(())
}

// ===========================================================================
// 10. swap_and_open
// ===========================================================================
pub fn swap_and_open<'info>(
    ctx: Context<'_, '_, '_, 'info, SwapAndOpen<'info>>,
    params: SwapAndOpenParams,
) -> Result<()> {
    msg!("Instruction: SwapAndOpen");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut receiving_custody: Custody = load_account(&ctx.accounts.receiving_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_open_position
            && perpetuals.permissions.allow_swap
            && target_custody.permissions.allow_open_position
            && market.permissions.allow_open_position,
        PerpetualsError::InstructionNotAllowed
    );

    require!(
        params.amount_in > 0 && params.size_amount > 0,
        PerpetualsError::InvalidPositionState
    );

    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    // Step 1: Swap input tokens to collateral tokens
    let receiving_price = get_oracle_price(
        &receiving_custody,
        &ctx.accounts.receiving_custody_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    let (collateral_amount, swap_fee_in, swap_fee_out) = pool.get_swap_amount(
        &receiving_price,
        &collateral_price,
        params.amount_in,
        &receiving_custody,
        &collateral_custody,
    )?;

    // Transfer input tokens from user to receiving custody
    transfer_tokens_from_user(
        &ctx.accounts.funding_account.to_account_info(),
        &ctx.accounts.receiving_custody_token_account.to_account_info(),
        &ctx.accounts.owner.to_account_info(),
        &ctx.accounts.funding_token_program.to_account_info(),
        params.amount_in,
    )?;

    // Update receiving custody
    receiving_custody.assets.owned = math::checked_add(receiving_custody.assets.owned, params.amount_in)?;
    receiving_custody.update_borrow_rate(curtime)?;

    // Step 2: Open position with swapped collateral
    let entry_price = pool.get_entry_price(&target_price, &market.side, &target_custody)?;
    check_entry_slippage(&market.side, &entry_price, &params.price_with_slippage)?;

    let size_usd = target_price.get_asset_amount_usd(params.size_amount, target_custody.decimals)?;
    let collateral_usd = collateral_price.get_asset_amount_usd(collateral_amount, collateral_custody.decimals)?;

    let fee_usd = pool.get_entry_fee(size_usd, &target_custody)?;
    let fee_amount = collateral_price.get_token_amount(fee_usd, collateral_custody.decimals)?;

    let locked_amount = compute_locked_amount(params.size_amount, market.max_payoff_bps)?;
    let locked_usd = target_price.get_asset_amount_usd(locked_amount, target_custody.decimals)?;

    // The collateral is already in the custody via the swap. We just need to account for fee.
    let net_collateral = collateral_amount.saturating_sub(fee_amount);
    let net_collateral_usd = collateral_price.get_asset_amount_usd(net_collateral, collateral_custody.decimals)?;

    let cumulative_interest = collateral_custody.get_cumulative_interest()?;

    let mut position: Position = if ctx.accounts.position.data_is_empty() {
        Position::default()
    } else {
        load_account(&ctx.accounts.position.to_account_info()).unwrap_or_default()
    };

    position.owner = ctx.accounts.owner.key();
    position.market = ctx.accounts.market.key();
    position.open_time = curtime;
    position.update_time = curtime;
    position.entry_price = entry_price.clone();
    position.size_amount = params.size_amount;
    position.size_usd = size_usd;
    position.locked_amount = locked_amount;
    position.locked_usd = locked_usd;
    position.collateral_usd = net_collateral_usd;
    position.cumulative_lock_fee_snapshot = cumulative_interest;
    position.is_active = true;
    position.size_decimals = target_custody.decimals;
    position.locked_decimals = target_custody.decimals;
    position.collateral_decimals = collateral_custody.decimals;

    // Validate leverage
    let leverage = position.get_initial_leverage()?;
    pool.check_leverage(leverage, &target_custody.pricing, true)?;

    // Lock funds
    collateral_custody.lock_funds(locked_amount)?;
    collateral_custody.add_position(&market.side, collateral_amount, locked_amount)?;
    collateral_custody.assets.owned = math::checked_add(collateral_custody.assets.owned, collateral_amount)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    collateral_custody.update_borrow_rate(curtime)?;

    // Update market
    market_add_position(
        &mut market,
        params.size_amount,
        size_usd,
        locked_amount,
        locked_usd,
        net_collateral_usd,
        &entry_price,
        curtime,
    )?;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.receiving_custody.to_account_info(), &receiving_custody)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    Ok(())
}

// ===========================================================================
// 11. swap_and_add_collateral
// ===========================================================================
pub fn swap_and_add_collateral<'info>(
    ctx: Context<'_, '_, '_, 'info, SwapAndAddCollateral<'info>>,
    params: SwapAndAddCollateralParams,
) -> Result<()> {
    msg!("Instruction: SwapAndAddCollateral");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut receiving_custody: Custody = load_account(&ctx.accounts.receiving_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_swap,
        PerpetualsError::InstructionNotAllowed
    );

    require!(params.amount_in > 0, PerpetualsError::InvalidPositionState);
    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    // Step 1: Swap
    let receiving_price = get_oracle_price(
        &receiving_custody,
        &ctx.accounts.receiving_custody_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    let (collateral_amount, _swap_fee_in, _swap_fee_out) = pool.get_swap_amount(
        &receiving_price,
        &collateral_price,
        params.amount_in,
        &receiving_custody,
        &collateral_custody,
    )?;

    // Transfer input from user
    transfer_tokens_from_user(
        &ctx.accounts.funding_account.to_account_info(),
        &ctx.accounts.receiving_custody_token_account.to_account_info(),
        &ctx.accounts.owner.to_account_info(),
        &ctx.accounts.funding_token_program.to_account_info(),
        params.amount_in,
    )?;

    receiving_custody.assets.owned = math::checked_add(receiving_custody.assets.owned, params.amount_in)?;
    receiving_custody.update_borrow_rate(curtime)?;

    // Step 2: Add collateral
    let collateral_delta_usd = collateral_price.get_asset_amount_usd(
        collateral_amount,
        collateral_custody.decimals,
    )?;

    position.collateral_usd = math::checked_add(position.collateral_usd, collateral_delta_usd)?;
    position.update_time = curtime;

    // Validate leverage
    let leverage = position.get_initial_leverage()?;
    pool.check_leverage(leverage, &target_custody.pricing, true)?;

    collateral_custody.add_collateral(collateral_amount)?;
    collateral_custody.assets.owned = math::checked_add(collateral_custody.assets.owned, collateral_amount)?;

    market.collective_position.collateral_liability_usd = math::checked_add(
        market.collective_position.collateral_liability_usd,
        collateral_delta_usd,
    )?;
    market.collective_position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.receiving_custody.to_account_info(), &receiving_custody)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    Ok(())
}

// ===========================================================================
// 12. remove_collateral_and_swap
// ===========================================================================
pub fn remove_collateral_and_swap<'info>(
    ctx: Context<'_, '_, '_, 'info, RemoveCollateralAndSwap<'info>>,
    params: RemoveCollateralAndSwapParams,
) -> Result<()> {
    msg!("Instruction: RemoveCollateralAndSwap");

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut dispensing_custody: Custody = load_account(&ctx.accounts.dispensing_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    require!(
        perpetuals.permissions.allow_collateral_withdrawal
            && perpetuals.permissions.allow_swap
            && market.permissions.allow_collateral_withdrawal,
        PerpetualsError::InstructionNotAllowed
    );

    require!(
        params.collateral_delta_usd > 0 && params.collateral_delta_usd < position.collateral_usd,
        PerpetualsError::InvalidPositionState
    );
    validate_position_owner(&position, &ctx.accounts.owner.key())?;
    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    let curtime = perpetuals.get_time()?;

    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let dispensing_price = get_oracle_price(
        &dispensing_custody,
        &ctx.accounts.dispensing_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Step 1: Remove collateral
    let collateral_token_amount = collateral_price.get_token_amount(
        params.collateral_delta_usd,
        collateral_custody.decimals,
    )?;

    position.collateral_usd = math::checked_sub(position.collateral_usd, params.collateral_delta_usd)?;
    position.update_time = curtime;

    // Validate leverage on remaining position
    let target_oracle_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let exit_price = pool.get_exit_price(&target_oracle_price, &market.side, &target_custody)?;
    let (_profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;
    let borrow_fee = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;
    let leverage = pool.get_leverage(position.size_usd, position.collateral_usd, loss_usd, borrow_fee)?;
    pool.check_leverage(leverage, &target_custody.pricing, false)?;

    // Step 2: Swap collateral to dispensing
    let (swap_amount_out, _swap_fee_in, _swap_fee_out) = pool.get_swap_amount(
        &collateral_price,
        &dispensing_price,
        collateral_token_amount,
        &collateral_custody,
        &dispensing_custody,
    )?;

    pool.check_available_amount(swap_amount_out, &dispensing_custody)?;

    // Transfer dispensing tokens to user
    let authority_bump = perpetuals.transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[authority_bump]];

    transfer_tokens_from_custody(
        &ctx.accounts.dispensing_custody_token_account.to_account_info(),
        &ctx.accounts.receiving_account.to_account_info(),
        &ctx.accounts.transfer_authority.to_account_info(),
        &ctx.accounts.receiving_token_program.to_account_info(),
        swap_amount_out,
        authority_seeds,
    )?;

    // Update custodies
    collateral_custody.remove_collateral(collateral_token_amount)?;
    collateral_custody.assets.owned = collateral_custody.assets.owned.saturating_sub(collateral_token_amount);

    dispensing_custody.assets.owned = dispensing_custody.assets.owned.saturating_sub(swap_amount_out);
    dispensing_custody.update_borrow_rate(curtime)?;

    // Update market
    market.collective_position.collateral_liability_usd = market
        .collective_position
        .collateral_liability_usd
        .saturating_sub(params.collateral_delta_usd);
    market.collective_position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;
    save_account(&ctx.accounts.dispensing_custody.to_account_info(), &dispensing_custody)?;

    Ok(())
}

// ===========================================================================
// 13. force_settle_position
// ===========================================================================
pub fn force_settle_position<'info>(
    ctx: Context<'_, '_, '_, 'info, ForceSettlePosition<'info>>,
    _params: ForceSettlePositionParams,
) -> Result<u8> {
    msg!("Instruction: ForceSettlePosition");

    // Validate admin via multisig
    let multisig: Multisig = load_account(&ctx.accounts.multisig.to_account_info())?;
    let admin_key = ctx.accounts.admin.key();
    let is_admin = multisig.signers.iter().any(|s| s == &admin_key);
    require!(is_admin, PerpetualsError::MultisigAccountNotAuthorized);

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    validate_market_custodies(
        &market,
        &ctx.accounts.target_custody.key(),
        &ctx.accounts.collateral_custody.key(),
        &ctx.accounts.pool.key(),
    )?;

    require!(position.is_active, PerpetualsError::InvalidPositionState);

    let curtime = perpetuals.get_time()?;

    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    // Settle at current market price
    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;

    let (profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;

    let exit_fee_usd = pool.get_exit_fee(position.size_usd, &target_custody)?;
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;
    let total_fee_usd = math::checked_add(exit_fee_usd, borrow_fee_usd)?;

    let transfer_amount = pool.get_close_amount(
        &collateral_price,
        position.size_usd,
        position.collateral_usd,
        profit_usd,
        loss_usd,
        total_fee_usd,
        &collateral_custody,
    )?;

    // Unlock and transfer
    collateral_custody.unlock_funds(position.locked_amount)?;

    if transfer_amount > 0 {
        let authority_bump = perpetuals.transfer_authority_bump;
        let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[authority_bump]];

        transfer_tokens_from_custody(
            &ctx.accounts.collateral_custody_token_account.to_account_info(),
            &ctx.accounts.receiving_account.to_account_info(),
            &ctx.accounts.transfer_authority.to_account_info(),
            &ctx.accounts.collateral_token_program.to_account_info(),
            transfer_amount,
            authority_seeds,
        )?;
    }

    // Update custody
    let collateral_amount_token = collateral_price.get_token_amount(position.collateral_usd, collateral_custody.decimals)?;
    collateral_custody.remove_position(&market.side, collateral_amount_token, position.locked_amount)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(total_fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    collateral_custody.update_borrow_rate(curtime)?;

    // Update market
    market_remove_position(
        &mut market,
        position.size_amount,
        position.size_usd,
        position.locked_amount,
        position.locked_usd,
        position.collateral_usd,
        true,
        curtime,
    )?;

    // Mark position inactive
    position.is_active = false;
    position.size_amount = 0;
    position.size_usd = 0;
    position.collateral_usd = 0;
    position.locked_amount = 0;
    position.locked_usd = 0;
    position.update_time = curtime;

    // Save
    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;

    Ok(1)
}

// ===========================================================================
// 14. force_settle_order
// ===========================================================================
pub fn force_settle_order<'info>(
    ctx: Context<'_, '_, '_, 'info, ForceSettleOrder<'info>>,
    _params: ForceSettleOrderParams,
) -> Result<u8> {
    msg!("Instruction: ForceSettleOrder");

    // Validate admin via multisig
    let multisig: Multisig = load_account(&ctx.accounts.multisig.to_account_info())?;
    let admin_key = ctx.accounts.admin.key();
    let is_admin = multisig.signers.iter().any(|s| s == &admin_key);
    require!(is_admin, PerpetualsError::MultisigAccountNotAuthorized);

    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let mut reserve_custody: Custody = load_account(&ctx.accounts.reserve_custody.to_account_info())?;
    let mut order: Order = load_account(&ctx.accounts.order.to_account_info())?;

    require!(
        order.is_active || order.active_orders > 0,
        PerpetualsError::InvalidOrder
    );

    let curtime = perpetuals.get_time()?;

    // Refund all active limit order reserves back to the receiving account
    let authority_bump = perpetuals.transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[authority_bump]];

    let mut total_refund: u64 = 0;
    for i in 0..order.limit_orders.len() {
        let lo = &order.limit_orders[i];
        if lo.reserve_amount > 0 {
            total_refund = math::checked_add(total_refund, lo.reserve_amount)?;
        }
    }

    if total_refund > 0 {
        transfer_tokens_from_custody(
            &ctx.accounts.reserve_custody_token_account.to_account_info(),
            &ctx.accounts.receiving_account.to_account_info(),
            &ctx.accounts.transfer_authority.to_account_info(),
            &ctx.accounts.reserve_token_program.to_account_info(),
            total_refund,
            authority_seeds,
        )?;

        reserve_custody.assets.owned = reserve_custody.assets.owned.saturating_sub(total_refund);
    }

    // Deactivate all orders
    order.is_active = false;
    order.active_orders = 0;
    for lo in order.limit_orders.iter_mut() {
        *lo = LimitOrder::default();
    }
    for tp in order.take_profit_orders.iter_mut() {
        *tp = TriggerOrder::default();
    }
    for sl in order.stop_loss_orders.iter_mut() {
        *sl = TriggerOrder::default();
    }
    order.open_sl = 0;
    order.open_tp = 0;
    order.inactive_sl = 0;
    order.inactive_tp = 0;

    reserve_custody.update_borrow_rate(curtime)?;

    // Save
    save_account(&ctx.accounts.order.to_account_info(), &order)?;
    save_account(&ctx.accounts.reserve_custody.to_account_info(), &reserve_custody)?;

    Ok(1)
}

// ===========================================================================
// 15. execute_limit_with_swap
// ===========================================================================
pub fn execute_limit_with_swap<'info>(
    ctx: Context<'_, '_, '_, 'info, ExecuteLimitWithSwap<'info>>,
    params: ExecuteLimitWithSwapParams,
) -> Result<()> {
    msg!("Instruction: ExecuteLimitWithSwap");

    // Phase 1: Load accounts, validate, compute swap and prices
    let phase1 = execute_limit_with_swap_phase1(&ctx, &params)?;

    // Phase 2: Update state and save
    execute_limit_with_swap_phase2(&ctx, &params, phase1)
}

struct LimitWithSwapPhase1 {
    entry_price: OraclePrice,
    size_usd: u64,
    locked_amount: u64,
    locked_usd: u64,
    collateral_amount: u64,
    net_collateral: u64,
    net_collateral_usd: u64,
    fee_usd: u64,
    cumulative_interest: u128,
    curtime: i64,
    order_owner: Pubkey,
    order_id: usize,
    size_amount: u64,
    reserve_amount: u64,
    target_decimals: u8,
    collateral_decimals: u8,
    max_payoff_bps: u64,
    side: Side,
}

#[inline(never)]
fn execute_limit_with_swap_phase1<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteLimitWithSwap<'info>>,
    params: &ExecuteLimitWithSwapParams,
) -> Result<LimitWithSwapPhase1> {
    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let pool: Pool = load_account(&ctx.accounts.pool.to_account_info())?;
    let market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let reserve_custody: Custody = load_account(&ctx.accounts.reserve_custody.to_account_info())?;
    let order: Order = load_account(&ctx.accounts.order.to_account_info())?;

    require!(
        perpetuals.permissions.allow_open_position
            && market.permissions.allow_open_position,
        PerpetualsError::InstructionNotAllowed
    );

    let order_id = params.order_id as usize;
    require!(order_id < order.limit_orders.len(), PerpetualsError::InvalidOrder);

    let limit_order = order.limit_orders[order_id].clone();
    require!(
        limit_order.size_amount > 0 && limit_order.reserve_amount > 0,
        PerpetualsError::InvalidOrder
    );

    let curtime = perpetuals.get_time()?;

    let target_price = get_oracle_price(
        &target_custody,
        &ctx.accounts.target_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    let entry_price = pool.get_entry_price(&target_price, &market.side, &target_custody)?;

    match market.side {
        Side::Long => require!(entry_price.price <= limit_order.limit_price.price, PerpetualsError::InvalidLimitPrice),
        Side::Short => require!(entry_price.price >= limit_order.limit_price.price, PerpetualsError::InvalidLimitPrice),
        _ => return Err(ProgramError::InvalidArgument.into()),
    }

    let reserve_price = get_oracle_price(
        &reserve_custody,
        &ctx.accounts.reserve_custody_oracle_account.to_account_info(),
        curtime,
        false,
    )?;
    let collateral_price = get_oracle_price(
        &collateral_custody,
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        curtime,
        false,
    )?;

    let (collateral_amount, _, _) = pool.get_swap_amount(
        &reserve_price, &collateral_price, limit_order.reserve_amount,
        &reserve_custody, &collateral_custody,
    )?;

    let size_usd = target_price.get_asset_amount_usd(limit_order.size_amount, target_custody.decimals)?;
    let fee_usd = pool.get_entry_fee(size_usd, &target_custody)?;
    let locked_amount = compute_locked_amount(limit_order.size_amount, market.max_payoff_bps)?;
    let locked_usd = target_price.get_asset_amount_usd(locked_amount, target_custody.decimals)?;
    let cumulative_interest = collateral_custody.get_cumulative_interest()?;

    let fee_amount = collateral_price.get_token_amount(fee_usd, collateral_custody.decimals)?;
    let net_collateral = collateral_amount.saturating_sub(fee_amount);
    let net_collateral_usd = collateral_price.get_asset_amount_usd(net_collateral, collateral_custody.decimals)?;

    Ok(LimitWithSwapPhase1 {
        entry_price,
        size_usd,
        locked_amount,
        locked_usd,
        collateral_amount,
        net_collateral,
        net_collateral_usd,
        fee_usd,
        cumulative_interest,
        curtime,
        order_owner: order.owner,
        order_id,
        size_amount: limit_order.size_amount,
        reserve_amount: limit_order.reserve_amount,
        target_decimals: target_custody.decimals,
        collateral_decimals: collateral_custody.decimals,
        max_payoff_bps: market.max_payoff_bps,
        side: market.side.clone(),
    })
}

#[inline(never)]
fn execute_limit_with_swap_phase2<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteLimitWithSwap<'info>>,
    _params: &ExecuteLimitWithSwapParams,
    p: LimitWithSwapPhase1,
) -> Result<()> {
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let mut collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let mut reserve_custody: Custody = load_account(&ctx.accounts.reserve_custody.to_account_info())?;
    let mut order: Order = load_account(&ctx.accounts.order.to_account_info())?;

    let mut position: Position = if ctx.accounts.position.data_is_empty() {
        Position::default()
    } else {
        load_account(&ctx.accounts.position.to_account_info()).unwrap_or_default()
    };

    position.owner = p.order_owner;
    position.market = ctx.accounts.market.key();
    position.open_time = p.curtime;
    position.update_time = p.curtime;
    position.entry_price = p.entry_price.clone();
    position.size_amount = p.size_amount;
    position.size_usd = p.size_usd;
    position.locked_amount = p.locked_amount;
    position.locked_usd = p.locked_usd;
    position.collateral_usd = p.net_collateral_usd;
    position.cumulative_lock_fee_snapshot = p.cumulative_interest;
    position.is_active = true;
    position.size_decimals = p.target_decimals;
    position.locked_decimals = p.target_decimals;
    position.collateral_decimals = p.collateral_decimals;

    collateral_custody.lock_funds(p.locked_amount)?;
    collateral_custody.add_position(&p.side, p.collateral_amount, p.locked_amount)?;
    collateral_custody.assets.owned = math::checked_add(collateral_custody.assets.owned, p.collateral_amount)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(p.fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    collateral_custody.update_borrow_rate(p.curtime)?;

    reserve_custody.assets.owned = reserve_custody.assets.owned.saturating_sub(p.reserve_amount);
    reserve_custody.update_borrow_rate(p.curtime)?;

    order.limit_orders[p.order_id] = LimitOrder::default();
    order.active_orders = order.active_orders.saturating_sub(1);
    order.execution_count = order.execution_count.saturating_add(1);

    market_add_position(
        &mut market,
        p.size_amount, p.size_usd, p.locked_amount, p.locked_usd,
        p.net_collateral_usd, &p.entry_price, p.curtime,
    )?;

    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.order.to_account_info(), &order)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &collateral_custody)?;
    save_account(&ctx.accounts.reserve_custody.to_account_info(), &reserve_custody)?;

    Ok(())
}

// ===========================================================================
// 16. execute_trigger_with_swap
// ===========================================================================
pub fn execute_trigger_with_swap<'info>(
    ctx: Context<'_, '_, '_, 'info, ExecuteTriggerWithSwap<'info>>,
    params: ExecuteTriggerWithSwapParams,
) -> Result<()> {
    msg!("Instruction: ExecuteTriggerWithSwap");

    let phase1a = execute_trigger_swap_phase1a(&ctx, &params)?;
    let phase1b = execute_trigger_swap_phase1b(&ctx, &params, &phase1a)?;
    execute_trigger_swap_phase2(&ctx, &params, phase1b)
}

struct TriggerSwapPhase1a {
    curtime: i64,
    order_id: usize,
    trigger_size: u64,
    authority_bump: u8,
    collateral_decimals: u8,
    side: Side,
    // Position data
    size_amount: u64,
    size_usd: u64,
    collateral_usd: u64,
    locked_amount: u64,
    locked_usd: u64,
    cumulative_lock_fee_snapshot: u128,
    entry_price: OraclePrice,
    // Oracle prices
    target_price: OraclePrice,
    collateral_price: OraclePrice,
    dispensing_price: OraclePrice,
}

struct TriggerSwapPhase1b {
    swap_amount_out: u64,
    close_size: u64,
    close_size_usd: u64,
    close_collateral_usd: u64,
    total_fee_usd: u64,
    locked_delta: u64,
    locked_delta_usd: u64,
    is_full_close: bool,
    curtime: i64,
    order_id: usize,
    collateral_decimals: u8,
    collateral_price: OraclePrice,
    side: Side,
}

#[inline(never)]
fn trigger_swap_load_order_position<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteTriggerWithSwap<'info>>,
    params: &ExecuteTriggerWithSwapParams,
) -> Result<(usize, TriggerOrder, u64, u64, u64, u64, u64, u128, OraclePrice)> {
    let order: Order = load_account(&ctx.accounts.order.to_account_info())?;
    let position: Position = load_account(&ctx.accounts.position.to_account_info())?;

    let order_id = params.order_id as usize;
    let trigger_orders = if params.is_stop_loss { &order.stop_loss_orders } else { &order.take_profit_orders };
    require!(order_id < trigger_orders.len(), PerpetualsError::InvalidOrder);

    let trigger_order = trigger_orders[order_id].clone();
    require!(trigger_order.trigger_size > 0, PerpetualsError::InvalidOrder);
    validate_position_owner(&position, &order.owner)?;

    Ok((order_id, trigger_order,
        position.size_amount, position.size_usd, position.collateral_usd,
        position.locked_amount, position.locked_usd,
        position.cumulative_lock_fee_snapshot, position.entry_price.clone()))
}

#[inline(never)]
fn trigger_swap_load_prices<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteTriggerWithSwap<'info>>,
    curtime: i64,
) -> Result<(OraclePrice, OraclePrice, OraclePrice, u8)> {
    let target_custody: Custody = load_account(&ctx.accounts.target_custody.to_account_info())?;
    let target_price = get_oracle_price(&target_custody, &ctx.accounts.target_oracle_account.to_account_info(), curtime, false)?;
    drop(target_custody);

    let collateral_custody: Custody = load_account(&ctx.accounts.collateral_custody.to_account_info())?;
    let collateral_price = get_oracle_price(&collateral_custody, &ctx.accounts.collateral_oracle_account.to_account_info(), curtime, false)?;
    let collateral_decimals = collateral_custody.decimals;
    drop(collateral_custody);

    let dispensing_custody: Custody = load_account(&ctx.accounts.dispensing_custody.to_account_info())?;
    let dispensing_price = get_oracle_price(&dispensing_custody, &ctx.accounts.dispensing_oracle_account.to_account_info(), curtime, false)?;

    Ok((target_price, collateral_price, dispensing_price, collateral_decimals))
}

#[inline(never)]
fn execute_trigger_swap_phase1a<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteTriggerWithSwap<'info>>,
    params: &ExecuteTriggerWithSwapParams,
) -> Result<TriggerSwapPhase1a> {
    let perpetuals: Perpetuals = load_account(&ctx.accounts.perpetuals.to_account_info())?;
    let market: Market = load_account(&ctx.accounts.market.to_account_info())?;

    require!(
        perpetuals.permissions.allow_close_position && market.permissions.allow_close_position,
        PerpetualsError::InstructionNotAllowed
    );
    validate_market_custodies(&market, &ctx.accounts.target_custody.key(), &ctx.accounts.collateral_custody.key(), &ctx.accounts.pool.key())?;

    let curtime = perpetuals.get_time()?;
    let authority_bump = perpetuals.transfer_authority_bump;
    let side = market.side.clone();

    let (order_id, trigger_order,
        size_amount, size_usd, collateral_usd,
        locked_amount, locked_usd,
        cumulative_lock_fee_snapshot, entry_price) = trigger_swap_load_order_position(ctx, params)?;

    let (target_price, collateral_price, dispensing_price, collateral_decimals) =
        trigger_swap_load_prices(ctx, curtime)?;

    if params.is_stop_loss {
        match side {
            Side::Long => require!(target_price.price <= trigger_order.trigger_price.price, PerpetualsError::InvalidStopLossPrice),
            Side::Short => require!(target_price.price >= trigger_order.trigger_price.price, PerpetualsError::InvalidStopLossPrice),
            _ => return Err(ProgramError::InvalidArgument.into()),
        }
    } else {
        match side {
            Side::Long => require!(target_price.price >= trigger_order.trigger_price.price, PerpetualsError::InvalidTakeProfitPrice),
            Side::Short => require!(target_price.price <= trigger_order.trigger_price.price, PerpetualsError::InvalidTakeProfitPrice),
            _ => return Err(ProgramError::InvalidArgument.into()),
        }
    }

    Ok(TriggerSwapPhase1a {
        curtime,
        order_id,
        trigger_size: trigger_order.trigger_size,
        authority_bump,
        collateral_decimals,
        side,
        size_amount,
        size_usd,
        collateral_usd,
        locked_amount,
        locked_usd,
        cumulative_lock_fee_snapshot,
        entry_price,
        target_price,
        collateral_price,
        dispensing_price,
    })
}

#[inline(never)]
fn execute_trigger_swap_phase1b<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteTriggerWithSwap<'info>>,
    _params: &ExecuteTriggerWithSwapParams,
    a: &TriggerSwapPhase1a,
) -> Result<TriggerSwapPhase1b> {
    let pool: Box<Pool> = Box::new(load_account(&ctx.accounts.pool.to_account_info())?);
    let target_custody: Box<Custody> = Box::new(load_account(&ctx.accounts.target_custody.to_account_info())?);
    let collateral_custody: Box<Custody> = Box::new(load_account(&ctx.accounts.collateral_custody.to_account_info())?);
    let dispensing_custody: Box<Custody> = Box::new(load_account(&ctx.accounts.dispensing_custody.to_account_info())?);

    let is_full_close = a.trigger_size >= a.size_amount;
    let close_size = if is_full_close { a.size_amount } else { a.trigger_size };

    let close_size_usd = if is_full_close {
        a.size_usd
    } else {
        let ratio = math::checked_decimal_div(close_size as u128, 0, a.size_amount as u128, 0, math::BPS_DECIMALS)?;
        math::checked_as_u64(math::checked_decimal_mul(a.size_usd as u128, 0, ratio, math::BPS_DECIMALS, 0)?)?
    };

    let exit_price = pool.get_exit_price(&a.target_price, &a.side, &target_custody)?;
    let (profit_usd, loss_usd) = pool.get_pnl_usd(&a.entry_price, &exit_price, &a.side, close_size_usd)?;

    let exit_fee_usd = pool.get_exit_fee(close_size_usd, &target_custody)?;
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(close_size_usd, a.cumulative_lock_fee_snapshot)?;
    let total_fee_usd = math::checked_add(exit_fee_usd, borrow_fee_usd)?;

    let close_collateral_usd = if is_full_close {
        a.collateral_usd
    } else {
        let ratio = math::checked_decimal_div(close_size as u128, 0, a.size_amount as u128, 0, math::BPS_DECIMALS)?;
        math::checked_as_u64(math::checked_decimal_mul(a.collateral_usd as u128, 0, ratio, math::BPS_DECIMALS, 0)?)?
    };

    let close_amount = pool.get_close_amount(&a.collateral_price, close_size_usd, close_collateral_usd, profit_usd, loss_usd, total_fee_usd, &collateral_custody)?;
    let (swap_amount_out, _, _) = pool.get_swap_amount(&a.collateral_price, &a.dispensing_price, close_amount, &collateral_custody, &dispensing_custody)?;

    // Transfer to user
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[a.authority_bump]];
    transfer_tokens_from_custody(
        &ctx.accounts.dispensing_custody_token_account.to_account_info(),
        &ctx.accounts.receiving_account.to_account_info(),
        &ctx.accounts.transfer_authority.to_account_info(),
        &ctx.accounts.receiving_token_program.to_account_info(),
        swap_amount_out,
        authority_seeds,
    )?;

    let locked_delta = if is_full_close {
        a.locked_amount
    } else {
        let ratio = math::checked_decimal_div(close_size as u128, 0, a.size_amount as u128, 0, math::BPS_DECIMALS)?;
        math::checked_as_u64(math::checked_decimal_mul(a.locked_amount as u128, 0, ratio, math::BPS_DECIMALS, 0)?)?
    };
    let locked_delta_usd = if is_full_close {
        a.locked_usd
    } else {
        let ratio = math::checked_decimal_div(close_size as u128, 0, a.size_amount as u128, 0, math::BPS_DECIMALS)?;
        math::checked_as_u64(math::checked_decimal_mul(a.locked_usd as u128, 0, ratio, math::BPS_DECIMALS, 0)?)?
    };

    Ok(TriggerSwapPhase1b {
        swap_amount_out,
        close_size,
        close_size_usd,
        close_collateral_usd,
        total_fee_usd,
        locked_delta,
        locked_delta_usd,
        is_full_close,
        curtime: a.curtime,
        order_id: a.order_id,
        collateral_decimals: a.collateral_decimals,
        collateral_price: a.collateral_price.clone(),
        side: a.side.clone(),
    })
}

#[inline(never)]
fn execute_trigger_swap_phase2<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteTriggerWithSwap<'info>>,
    params: &ExecuteTriggerWithSwapParams,
    p: TriggerSwapPhase1b,
) -> Result<()> {
    let mut market: Market = load_account(&ctx.accounts.market.to_account_info())?;
    let mut collateral_custody: Box<Custody> = Box::new(load_account(&ctx.accounts.collateral_custody.to_account_info())?);
    let mut dispensing_custody: Box<Custody> = Box::new(load_account(&ctx.accounts.dispensing_custody.to_account_info())?);
    let mut position: Position = load_account(&ctx.accounts.position.to_account_info())?;
    let mut order: Box<Order> = Box::new(load_account(&ctx.accounts.order.to_account_info())?);

    collateral_custody.unlock_funds(p.locked_delta)?;
    let collateral_amount_token = p.collateral_price.get_token_amount(p.close_collateral_usd, p.collateral_decimals)?;
    collateral_custody.remove_position(&p.side, collateral_amount_token, p.locked_delta)?;
    collateral_custody.fees_stats.accrued = collateral_custody.fees_stats.accrued
        .checked_add(p.total_fee_usd as u128)
        .ok_or(error!(PerpetualsError::MathOverflow))?;
    collateral_custody.update_borrow_rate(p.curtime)?;

    dispensing_custody.assets.owned = dispensing_custody.assets.owned.saturating_sub(p.swap_amount_out);
    dispensing_custody.update_borrow_rate(p.curtime)?;

    market_remove_position(&mut market, p.close_size, p.close_size_usd, p.locked_delta, p.locked_delta_usd, p.close_collateral_usd, p.is_full_close, p.curtime)?;

    if p.is_full_close {
        position.is_active = false;
        position.size_amount = 0;
        position.size_usd = 0;
        position.collateral_usd = 0;
        position.locked_amount = 0;
        position.locked_usd = 0;
    } else {
        position.size_amount = math::checked_sub(position.size_amount, p.close_size)?;
        position.size_usd = math::checked_sub(position.size_usd, p.close_size_usd)?;
        position.locked_amount = position.locked_amount.saturating_sub(p.locked_delta);
        position.locked_usd = position.locked_usd.saturating_sub(p.locked_delta_usd);
        position.collateral_usd = position.collateral_usd.saturating_sub(p.close_collateral_usd);
    }
    position.update_time = p.curtime;

    if params.is_stop_loss {
        order.stop_loss_orders[p.order_id] = TriggerOrder::default();
        order.open_sl = order.open_sl.saturating_sub(1);
    } else {
        order.take_profit_orders[p.order_id] = TriggerOrder::default();
        order.open_tp = order.open_tp.saturating_sub(1);
    }

    save_account(&ctx.accounts.position.to_account_info(), &position)?;
    save_account(&ctx.accounts.order.to_account_info(), &*order)?;
    save_account(&ctx.accounts.market.to_account_info(), &market)?;
    save_account(&ctx.accounts.collateral_custody.to_account_info(), &*collateral_custody)?;
    save_account(&ctx.accounts.dispensing_custody.to_account_info(), &*dispensing_custody)?;

    Ok(())
}
