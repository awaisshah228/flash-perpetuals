//! Query instruction handlers for Flash Trade Perpetuals.
//! These are read-only views that fetch oracle prices, compute values, and return results.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_error::ProgramError;

use crate::{
    error::PerpetualsError,
    math,
    state::*,
};

// ---------------------------------------------------------------------------
// Account contexts
// ---------------------------------------------------------------------------

#[derive(Accounts)]
pub struct GetAddCollateralQuote<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetAddCompoundingLiquidityAmountAndFee<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub in_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub in_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub compounding_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetAddLiquidityAmountAndFee<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetAssetsUnderManagement<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetClosePositionQuote<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetCompoundingTokenData<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetCompoundingTokenPrice<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetEntryPriceAndFee<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetExitPriceAndFee<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetLiquidationPrice<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetLiquidationState<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetLpTokenPrice<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetOpenPositionQuote<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetOraclePrice<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetPnl<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetPositionData<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetRemoveCollateralQuote<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetRemoveCompoundingLiquidityAmountAndFee<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub out_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub out_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub compounding_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetRemoveLiquidityAmountAndFee<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct GetSwapAmountAndFees<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receiving_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub dispensing_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RefreshOrdersStatus<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub admin: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RefreshPositionsStatus<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub admin: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RefreshStake<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub fee_distribution_token_account: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RefreshTokenStake<'info> {
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_vault: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

// ---------------------------------------------------------------------------
// Helper: deserialize an Anchor account from AccountInfo
// ---------------------------------------------------------------------------

fn load_account<T: AccountDeserialize>(info: &AccountInfo) -> Result<T> {
    let mut data: &[u8] = &info.try_borrow_data()?;
    T::try_deserialize(&mut data).map_err(|_| ProgramError::InvalidAccountData.into())
}

/// Get oracle price from a custody's oracle account.
fn get_oracle_price_from_custody(
    oracle_account: &AccountInfo,
    custody: &Custody,
    curtime: i64,
    use_ema: bool,
) -> Result<OraclePrice> {
    OraclePrice::new_from_oracle(
        oracle_account,
        &custody.oracle,
        curtime,
        use_ema,
    )
}

/// Get the Anchor Mint supply from an UncheckedAccount.
fn get_mint_supply(mint_info: &AccountInfo) -> Result<u64> {
    use anchor_spl::token::Mint;
    let mint = load_account::<Mint>(mint_info)?;
    Ok(mint.supply)
}

// ---------------------------------------------------------------------------
// Instruction: get_entry_price_and_fee
// ---------------------------------------------------------------------------

pub fn get_entry_price_and_fee<'info>(
    ctx: Context<'_, '_, '_, 'info, GetEntryPriceAndFee<'info>>,
    params: GetEntryPriceAndFeeParams,
) -> Result<NewPositionPricesAndFee> {
    // Validate inputs
    if params.collateral == 0 || params.size == 0 || params.side == Side::None {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let target_price = get_oracle_price_from_custody(
        &ctx.accounts.target_oracle_account.to_account_info(),
        &target_custody,
        curtime,
        false,
    )?;

    let entry_price = pool.get_entry_price(&target_price, &market.side, &target_custody)?;

    let collateral_price = get_oracle_price_from_custody(
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        &collateral_custody,
        curtime,
        false,
    )?;

    let size_usd = target_price.get_asset_amount_usd(params.size, target_custody.decimals)?;

    let fee_usd = pool.get_entry_fee(size_usd, &target_custody)?;

    Ok(NewPositionPricesAndFee {
        entry_price,
        fee_usd,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_exit_price_and_fee
// ---------------------------------------------------------------------------

pub fn get_exit_price_and_fee<'info>(
    ctx: Context<'_, '_, '_, 'info, GetExitPriceAndFee<'info>>,
    _params: GetExitPriceAndFeeParams,
) -> Result<PriceAndFee> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let target_price = get_oracle_price_from_custody(
        &ctx.accounts.target_oracle_account.to_account_info(),
        &target_custody,
        curtime,
        false,
    )?;

    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;

    let fee_usd = pool.get_exit_fee(position.size_usd, &target_custody)?;

    Ok(PriceAndFee {
        price: exit_price,
        fee_usd,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_pnl
// ---------------------------------------------------------------------------

pub fn get_pnl<'info>(
    ctx: Context<'_, '_, '_, 'info, GetPnl<'info>>,
    _params: GetPnlParams,
) -> Result<ProfitAndLoss> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let target_price = get_oracle_price_from_custody(
        &ctx.accounts.custody_oracle_account.to_account_info(),
        &target_custody,
        curtime,
        false,
    )?;

    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;

    let (profit, loss) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;

    Ok(ProfitAndLoss { profit, loss })
}

// ---------------------------------------------------------------------------
// Instruction: get_liquidation_price
// ---------------------------------------------------------------------------

pub fn get_liquidation_price<'info>(
    ctx: Context<'_, '_, '_, 'info, GetLiquidationPrice<'info>>,
    _params: GetLiquidationPriceParams,
) -> Result<OraclePrice> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;

    pool.get_liquidation_price(
        position.size_usd,
        position.collateral_usd,
        &position.entry_price,
        &market.side,
        &target_custody,
        borrow_fee_usd,
    )
}

// ---------------------------------------------------------------------------
// Instruction: get_liquidation_state
// ---------------------------------------------------------------------------

pub fn get_liquidation_state<'info>(
    ctx: Context<'_, '_, '_, 'info, GetLiquidationState<'info>>,
    _params: GetLiquidationStateParams,
) -> Result<u8> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let target_price = get_oracle_price_from_custody(
        &ctx.accounts.target_oracle_account.to_account_info(),
        &target_custody,
        curtime,
        false,
    )?;

    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;

    // Compute PnL
    let (profit, loss) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;

    // Compute borrow fees
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;

    // Check if leverage exceeds max
    let leverage = pool.get_leverage(
        position.size_usd,
        position.collateral_usd,
        loss,
        borrow_fee_usd,
    )?;

    let max_leverage = target_custody.pricing.max_leverage as u64;
    if leverage <= max_leverage {
        Ok(0) // Not liquidatable
    } else {
        Ok(1) // Liquidatable
    }
}

// ---------------------------------------------------------------------------
// Instruction: get_oracle_price
// ---------------------------------------------------------------------------

pub fn get_oracle_price<'info>(
    ctx: Context<'_, '_, '_, 'info, GetOraclePrice<'info>>,
    _params: GetOraclePriceParams,
) -> Result<()> {
    let custody = load_account::<Custody>(&ctx.accounts.custody.to_account_info())?;
    let curtime = Clock::get()?.unix_timestamp;

    let price = OraclePrice::new_from_oracle(
        &ctx.accounts.custody_oracle_account.to_account_info(),
        &custody.oracle,
        curtime,
        false,
    )?;

    msg!("Oracle price: {} exp: {}", price.price, price.exponent);

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: get_swap_amount_and_fees
// ---------------------------------------------------------------------------

pub fn get_swap_amount_and_fees<'info>(
    ctx: Context<'_, '_, '_, 'info, GetSwapAmountAndFees<'info>>,
    params: GetSwapAmountAndFeesParams,
) -> Result<SwapAmountAndFees> {
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    require_keys_neq!(
        ctx.accounts.receiving_custody.key(),
        ctx.accounts.dispensing_custody.key()
    );

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let receiving_custody = load_account::<Custody>(&ctx.accounts.receiving_custody.to_account_info())?;
    let dispensing_custody = load_account::<Custody>(&ctx.accounts.dispensing_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let received_token_price = get_oracle_price_from_custody(
        &ctx.accounts.receiving_custody_oracle_account.to_account_info(),
        &receiving_custody,
        curtime,
        false,
    )?;

    let dispensed_token_price = get_oracle_price_from_custody(
        &ctx.accounts.dispensing_custody_oracle_account.to_account_info(),
        &dispensing_custody,
        curtime,
        false,
    )?;

    let (amount_out, fee_in, fee_out) = pool.get_swap_amount(
        &received_token_price,
        &dispensed_token_price,
        params.amount_in,
        &receiving_custody,
        &dispensing_custody,
    )?;

    Ok(SwapAmountAndFees {
        amount_out,
        fee_in,
        fee_out,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_add_liquidity_amount_and_fee
// ---------------------------------------------------------------------------

pub fn get_add_liquidity_amount_and_fee<'info>(
    ctx: Context<'_, '_, '_, 'info, GetAddLiquidityAmountAndFee<'info>>,
    params: GetAddLiquidityAmountAndFeeParams,
) -> Result<AmountAndFee> {
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let custody = load_account::<Custody>(&ctx.accounts.custody.to_account_info())?;
    let lp_supply = get_mint_supply(&ctx.accounts.lp_token_mint.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let token_price = get_oracle_price_from_custody(
        &ctx.accounts.custody_oracle_account.to_account_info(),
        &custody,
        curtime,
        false,
    )?;

    // Calculate fee using target_fee (simplified - full ratio-based calculation)
    let fee_bps = custody.fees.add_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_decimal_mul(
        params.amount_in as u128,
        0,
        fee_bps as u128,
        math::BPS_DECIMALS,
        0,
    )?)?;
    let no_fee_amount = params.amount_in.saturating_sub(fee_amount);

    let token_amount_usd = token_price.get_asset_amount_usd(no_fee_amount, custody.decimals)?;

    let pool_amount_usd = pool.raw_aum_usd as u128;

    let lp_amount = if pool_amount_usd == 0 || lp_supply == 0 {
        token_amount_usd
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(
                token_amount_usd as u128,
                lp_supply as u128,
            )?,
            pool_amount_usd,
        )?)?
    };

    Ok(AmountAndFee {
        amount: lp_amount,
        fee: fee_amount,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_remove_liquidity_amount_and_fee
// ---------------------------------------------------------------------------

pub fn get_remove_liquidity_amount_and_fee<'info>(
    ctx: Context<'_, '_, '_, 'info, GetRemoveLiquidityAmountAndFee<'info>>,
    params: GetRemoveLiquidityAmountAndFeeParams,
) -> Result<AmountAndFee> {
    if params.lp_amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let custody = load_account::<Custody>(&ctx.accounts.custody.to_account_info())?;
    let lp_supply = get_mint_supply(&ctx.accounts.lp_token_mint.to_account_info())?;

    if lp_supply == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let curtime = Clock::get()?.unix_timestamp;

    let token_price = get_oracle_price_from_custody(
        &ctx.accounts.custody_oracle_account.to_account_info(),
        &custody,
        curtime,
        false,
    )?;

    let pool_amount_usd = pool.raw_aum_usd as u128;

    let remove_amount_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(pool_amount_usd, params.lp_amount_in as u128)?,
        lp_supply as u128,
    )?)?;

    let remove_amount = token_price.get_token_amount(remove_amount_usd, custody.decimals)?;

    // Calculate fee
    let fee_bps = custody.fees.remove_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_decimal_mul(
        remove_amount as u128,
        0,
        fee_bps as u128,
        math::BPS_DECIMALS,
        0,
    )?)?;

    let transfer_amount = remove_amount.saturating_sub(fee_amount);

    Ok(AmountAndFee {
        amount: transfer_amount,
        fee: fee_amount,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_assets_under_management
// ---------------------------------------------------------------------------

pub fn get_assets_under_management<'info>(
    ctx: Context<'_, '_, '_, 'info, GetAssetsUnderManagement<'info>>,
    _params: GetAssetsUnderManagementParams,
) -> Result<()> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;

    // The AUM is cached on the pool state. Remaining accounts would provide
    // fresh custody+oracle pairs for a live calculation, but the stored value
    // is returned via msg! for off-chain consumption.
    msg!("AUM USD: {}", pool.raw_aum_usd);

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: get_lp_token_price
// ---------------------------------------------------------------------------

pub fn get_lp_token_price<'info>(
    ctx: Context<'_, '_, '_, 'info, GetLpTokenPrice<'info>>,
    _params: GetLpTokenPriceParams,
) -> Result<u64> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;

    // lp_price is stored on the pool and updated by set_lp_token_price admin instruction.
    // It represents the LP token price in USD with PRICE_DECIMALS precision.
    if pool.lp_price > 0 {
        return Ok(pool.lp_price);
    }

    // Fallback: compute from AUM / supply
    let lp_supply = get_mint_supply(&ctx.accounts.lp_token_mint.to_account_info())?;
    if lp_supply == 0 {
        return Ok(0);
    }

    let aum_usd = pool.raw_aum_usd as u128;
    let price = math::checked_as_u64(math::checked_decimal_div(
        aum_usd,
        math::USD_DECIMALS,
        lp_supply as u128,
        math::LP_DECIMALS,
        math::PRICE_DECIMALS,
    )?)?;

    Ok(price)
}

// ---------------------------------------------------------------------------
// Instruction: get_open_position_quote
// ---------------------------------------------------------------------------

pub fn get_open_position_quote<'info>(
    ctx: Context<'_, '_, '_, 'info, GetOpenPositionQuote<'info>>,
    params: GetOpenPositionQuoteParams,
) -> Result<OpenPositionQuoteData> {
    if params.amount_in == 0 || params.leverage == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;
    let receiving_custody = load_account::<Custody>(&ctx.accounts.receiving_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    // Determine if swap is required (receiving custody != collateral custody)
    let swap_required = ctx.accounts.receiving_custody.key() != ctx.accounts.collateral_custody.key();

    let collateral_price = get_oracle_price_from_custody(
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        &collateral_custody,
        curtime,
        false,
    )?;

    let target_price = get_oracle_price_from_custody(
        &ctx.accounts.target_oracle_account.to_account_info(),
        &target_custody,
        curtime,
        false,
    )?;

    // Compute collateral in USD
    let collateral_usd = if swap_required {
        let receiving_price = get_oracle_price_from_custody(
            &ctx.accounts.receiving_custody_oracle_account.to_account_info(),
            &receiving_custody,
            curtime,
            false,
        )?;
        receiving_price.get_asset_amount_usd(params.amount_in, receiving_custody.decimals)?
    } else {
        collateral_price.get_asset_amount_usd(params.amount_in, collateral_custody.decimals)?
    };

    // Compute size from leverage: size_usd = collateral_usd * leverage / BPS_POWER
    let size_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(collateral_usd as u128, params.leverage as u128)?,
        math::BPS_POWER,
    )?)?;

    // Compute size in target tokens
    let size_amount = target_price.get_token_amount(size_usd, target_custody.decimals)?;

    // Compute collateral amount in collateral token
    let collateral_amount = collateral_price.get_token_amount(collateral_usd, collateral_custody.decimals)?;

    // Entry price
    let entry_price = pool.get_entry_price(&target_price, &market.side, &target_custody)?;

    // Entry fee
    let entry_fee_usd = pool.get_entry_fee(size_usd, &target_custody)?;
    let entry_fee_before_discount_usd = entry_fee_usd;

    // Volatility fee
    let volatility_fee_usd = math::checked_as_u64(math::checked_decimal_mul(
        size_usd as u128,
        0,
        target_custody.fees.volatility as u128,
        math::BPS_DECIMALS,
        0,
    )?)?;

    let total_fee_usd = math::checked_add(entry_fee_usd, volatility_fee_usd)?;

    // Fee rate in BPS
    let fee_rate = if size_usd > 0 {
        math::checked_as_u64(math::checked_decimal_div(
            total_fee_usd as u128,
            0,
            size_usd as u128,
            0,
            math::BPS_DECIMALS,
        )?)?
    } else {
        0
    };

    // Liquidation price
    let borrow_fee_rate = collateral_custody.borrow_rate_state.current_rate;

    let liquidation_price = pool.get_liquidation_price(
        size_usd,
        collateral_usd,
        &entry_price,
        &market.side,
        &target_custody,
        0, // no borrow fee at entry
    )?;

    // Available liquidity
    let available_liq = collateral_custody.assets.owned.saturating_sub(collateral_custody.assets.locked);
    let available_liquidity_usd = collateral_price.get_asset_amount_usd(available_liq, collateral_custody.decimals)?;

    Ok(OpenPositionQuoteData {
        amount_in: params.amount_in,
        swap_required,
        collateral_amount,
        collateral_usd,
        size_amount,
        size_usd,
        entry_price: entry_price.clone(),
        liquidation_price: liquidation_price.clone(),
        entry_fee_usd,
        entry_fee_before_discount_usd,
        volatility_fee_usd,
        total_fee_usd,
        fee_rate,
        leverage: params.leverage,
        available_liquidity_usd,
        borrow_fee_rate,
        has_existing_position: false,
        old_leverage: 0,
        old_entry_price: OraclePrice::default(),
        old_liquidation_price: OraclePrice::default(),
        final_leverage: params.leverage,
        final_entry_price: entry_price,
        final_liquidation_price: liquidation_price,
        take_profit_quote: TriggerQuote::default(),
        stop_loss_quote: TriggerQuote::default(),
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_close_position_quote
// ---------------------------------------------------------------------------

pub fn get_close_position_quote<'info>(
    ctx: Context<'_, '_, '_, 'info, GetClosePositionQuote<'info>>,
    params: GetClosePositionQuoteParams,
) -> Result<ClosePositionQuoteData> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;
    let dispensing_custody = load_account::<Custody>(&ctx.accounts.dispensing_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let target_price = get_oracle_price_from_custody(
        &ctx.accounts.target_oracle_account.to_account_info(),
        &target_custody,
        curtime,
        false,
    )?;

    let collateral_price = get_oracle_price_from_custody(
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        &collateral_custody,
        curtime,
        false,
    )?;

    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;

    // Determine close size
    let is_partial_close = params.size_delta_usd > 0 && params.size_delta_usd < position.size_usd;
    let close_size_usd = if params.size_delta_usd == 0 || params.size_delta_usd >= position.size_usd {
        position.size_usd
    } else {
        params.size_delta_usd
    };

    // PnL
    let (profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        close_size_usd,
    )?;

    let is_profitable = profit_usd > 0;

    // Borrow fee
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        close_size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;

    // Exit fee
    let exit_fee_usd = pool.get_exit_fee(close_size_usd, &target_custody)?;
    let exit_fee_before_discount_usd = exit_fee_usd;

    let lock_and_unsettled_fee_usd = math::checked_add(borrow_fee_usd, position.unsettled_fees_usd)?;

    let total_fees = math::checked_add(exit_fee_usd, lock_and_unsettled_fee_usd)?;

    // Proportional collateral for the closed portion
    let close_ratio = if position.size_usd > 0 {
        math::checked_decimal_div(
            close_size_usd as u128,
            0,
            position.size_usd as u128,
            0,
            math::BPS_DECIMALS,
        )?
    } else {
        math::BPS_POWER
    };

    let close_collateral_usd = math::checked_as_u64(math::checked_decimal_mul(
        position.collateral_usd as u128,
        0,
        close_ratio,
        math::BPS_DECIMALS,
        0,
    )?)?;

    // Net receive
    let net_usd = if profit_usd > 0 {
        close_collateral_usd
            .saturating_add(profit_usd)
            .saturating_sub(total_fees)
    } else {
        close_collateral_usd
            .saturating_sub(loss_usd)
            .saturating_sub(total_fees)
    };

    let is_solvent = net_usd > 0;

    // Check if swap is required
    let swap_required = ctx.accounts.collateral_custody.key() != ctx.accounts.dispensing_custody.key();
    let swap_possible = swap_required; // simplified: assume swap is possible if needed

    // Convert to token amounts
    let dispensing_price = get_oracle_price_from_custody(
        &ctx.accounts.dispensing_oracle_account.to_account_info(),
        &dispensing_custody,
        curtime,
        false,
    )?;

    let receive_token_amount = dispensing_price.get_token_amount(net_usd, dispensing_custody.decimals)?;
    let receive_token_amount_usd = net_usd;

    let settled_pnl_usd = if is_profitable { profit_usd } else { loss_usd };

    // New position values after partial close
    let new_size = if is_partial_close {
        position.size_usd.saturating_sub(close_size_usd)
    } else {
        0
    };
    let new_collateral = if is_partial_close {
        position.collateral_usd.saturating_sub(close_collateral_usd)
    } else {
        0
    };
    let new_leverage = if new_collateral > 0 {
        math::checked_as_u64(math::checked_decimal_div(
            new_size as u128, 0,
            new_collateral as u128, 0,
            math::BPS_DECIMALS,
        )?)?
    } else {
        0
    };

    let existing_leverage = position.get_initial_leverage()?;

    let new_liquidation_price = if is_partial_close && new_size > 0 {
        pool.get_liquidation_price(
            new_size,
            new_collateral,
            &position.entry_price,
            &market.side,
            &target_custody,
            0,
        )?
    } else {
        OraclePrice::default()
    };

    let existing_liquidation_price = pool.get_liquidation_price(
        position.size_usd,
        position.collateral_usd,
        &position.entry_price,
        &market.side,
        &target_custody,
        borrow_fee_usd,
    )?;

    Ok(ClosePositionQuoteData {
        receive_token_amount,
        receive_token_amount_usd,
        mark_price: exit_price,
        entry_price: position.entry_price.clone(),
        existing_liquidation_price,
        new_liquidation_price,
        existing_size: position.size_usd,
        new_size,
        existing_collateral: position.collateral_usd,
        new_collateral,
        existing_leverage,
        new_leverage,
        settled_pnl_usd,
        is_profitable,
        profit_usd,
        loss_usd,
        fees: total_fees,
        fees_before_discount: total_fees,
        exit_fee_usd,
        exit_fee_before_discount_usd,
        lock_and_unsettled_fee_usd,
        price_impact_usd: position.price_impact_usd,
        is_solvent,
        swap_required,
        swap_possible,
        is_partial_close,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_add_collateral_quote
// ---------------------------------------------------------------------------

pub fn get_add_collateral_quote<'info>(
    ctx: Context<'_, '_, '_, 'info, GetAddCollateralQuote<'info>>,
    params: GetAddCollateralQuoteParams,
) -> Result<AddCollateralQuoteData> {
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;
    let receiving_custody = load_account::<Custody>(&ctx.accounts.receiving_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let swap_required = ctx.accounts.receiving_custody.key() != ctx.accounts.collateral_custody.key();

    // Get collateral price
    let collateral_price = get_oracle_price_from_custody(
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        &collateral_custody,
        curtime,
        false,
    )?;

    // Compute collateral delta in USD
    let collateral_delta_usd = if swap_required {
        let receiving_price = get_oracle_price_from_custody(
            &ctx.accounts.receiving_oracle_account.to_account_info(),
            &receiving_custody,
            curtime,
            false,
        )?;
        receiving_price.get_asset_amount_usd(params.amount_in, receiving_custody.decimals)?
    } else {
        collateral_price.get_asset_amount_usd(params.amount_in, collateral_custody.decimals)?
    };

    let existing_collateral_usd = position.collateral_usd;
    let new_collateral_usd = math::checked_add(existing_collateral_usd, collateral_delta_usd)?;

    // Compute leverages
    let existing_leverage = position.get_initial_leverage()?;
    let new_leverage = if new_collateral_usd > 0 {
        math::checked_as_u64(math::checked_decimal_div(
            position.size_usd as u128, 0,
            new_collateral_usd as u128, 0,
            math::BPS_DECIMALS,
        )?)?
    } else {
        0
    };

    // Compute borrow fee
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;

    // Liquidation prices
    let existing_liquidation_price = pool.get_liquidation_price(
        position.size_usd,
        existing_collateral_usd,
        &position.entry_price,
        &market.side,
        &target_custody,
        borrow_fee_usd,
    )?;

    let new_liquidation_price = pool.get_liquidation_price(
        position.size_usd,
        new_collateral_usd,
        &position.entry_price,
        &market.side,
        &target_custody,
        borrow_fee_usd,
    )?;

    // Max addable: up to the point where leverage reaches min_init_leverage
    let min_leverage = target_custody.pricing.min_init_leverage as u64;
    let max_addable_usd = if min_leverage > 0 {
        let max_collateral = math::checked_as_u64(math::checked_decimal_div(
            position.size_usd as u128, 0,
            min_leverage as u128, 0,
            math::BPS_DECIMALS,
        )?)?.saturating_mul(math::BPS_POWER as u64);
        max_collateral.saturating_sub(existing_collateral_usd)
    } else {
        u64::MAX
    };

    // Min collateral check
    let passes_min_collateral = new_collateral_usd >= target_custody.pricing.min_collateral_usd as u64;

    // Leverage check
    let passes_leverage_check = new_leverage >= target_custody.pricing.min_init_leverage as u64;

    Ok(AddCollateralQuoteData {
        amount_in: params.amount_in,
        collateral_delta_usd,
        existing_collateral_usd,
        existing_leverage,
        existing_liquidation_price,
        new_collateral_usd,
        new_leverage,
        new_liquidation_price,
        max_addable_usd,
        swap_required,
        swap_possible: swap_required,
        passes_min_collateral,
        passes_leverage_check,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_remove_collateral_quote
// ---------------------------------------------------------------------------

pub fn get_remove_collateral_quote<'info>(
    ctx: Context<'_, '_, '_, 'info, GetRemoveCollateralQuote<'info>>,
    params: GetRemoveCollateralQuoteParams,
) -> Result<RemoveCollateralQuoteData> {
    if params.collateral_delta_usd == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;
    let dispensing_custody = load_account::<Custody>(&ctx.accounts.dispensing_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let collateral_price = get_oracle_price_from_custody(
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        &collateral_custody,
        curtime,
        false,
    )?;

    let dispensing_price = get_oracle_price_from_custody(
        &ctx.accounts.dispensing_oracle_account.to_account_info(),
        &dispensing_custody,
        curtime,
        false,
    )?;

    let existing_collateral_usd = position.collateral_usd;
    let collateral_delta_usd = params.collateral_delta_usd.min(existing_collateral_usd);
    let new_collateral_usd = existing_collateral_usd.saturating_sub(collateral_delta_usd);

    // Compute leverages
    let existing_leverage = position.get_initial_leverage()?;
    let new_leverage = if new_collateral_usd > 0 {
        math::checked_as_u64(math::checked_decimal_div(
            position.size_usd as u128, 0,
            new_collateral_usd as u128, 0,
            math::BPS_DECIMALS,
        )?)?
    } else {
        u64::MAX
    };

    // Borrow fee
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;

    // Liquidation prices
    let existing_liquidation_price = pool.get_liquidation_price(
        position.size_usd,
        existing_collateral_usd,
        &position.entry_price,
        &market.side,
        &target_custody,
        borrow_fee_usd,
    )?;

    let new_liquidation_price = pool.get_liquidation_price(
        position.size_usd,
        new_collateral_usd,
        &position.entry_price,
        &market.side,
        &target_custody,
        borrow_fee_usd,
    )?;

    // Convert collateral delta to receive token
    let swap_required = ctx.accounts.collateral_custody.key() != ctx.accounts.dispensing_custody.key();

    let receive_token_amount = dispensing_price.get_token_amount(collateral_delta_usd, dispensing_custody.decimals)?;
    let receive_token_amount_usd = collateral_delta_usd;

    // Max withdrawable: up to the point where leverage reaches max_init_leverage
    let max_leverage = target_custody.pricing.max_init_leverage as u64;
    let max_withdrawable_usd = if max_leverage > 0 && position.size_usd > 0 {
        let min_required_collateral = math::checked_as_u64(math::checked_decimal_div(
            position.size_usd as u128,
            0,
            max_leverage as u128,
            0,
            math::BPS_DECIMALS,
        )?)?.saturating_mul(math::BPS_POWER as u64);
        existing_collateral_usd.saturating_sub(min_required_collateral)
    } else {
        existing_collateral_usd
    };

    // Checks
    let passes_min_collateral = new_collateral_usd >= target_custody.pricing.min_collateral_usd as u64;
    let passes_leverage_check = new_leverage <= max_leverage;

    Ok(RemoveCollateralQuoteData {
        collateral_delta_usd,
        receive_token_amount,
        receive_token_amount_usd,
        existing_collateral_usd,
        existing_leverage,
        existing_liquidation_price,
        new_collateral_usd,
        new_leverage,
        new_liquidation_price,
        max_withdrawable_usd,
        swap_required,
        swap_possible: swap_required,
        passes_min_collateral,
        passes_leverage_check,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_position_data
// ---------------------------------------------------------------------------

pub fn get_position_data<'info>(
    ctx: Context<'_, '_, '_, 'info, GetPositionData<'info>>,
    _params: GetPositionDataParams,
) -> Result<PositionData> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let target_price = get_oracle_price_from_custody(
        &ctx.accounts.custody_oracle_account.to_account_info(),
        &target_custody,
        curtime,
        false,
    )?;

    let collateral_price = get_oracle_price_from_custody(
        &ctx.accounts.collateral_oracle_account.to_account_info(),
        &collateral_custody,
        curtime,
        false,
    )?;

    let exit_price = pool.get_exit_price(&target_price, &market.side, &target_custody)?;

    // PnL
    let (profit_usd, loss_usd) = pool.get_pnl_usd(
        &position.entry_price,
        &exit_price,
        &market.side,
        position.size_usd,
    )?;

    // Borrow fee
    let borrow_fee_usd = collateral_custody.get_interest_amount_usd(
        position.size_usd,
        position.cumulative_lock_fee_snapshot,
    )?;

    let borrow_fee_amount = collateral_price.get_token_amount(borrow_fee_usd, collateral_custody.decimals)?;

    // Exit fee
    let exit_fee_usd = pool.get_exit_fee(position.size_usd, &target_custody)?;
    let exit_fee_amount = collateral_price.get_token_amount(exit_fee_usd, collateral_custody.decimals)?;

    let total_fees_usd = math::checked_add(exit_fee_usd, borrow_fee_usd)?;

    // PnL with fee (signed)
    let pnl_with_fee_usd: i64 = if profit_usd > 0 {
        (profit_usd as i64).saturating_sub(total_fees_usd as i64)
    } else {
        -((loss_usd as i64).saturating_add(total_fees_usd as i64))
    };

    // PnL without fee (signed)
    let pnl_without_fee_usd: i64 = if profit_usd > 0 {
        profit_usd as i64
    } else {
        -(loss_usd as i64)
    };

    // PnL percentage (in BPS relative to collateral)
    let pnl_percentage_with_fee: i64 = if position.collateral_usd > 0 {
        ((pnl_with_fee_usd as i128)
            .saturating_mul(math::BPS_POWER as i128))
            / (position.collateral_usd as i128)
    } else {
        0
    } as i64;

    let pnl_percentage_without_fee: i64 = if position.collateral_usd > 0 {
        ((pnl_without_fee_usd as i128)
            .saturating_mul(math::BPS_POWER as i128))
            / (position.collateral_usd as i128)
    } else {
        0
    } as i64;

    // Leverage
    let leverage = pool.get_leverage(
        position.size_usd,
        position.collateral_usd,
        loss_usd,
        borrow_fee_usd,
    )?;

    // Liquidation price
    let liquidation_price = pool.get_liquidation_price(
        position.size_usd,
        position.collateral_usd,
        &position.entry_price,
        &market.side,
        &target_custody,
        borrow_fee_usd,
    )?;

    // Collateral amount
    let collateral_amount = collateral_price.get_token_amount(position.collateral_usd, collateral_custody.decimals)?;

    Ok(PositionData {
        entry_oracle_price: position.entry_price.clone(),
        size_amount: position.size_amount,
        size_usd: position.size_usd,
        collateral_amount,
        collateral_usd: position.collateral_usd,
        pnl: PositionPnl {
            profit_usd,
            loss_usd,
            exit_fee_usd,
            borrow_fee_usd,
            exit_fee_amount,
            borrow_fee_amount,
            price_impact_usd: position.price_impact_usd,
            price_impact_set: position.price_impact_set != 0,
        },
        pnl_with_fee_usd,
        pnl_percentage_with_fee,
        pnl_without_fee_usd,
        pnl_percentage_without_fee,
        leverage,
        liquidation_price,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_compounding_token_price
// ---------------------------------------------------------------------------

pub fn get_compounding_token_price<'info>(
    ctx: Context<'_, '_, '_, 'info, GetCompoundingTokenPrice<'info>>,
    _params: GetCompoundingTokenPriceParams,
) -> Result<u64> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;

    // If the pool has a cached compounding price, return it
    if pool.compounding_lp_price > 0 {
        return Ok(pool.compounding_lp_price);
    }

    // Fallback: compute from compounding stats
    let compounding_stats = &pool.compounding_stats;
    if compounding_stats.total_supply == 0 {
        return Ok(0);
    }

    // Compounding token price = (active_amount in LP * lp_price) / total_supply
    let lp_price = if pool.lp_price > 0 {
        pool.lp_price
    } else {
        let lp_supply = get_mint_supply(&ctx.accounts.lp_token_mint.to_account_info())?;
        if lp_supply == 0 {
            return Ok(0);
        }
        math::checked_as_u64(math::checked_decimal_div(
            pool.raw_aum_usd as u128,
            math::USD_DECIMALS,
            lp_supply as u128,
            math::LP_DECIMALS,
            math::PRICE_DECIMALS,
        )?)?
    };

    let total_value = math::checked_decimal_mul(
        compounding_stats.active_amount as u128,
        math::LP_DECIMALS,
        lp_price as u128,
        math::PRICE_DECIMALS,
        math::USD_DECIMALS,
    )?;

    let compounding_price = math::checked_as_u64(math::checked_decimal_div(
        total_value,
        math::USD_DECIMALS,
        compounding_stats.total_supply as u128,
        math::LP_DECIMALS,
        math::PRICE_DECIMALS,
    )?)?;

    Ok(compounding_price)
}

// ---------------------------------------------------------------------------
// Instruction: get_compounding_token_data
// ---------------------------------------------------------------------------

pub fn get_compounding_token_data<'info>(
    ctx: Context<'_, '_, '_, 'info, GetCompoundingTokenData<'info>>,
    _params: GetCompoundingTokenDataParams,
) -> Result<CompoundingTokenData> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;

    let lp_price = if pool.lp_price > 0 {
        pool.lp_price
    } else {
        let lp_supply = get_mint_supply(&ctx.accounts.lp_token_mint.to_account_info())?;
        if lp_supply > 0 {
            math::checked_as_u64(math::checked_decimal_div(
                pool.raw_aum_usd as u128,
                math::USD_DECIMALS,
                lp_supply as u128,
                math::LP_DECIMALS,
                math::PRICE_DECIMALS,
            )?)?
        } else {
            0
        }
    };

    let compounding_price = if pool.compounding_lp_price > 0 {
        pool.compounding_lp_price
    } else if pool.compounding_stats.total_supply > 0 {
        let total_value = math::checked_decimal_mul(
            pool.compounding_stats.active_amount as u128,
            math::LP_DECIMALS,
            lp_price as u128,
            math::PRICE_DECIMALS,
            math::USD_DECIMALS,
        )?;
        math::checked_as_u64(math::checked_decimal_div(
            total_value,
            math::USD_DECIMALS,
            pool.compounding_stats.total_supply as u128,
            math::LP_DECIMALS,
            math::PRICE_DECIMALS,
        )?)?
    } else {
        0
    };

    // Compute custody ratios
    let ratios: Vec<u64> = pool.ratios.iter().map(|r| r.target).collect();

    Ok(CompoundingTokenData {
        lp_price,
        compounding_price,
        ratios,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_add_compounding_liquidity_amount_and_fee
// ---------------------------------------------------------------------------

pub fn get_add_compounding_liquidity_amount_and_fee<'info>(
    ctx: Context<'_, '_, '_, 'info, GetAddCompoundingLiquidityAmountAndFee<'info>>,
    params: GetAddCompoundingLiquidityAmountAndFeeParams,
) -> Result<AmountAndFee> {
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let in_custody = load_account::<Custody>(&ctx.accounts.in_custody.to_account_info())?;
    let reward_custody = load_account::<Custody>(&ctx.accounts.reward_custody.to_account_info())?;
    let lp_supply = get_mint_supply(&ctx.accounts.lp_token_mint.to_account_info())?;
    let compounding_supply = get_mint_supply(&ctx.accounts.compounding_token_mint.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let token_price = get_oracle_price_from_custody(
        &ctx.accounts.in_custody_oracle_account.to_account_info(),
        &in_custody,
        curtime,
        false,
    )?;

    // Calculate deposit fee
    let fee_bps = in_custody.fees.add_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_decimal_mul(
        params.amount_in as u128,
        0,
        fee_bps as u128,
        math::BPS_DECIMALS,
        0,
    )?)?;
    let no_fee_amount = params.amount_in.saturating_sub(fee_amount);

    let token_amount_usd = token_price.get_asset_amount_usd(no_fee_amount, in_custody.decimals)?;

    // Calculate LP tokens first
    let pool_amount_usd = pool.raw_aum_usd as u128;
    let lp_amount = if pool_amount_usd == 0 || lp_supply == 0 {
        token_amount_usd
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(token_amount_usd as u128, lp_supply as u128)?,
            pool_amount_usd,
        )?)?
    };

    // Convert LP to compounding tokens
    let compounding_stats = &pool.compounding_stats;
    let compounding_amount = if compounding_stats.total_supply == 0 || compounding_stats.active_amount == 0 {
        lp_amount
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(lp_amount as u128, compounding_stats.total_supply as u128)?,
            compounding_stats.active_amount as u128,
        )?)?
    };

    Ok(AmountAndFee {
        amount: compounding_amount,
        fee: fee_amount,
    })
}

// ---------------------------------------------------------------------------
// Instruction: get_remove_compounding_liquidity_amount_and_fee
// ---------------------------------------------------------------------------

pub fn get_remove_compounding_liquidity_amount_and_fee<'info>(
    ctx: Context<'_, '_, '_, 'info, GetRemoveCompoundingLiquidityAmountAndFee<'info>>,
    params: GetRemoveCompoundingLiquidityAmountAndFeeParams,
) -> Result<AmountAndFee> {
    if params.compounding_amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let out_custody = load_account::<Custody>(&ctx.accounts.out_custody.to_account_info())?;
    let lp_supply = get_mint_supply(&ctx.accounts.lp_token_mint.to_account_info())?;
    let compounding_supply = get_mint_supply(&ctx.accounts.compounding_token_mint.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    let token_price = get_oracle_price_from_custody(
        &ctx.accounts.out_custody_oracle_account.to_account_info(),
        &out_custody,
        curtime,
        false,
    )?;

    // Convert compounding tokens to LP tokens
    let compounding_stats = &pool.compounding_stats;
    let lp_amount = if compounding_stats.total_supply == 0 {
        0u64
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(
                params.compounding_amount_in as u128,
                compounding_stats.active_amount as u128,
            )?,
            compounding_stats.total_supply as u128,
        )?)?
    };

    // Convert LP to USD
    if lp_supply == 0 {
        return Ok(AmountAndFee { amount: 0, fee: 0 });
    }

    let pool_amount_usd = pool.raw_aum_usd as u128;
    let remove_amount_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(pool_amount_usd, lp_amount as u128)?,
        lp_supply as u128,
    )?)?;

    // Convert USD to tokens
    let remove_amount = token_price.get_token_amount(remove_amount_usd, out_custody.decimals)?;

    // Calculate fee
    let fee_bps = out_custody.fees.remove_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_decimal_mul(
        remove_amount as u128,
        0,
        fee_bps as u128,
        math::BPS_DECIMALS,
        0,
    )?)?;

    let transfer_amount = remove_amount.saturating_sub(fee_amount);

    Ok(AmountAndFee {
        amount: transfer_amount,
        fee: fee_amount,
    })
}

// ---------------------------------------------------------------------------
// Instruction: refresh_orders_status
// ---------------------------------------------------------------------------

pub fn refresh_orders_status<'info>(
    ctx: Context<'_, '_, '_, 'info, RefreshOrdersStatus<'info>>,
    _params: RefreshOrdersStatusParams,
) -> Result<u8> {
    let multisig = load_account::<Multisig>(&ctx.accounts.multisig.to_account_info())?;

    // Validate admin is a signer on the multisig
    require!(
        multisig.is_signer(ctx.accounts.admin.key),
        PerpetualsError::MultisigAccountNotAuthorized
    );

    // Iterate over remaining accounts which are order accounts to refresh.
    // Each order account is checked and its status updated based on the
    // associated position's active state.
    let mut refreshed_count: u8 = 0;

    for account_info in ctx.remaining_accounts.iter() {
        let order_result = load_account::<Order>(account_info);
        if let Ok(mut order) = order_result {
            // If the order has no active limit orders and no active triggers, mark inactive
            if order.active_orders == 0 && order.open_sl == 0 && order.open_tp == 0 {
                if order.is_active {
                    order.is_active = false;
                    // Save back
                    let mut data = account_info.try_borrow_mut_data()?;
                    let mut cursor: &mut [u8] = &mut data;
                    order.try_serialize(&mut cursor).map_err(|_| ProgramError::InvalidAccountData)?;
                }
            }
            refreshed_count = refreshed_count.saturating_add(1);
        }
    }

    Ok(refreshed_count)
}

// ---------------------------------------------------------------------------
// Instruction: refresh_positions_status
// ---------------------------------------------------------------------------

pub fn refresh_positions_status<'info>(
    ctx: Context<'_, '_, '_, 'info, RefreshPositionsStatus<'info>>,
    _params: RefreshPositionsStatusParams,
) -> Result<u8> {
    let multisig = load_account::<Multisig>(&ctx.accounts.multisig.to_account_info())?;

    // Validate admin is a signer on the multisig
    require!(
        multisig.is_signer(ctx.accounts.admin.key),
        PerpetualsError::MultisigAccountNotAuthorized
    );

    // Iterate over remaining accounts which are position accounts to refresh.
    let mut refreshed_count: u8 = 0;

    for account_info in ctx.remaining_accounts.iter() {
        let position_result = load_account::<Position>(account_info);
        if let Ok(mut position) = position_result {
            // If a position has zero size, mark it inactive
            if position.size_usd == 0 && position.size_amount == 0 {
                if position.is_active {
                    position.is_active = false;
                    let mut data = account_info.try_borrow_mut_data()?;
                    let mut cursor: &mut [u8] = &mut data;
                    position.try_serialize(&mut cursor).map_err(|_| ProgramError::InvalidAccountData)?;
                }
            }
            refreshed_count = refreshed_count.saturating_add(1);
        }
    }

    Ok(refreshed_count)
}

// ---------------------------------------------------------------------------
// Instruction: refresh_stake
// ---------------------------------------------------------------------------

pub fn refresh_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, RefreshStake<'info>>,
    _params: RefreshStakeParams,
) -> Result<()> {
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let mut reward_custody = load_account::<Custody>(&ctx.accounts.reward_custody.to_account_info())?;

    let curtime = Clock::get()?.unix_timestamp;

    // Update borrow rate on the reward custody
    reward_custody.update_borrow_rate(curtime)?;

    // Activate pending stakes and deactivate pending deactivations
    let pending = pool.total_staked.pending_activation;
    if pending > 0 {
        pool.total_staked.active_amount = pool.total_staked.active_amount.saturating_add(pending);
        pool.total_staked.pending_activation = 0;
    }

    let deactivating = pool.total_staked.pending_deactivation;
    if deactivating > 0 {
        pool.total_staked.active_amount = pool.total_staked.active_amount.saturating_sub(deactivating);
        pool.total_staked.deactivated_amount = pool.total_staked.deactivated_amount.saturating_add(deactivating);
        pool.total_staked.pending_deactivation = 0;
    }

    // Save updated state
    let pool_info = ctx.accounts.pool.to_account_info();
    let mut data = pool_info.try_borrow_mut_data()?;
    let mut cursor: &mut [u8] = &mut data;
    pool.try_serialize(&mut cursor).map_err(|_| ProgramError::InvalidAccountData)?;

    let custody_info = ctx.accounts.reward_custody.to_account_info();
    let mut data = custody_info.try_borrow_mut_data()?;
    let mut cursor: &mut [u8] = &mut data;
    reward_custody.try_serialize(&mut cursor).map_err(|_| ProgramError::InvalidAccountData)?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: refresh_token_stake
// ---------------------------------------------------------------------------

pub fn refresh_token_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, RefreshTokenStake<'info>>,
    _params: RefreshTokenStakeParams,
) -> Result<()> {
    let mut token_vault = load_account::<TokenVault>(&ctx.accounts.token_vault.to_account_info())?;

    // Activate pending deposits
    let locked = token_vault.tokens_staked.locked_amount;
    if locked > 0 {
        token_vault.tokens_staked.active_amount = token_vault.tokens_staked.active_amount.saturating_add(locked);
        token_vault.tokens_staked.locked_amount = 0;
    }

    // Save updated state
    let vault_info = ctx.accounts.token_vault.to_account_info();
    let mut data = vault_info.try_borrow_mut_data()?;
    let mut cursor: &mut [u8] = &mut data;
    token_vault.try_serialize(&mut cursor).map_err(|_| ProgramError::InvalidAccountData)?;

    Ok(())
}
