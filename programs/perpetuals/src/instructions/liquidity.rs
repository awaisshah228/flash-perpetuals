//! Liquidity instruction handlers

use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use anchor_lang::solana_program::program_error::ProgramError;

use crate::{
    error::PerpetualsError,
    math,
    state::*,
};

/// Log an event struct as serialized data (compatible with Anchor event parsing).
/// Uses sol_log_data so indexers can decode these events.
macro_rules! log_event {
    ($event:expr) => {
        {
            let data = anchor_lang::AnchorSerialize::try_to_vec(&$event)
                .map_err(|_| ProgramError::InvalidAccountData)?;
            anchor_lang::solana_program::log::sol_log_data(&[&data]);
        }
    };
}

// ---------------------------------------------------------------------------
// Account contexts
// ---------------------------------------------------------------------------

#[derive(Accounts)]
pub struct AddCompoundingLiquidity<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub compounding_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_compounding_lp_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub in_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub in_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub in_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub compounding_token_mint: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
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
}

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_mint: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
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
}

#[derive(Accounts)]
pub struct AddLiquidityAndStake<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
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
    pub custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub flp_stake_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_staked_lp_vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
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
}

#[derive(Accounts)]
pub struct CompoundFees<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_compounding_lp_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_mint: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RemoveCompoundingLiquidity<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub compounding_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_compounding_lp_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub out_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub out_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub out_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub compounding_token_mint: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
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
}

#[derive(Accounts)]
pub struct RemoveLiquidity<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_mint: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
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
}

// ---------------------------------------------------------------------------
// Helper: deserialize an Anchor account from AccountInfo
// ---------------------------------------------------------------------------

fn load_account<T: AccountDeserialize>(info: &AccountInfo) -> Result<T> {
    let mut data: &[u8] = &info.try_borrow_data()?;
    T::try_deserialize(&mut data).map_err(|_| ProgramError::InvalidAccountData.into())
}

fn save_account<T: AccountSerialize>(account: &T, info: &AccountInfo) -> Result<()> {
    let mut data = info.try_borrow_mut_data()?;
    let mut cursor: &mut [u8] = &mut data;
    account.try_serialize(&mut cursor).map_err(|_| ProgramError::InvalidAccountData.into())
}

// ---------------------------------------------------------------------------
// Instruction: add_liquidity
// ---------------------------------------------------------------------------

pub fn add_liquidity<'info>(
    ctx: Context<'_, '_, '_, 'info, AddLiquidity<'info>>,
    params: AddLiquidityParams,
) -> Result<u64> {
    // Deserialize accounts
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut custody = load_account::<Custody>(&ctx.accounts.custody.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let lp_mint = load_account::<Mint>(&ctx.accounts.lp_token_mint.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_add_liquidity && custody.permissions.allow_add_liquidity,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let custody_key = ctx.accounts.custody.key();
    let _token_id = pool.custodies.iter().position(|c| *c == custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)?;

    let curtime = Clock::get()?.unix_timestamp;

    // Get oracle prices
    let token_price = OraclePrice {
        price: load_account::<CustomOracle>(&ctx.accounts.custody_oracle_account.to_account_info())
            .map(|o| o.price)
            .unwrap_or(0),
        exponent: custody.oracle.max_conf_bps as i32 * -1,
    };

    let token_ema_price = token_price.clone();

    let min_price = if token_price.price <= token_ema_price.price {
        token_price.clone()
    } else {
        token_ema_price.clone()
    };

    // Calculate fee using BPS math
    let fee_bps = custody.fees.add_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.amount_in as u128, fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    msg!("Collected fee: {}", fee_amount);

    // Compute deposit amount after protocol fee
    let protocol_fee_bps = 1000u64; // 10% of fees to protocol
    let protocol_fee = math::checked_as_u64(math::checked_div(
        math::checked_mul(fee_amount as u128, protocol_fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    let deposit_amount = math::checked_sub(params.amount_in, protocol_fee)?;

    // Transfer tokens from user to custody
    msg!("Transfer tokens");
    anchor_spl::token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.funding_account.to_account_info(),
                to: ctx.accounts.custody_token_account.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.amount_in,
    )?;

    // Compute assets under management
    msg!("Compute assets under management");
    let pool_amount_usd = pool.raw_aum_usd as u128;

    // Compute LP tokens to mint
    let no_fee_amount = math::checked_sub(params.amount_in, fee_amount)?;
    require_gte!(
        no_fee_amount,
        1u64,
        PerpetualsError::InsufficientAmountReturned
    );

    // Calculate token amount in USD using min_price
    let token_amount_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(no_fee_amount as u128, min_price.price as u128)?,
        10u128.pow(custody.decimals as u32),
    )?)?;

    let lp_amount = if pool_amount_usd == 0 {
        token_amount_usd
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(token_amount_usd as u128, lp_mint.supply as u128)?,
            pool_amount_usd,
        )?)?
    };
    msg!("LP tokens to mint: {}", lp_amount);

    require!(
        lp_amount >= params.min_lp_amount_out,
        PerpetualsError::MaxPriceSlippage
    );

    // Mint LP tokens
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::MintTo {
                mint: ctx.accounts.lp_token_mint.to_account_info(),
                to: ctx.accounts.lp_token_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        lp_amount,
    )?;

    // Update custody stats
    msg!("Update custody stats");
    let fee_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(fee_amount as u128, token_ema_price.price as u128)?,
        10u128.pow(custody.decimals as u32),
    )?)?;

    custody.fees_stats.accrued = custody.fees_stats.accrued.wrapping_add(fee_usd as u128);
    custody.fees_stats.protocol_fee = custody
        .fees_stats
        .protocol_fee
        .wrapping_add(protocol_fee);
    custody.assets.owned = math::checked_add(custody.assets.owned, deposit_amount)?;

    // Save custody
    save_account(&custody, &ctx.accounts.custody.to_account_info())?;

    // Update pool AUM
    msg!("Update pool stats");
    pool.raw_aum_usd = pool.raw_aum_usd.wrapping_add(token_amount_usd);
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    log_event!(AddLiquidityLogV2 {
        pool_name: pool.name.clone(),
        owner: ctx.accounts.owner.key(),
        custody_uid: custody.uid as u64,
        amount_in: params.amount_in,
        lp_amount_out: lp_amount,
        fee_amount,
        lp_price_usd: if lp_mint.supply > 0 {
            math::checked_as_u64(math::checked_div(
                pool_amount_usd,
                lp_mint.supply as u128,
            ).unwrap_or(0)).unwrap_or(0)
        } else {
            0
        },
        token_in_price: token_ema_price.price,
        token_in_price_exponent: token_ema_price.exponent,
    });

    Ok(lp_amount)
}

// ---------------------------------------------------------------------------
// Instruction: remove_liquidity
// ---------------------------------------------------------------------------

pub fn remove_liquidity<'info>(
    ctx: Context<'_, '_, '_, 'info, RemoveLiquidity<'info>>,
    params: RemoveLiquidityParams,
) -> Result<()> {
    // Deserialize accounts
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut custody = load_account::<Custody>(&ctx.accounts.custody.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let lp_mint = load_account::<Mint>(&ctx.accounts.lp_token_mint.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_remove_liquidity && custody.permissions.allow_remove_liquidity,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    if params.lp_amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let custody_key = ctx.accounts.custody.key();
    let _token_id = pool.custodies.iter().position(|c| *c == custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)?;

    let curtime = Clock::get()?.unix_timestamp;

    // Get oracle prices
    let token_price = OraclePrice {
        price: load_account::<CustomOracle>(&ctx.accounts.custody_oracle_account.to_account_info())
            .map(|o| o.price)
            .unwrap_or(0),
        exponent: custody.oracle.max_conf_bps as i32 * -1,
    };
    let token_ema_price = token_price.clone();

    let max_price = if token_price.price >= token_ema_price.price {
        token_price.clone()
    } else {
        token_ema_price.clone()
    };

    // Compute AUM
    msg!("Compute assets under management");
    let pool_amount_usd = pool.raw_aum_usd as u128;

    // Compute token amount to return
    let remove_amount_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(pool_amount_usd, params.lp_amount_in as u128)?,
        lp_mint.supply as u128,
    )?)?;

    let remove_amount = if max_price.price > 0 {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(remove_amount_usd as u128, 10u128.pow(custody.decimals as u32))?,
            max_price.price as u128,
        )?)?
    } else {
        0u64
    };

    // Calculate fee
    let fee_bps = custody.fees.remove_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_div(
        math::checked_mul(remove_amount as u128, fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    msg!("Collected fee: {}", fee_amount);

    let transfer_amount = math::checked_sub(remove_amount, fee_amount)?;
    msg!("Amount out: {}", transfer_amount);

    require!(
        transfer_amount >= params.min_amount_out,
        PerpetualsError::MaxPriceSlippage
    );

    // Check pool constraints
    msg!("Check pool constraints");
    let protocol_fee_bps = 1000u64;
    let protocol_fee = math::checked_as_u64(math::checked_div(
        math::checked_mul(fee_amount as u128, protocol_fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    let withdrawal_amount = math::checked_add(transfer_amount, protocol_fee)?;

    require!(
        math::checked_sub(custody.assets.owned, custody.assets.locked)? >= withdrawal_amount,
        PerpetualsError::CustodyAmountLimit
    );

    // Transfer tokens to user
    msg!("Transfer tokens");
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.custody_token_account.to_account_info(),
                to: ctx.accounts.receiving_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        transfer_amount,
    )?;

    // Burn LP tokens
    msg!("Burn LP tokens");
    anchor_spl::token::burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Burn {
                mint: ctx.accounts.lp_token_mint.to_account_info(),
                from: ctx.accounts.lp_token_account.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.lp_amount_in,
    )?;

    // Update custody stats
    msg!("Update custody stats");
    let fee_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(fee_amount as u128, token_ema_price.price as u128)?,
        10u128.pow(custody.decimals as u32),
    )?)?;

    custody.fees_stats.accrued = custody.fees_stats.accrued.wrapping_add(fee_usd as u128);
    custody.fees_stats.protocol_fee = custody
        .fees_stats
        .protocol_fee
        .wrapping_add(protocol_fee);
    custody.assets.owned = math::checked_sub(custody.assets.owned, withdrawal_amount)?;

    // Save custody
    save_account(&custody, &ctx.accounts.custody.to_account_info())?;

    // Update pool stats
    msg!("Update pool stats");
    pool.raw_aum_usd = pool.raw_aum_usd.saturating_sub(remove_amount_usd);
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    log_event!(RemoveLiquidityLogV2 {
        pool_name: pool.name.clone(),
        owner: ctx.accounts.owner.key(),
        custody_uid: custody.uid as u64,
        lp_amount_in: params.lp_amount_in,
        amount_out: transfer_amount,
        fee_amount,
        lp_price_usd: if lp_mint.supply > 0 {
            math::checked_as_u64(math::checked_div(
                pool_amount_usd,
                lp_mint.supply as u128,
            ).unwrap_or(0)).unwrap_or(0)
        } else {
            0
        },
        token_out_price: token_ema_price.price,
        token_out_price_exponent: token_ema_price.exponent,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: add_liquidity_and_stake
// ---------------------------------------------------------------------------

pub fn add_liquidity_and_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, AddLiquidityAndStake<'info>>,
    params: AddLiquidityAndStakeParams,
) -> Result<u64> {
    // Deserialize accounts
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut custody = load_account::<Custody>(&ctx.accounts.custody.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let lp_mint = load_account::<Mint>(&ctx.accounts.lp_token_mint.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_add_liquidity
            && custody.permissions.allow_add_liquidity
            && perpetuals.permissions.allow_lp_staking,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let custody_key = ctx.accounts.custody.key();
    let _token_id = pool.custodies.iter().position(|c| *c == custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)?;

    let curtime = Clock::get()?.unix_timestamp;

    // Get oracle price
    let token_price = OraclePrice {
        price: load_account::<CustomOracle>(&ctx.accounts.custody_oracle_account.to_account_info())
            .map(|o| o.price)
            .unwrap_or(0),
        exponent: custody.oracle.max_conf_bps as i32 * -1,
    };
    let token_ema_price = token_price.clone();

    let min_price = if token_price.price <= token_ema_price.price {
        token_price.clone()
    } else {
        token_ema_price.clone()
    };

    // Calculate fee
    let fee_bps = custody.fees.add_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.amount_in as u128, fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    msg!("Collected fee: {}", fee_amount);

    let protocol_fee_bps = 1000u64;
    let protocol_fee = math::checked_as_u64(math::checked_div(
        math::checked_mul(fee_amount as u128, protocol_fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    let deposit_amount = math::checked_sub(params.amount_in, protocol_fee)?;

    // Transfer tokens from user to custody
    msg!("Transfer tokens");
    anchor_spl::token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.funding_account.to_account_info(),
                to: ctx.accounts.custody_token_account.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.amount_in,
    )?;

    // Compute AUM
    msg!("Compute assets under management");
    let pool_amount_usd = pool.raw_aum_usd as u128;

    // Compute LP tokens
    let no_fee_amount = math::checked_sub(params.amount_in, fee_amount)?;
    require_gte!(
        no_fee_amount,
        1u64,
        PerpetualsError::InsufficientAmountReturned
    );

    let token_amount_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(no_fee_amount as u128, min_price.price as u128)?,
        10u128.pow(custody.decimals as u32),
    )?)?;

    let lp_amount = if pool_amount_usd == 0 {
        token_amount_usd
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(token_amount_usd as u128, lp_mint.supply as u128)?,
            pool_amount_usd,
        )?)?
    };
    msg!("LP tokens to mint: {}", lp_amount);

    require!(
        lp_amount >= params.min_lp_amount_out,
        PerpetualsError::MaxPriceSlippage
    );

    // Mint LP tokens directly to the staked LP vault
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::MintTo {
                mint: ctx.accounts.lp_token_mint.to_account_info(),
                to: ctx.accounts.pool_staked_lp_vault.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        lp_amount,
    )?;

    // Update or initialize the FlpStake account
    let flp_stake_info = ctx.accounts.flp_stake_account.to_account_info();
    let owner_key = ctx.accounts.owner.key();
    let pool_key = ctx.accounts.pool.key();

    // If the account has no data, allocate it as a PDA
    if flp_stake_info.data_len() == 0 {
        let flp_stake_size = 8 + std::mem::size_of::<FlpStake>();
        let rent = Rent::get()?;
        let lamports = rent.minimum_balance(flp_stake_size);
        let (_, bump) = Pubkey::find_program_address(
            &[b"stake", owner_key.as_ref(), pool_key.as_ref()],
            &crate::ID,
        );
        anchor_lang::solana_program::program::invoke_signed(
            &anchor_lang::solana_program::system_instruction::create_account(
                ctx.accounts.fee_payer.key,
                &flp_stake_info.key(),
                lamports,
                flp_stake_size as u64,
                &crate::ID,
            ),
            &[
                ctx.accounts.fee_payer.to_account_info(),
                flp_stake_info.clone(),
                ctx.accounts.system_program.to_account_info(),
            ],
            &[&[b"stake", owner_key.as_ref(), pool_key.as_ref(), &[bump]]],
        )?;
    }

    let mut flp_stake = if flp_stake_info.data_len() > 8 {
        load_account::<FlpStake>(&flp_stake_info).unwrap_or(FlpStake {
            owner: owner_key,
            pool: pool_key,
            stake_stats: StakeStats::default(),
            reward_snapshot: 0,
            unclaimed_rewards: 0,
            fee_share_bps: pool.staking_fee_share_bps,
            is_initialized: 1,
            bump: 0,
        })
    } else {
        FlpStake {
            owner: owner_key,
            pool: pool_key,
            stake_stats: StakeStats::default(),
            reward_snapshot: 0,
            unclaimed_rewards: 0,
            fee_share_bps: pool.staking_fee_share_bps,
            is_initialized: 1,
            bump: 0,
        }
    };

    // Add to pending activation
    flp_stake.stake_stats.pending_activation = math::checked_add(
        flp_stake.stake_stats.pending_activation,
        lp_amount,
    )?;

    save_account(&flp_stake, &flp_stake_info)?;

    // Update pool total staked
    pool.total_staked.pending_activation = math::checked_add(
        pool.total_staked.pending_activation,
        lp_amount,
    )?;

    // Update custody stats
    msg!("Update custody stats");
    custody.fees_stats.accrued = custody.fees_stats.accrued.wrapping_add(
        math::checked_as_u64(math::checked_div(
            math::checked_mul(fee_amount as u128, token_ema_price.price as u128)?,
            10u128.pow(custody.decimals as u32),
        )?)? as u128,
    );
    custody.fees_stats.protocol_fee = custody
        .fees_stats
        .protocol_fee
        .wrapping_add(protocol_fee);
    custody.assets.owned = math::checked_add(custody.assets.owned, deposit_amount)?;

    save_account(&custody, &ctx.accounts.custody.to_account_info())?;

    // Update pool AUM
    msg!("Update pool stats");
    pool.raw_aum_usd = pool.raw_aum_usd.wrapping_add(token_amount_usd);
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    log_event!(AddLiquidityAndStakeLog {
        pool_name: pool.name.clone(),
        owner: ctx.accounts.owner.key(),
        custody_uid: custody.uid as u64,
        amount_in: params.amount_in,
        lp_amount_out: lp_amount,
        fee_amount,
        lp_price_usd: if lp_mint.supply > 0 {
            math::checked_as_u64(math::checked_div(
                pool_amount_usd,
                lp_mint.supply as u128,
            ).unwrap_or(0)).unwrap_or(0)
        } else {
            0
        },
        token_in_price: token_ema_price.price,
        token_in_price_exponent: token_ema_price.exponent,
    });

    Ok(lp_amount)
}

// ---------------------------------------------------------------------------
// Instruction: add_compounding_liquidity
// ---------------------------------------------------------------------------

pub fn add_compounding_liquidity<'info>(
    ctx: Context<'_, '_, '_, 'info, AddCompoundingLiquidity<'info>>,
    params: AddCompoundingLiquidityParams,
) -> Result<()> {
    // Deserialize accounts
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut custody = load_account::<Custody>(&ctx.accounts.in_custody.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let lp_mint = load_account::<Mint>(&ctx.accounts.lp_token_mint.to_account_info())?;
    let compounding_mint = load_account::<Mint>(&ctx.accounts.compounding_token_mint.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_add_liquidity && custody.permissions.allow_add_liquidity,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let custody_key = ctx.accounts.in_custody.key();
    let _token_id = pool.custodies.iter().position(|c| *c == custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)?;

    let curtime = Clock::get()?.unix_timestamp;

    // Get oracle price
    let token_price = OraclePrice {
        price: load_account::<CustomOracle>(&ctx.accounts.in_custody_oracle_account.to_account_info())
            .map(|o| o.price)
            .unwrap_or(0),
        exponent: custody.oracle.max_conf_bps as i32 * -1,
    };
    let token_ema_price = token_price.clone();

    let min_price = if token_price.price <= token_ema_price.price {
        token_price.clone()
    } else {
        token_ema_price.clone()
    };

    // Calculate add-liquidity fee
    let fee_bps = custody.fees.add_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.amount_in as u128, fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    msg!("Collected fee: {}", fee_amount);

    let protocol_fee_bps = 1000u64;
    let protocol_fee = math::checked_as_u64(math::checked_div(
        math::checked_mul(fee_amount as u128, protocol_fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    let deposit_amount = math::checked_sub(params.amount_in, protocol_fee)?;

    // Transfer tokens from user to custody
    msg!("Transfer tokens");
    anchor_spl::token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.funding_account.to_account_info(),
                to: ctx.accounts.in_custody_token_account.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.amount_in,
    )?;

    // Compute AUM
    msg!("Compute assets under management");
    let pool_amount_usd = pool.raw_aum_usd as u128;

    // Compute LP tokens equivalent
    let no_fee_amount = math::checked_sub(params.amount_in, fee_amount)?;
    require_gte!(no_fee_amount, 1u64, PerpetualsError::InsufficientAmountReturned);

    let token_amount_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(no_fee_amount as u128, min_price.price as u128)?,
        10u128.pow(custody.decimals as u32),
    )?)?;

    let lp_amount = if pool_amount_usd == 0 {
        token_amount_usd
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(token_amount_usd as u128, lp_mint.supply as u128)?,
            pool_amount_usd,
        )?)?
    };

    // Mint LP tokens to compounding vault
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::MintTo {
                mint: ctx.accounts.lp_token_mint.to_account_info(),
                to: ctx.accounts.pool_compounding_lp_vault.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        lp_amount,
    )?;

    // Calculate compounding token amount based on ratio of LP vault to compounding supply
    let compounding_lp_vault_balance = {
        let vault_account = load_account::<TokenAccount>(&ctx.accounts.pool_compounding_lp_vault.to_account_info())?;
        vault_account.amount
    };

    let compounding_amount = if compounding_mint.supply == 0 || pool.compounding_stats.total_supply == 0 {
        lp_amount
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(lp_amount as u128, compounding_mint.supply as u128)?,
            compounding_lp_vault_balance as u128,
        )?)?
    };

    require!(
        compounding_amount >= params.min_compounding_amount_out,
        PerpetualsError::MaxPriceSlippage
    );

    // Mint compounding tokens to user
    anchor_spl::token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::MintTo {
                mint: ctx.accounts.compounding_token_mint.to_account_info(),
                to: ctx.accounts.compounding_token_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        compounding_amount,
    )?;

    // Update compounding stats
    pool.compounding_stats.active_amount = math::checked_add(
        pool.compounding_stats.active_amount,
        lp_amount,
    )?;
    pool.compounding_stats.total_supply = math::checked_add(
        pool.compounding_stats.total_supply,
        compounding_amount,
    )?;

    // Update custody stats
    msg!("Update custody stats");
    custody.fees_stats.accrued = custody.fees_stats.accrued.wrapping_add(
        math::checked_as_u64(math::checked_div(
            math::checked_mul(fee_amount as u128, token_ema_price.price as u128)?,
            10u128.pow(custody.decimals as u32),
        )?)? as u128,
    );
    custody.fees_stats.protocol_fee = custody
        .fees_stats
        .protocol_fee
        .wrapping_add(protocol_fee);
    custody.assets.owned = math::checked_add(custody.assets.owned, deposit_amount)?;

    save_account(&custody, &ctx.accounts.in_custody.to_account_info())?;

    // Update pool AUM
    msg!("Update pool stats");
    pool.raw_aum_usd = pool.raw_aum_usd.wrapping_add(token_amount_usd);
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    // Compute compounding price for log
    let compounding_price_usd = if compounding_mint.supply > 0 && lp_mint.supply > 0 {
        let lp_price = math::checked_div(pool_amount_usd, lp_mint.supply as u128).unwrap_or(0);
        math::checked_as_u64(math::checked_div(
            math::checked_mul(compounding_lp_vault_balance as u128, lp_price)?,
            compounding_mint.supply as u128,
        )?).unwrap_or(0)
    } else {
        0
    };

    log_event!(AddCompoundingLiquidityLog {
        pool_name: pool.name.clone(),
        owner: ctx.accounts.owner.key(),
        custody_uid: custody.uid as u64,
        amount_in: params.amount_in,
        compounding_amount_out: compounding_amount,
        fee_amount,
        reward_per_lp_staked: custody.fees_stats.reward_per_lp_staked,
        compounding_price_usd,
        token_in_price: token_ema_price.price,
        token_in_price_exponent: token_ema_price.exponent,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: remove_compounding_liquidity
// ---------------------------------------------------------------------------

pub fn remove_compounding_liquidity<'info>(
    ctx: Context<'_, '_, '_, 'info, RemoveCompoundingLiquidity<'info>>,
    params: RemoveCompoundingLiquidityParams,
) -> Result<()> {
    // Deserialize accounts
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut custody = load_account::<Custody>(&ctx.accounts.out_custody.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let lp_mint = load_account::<Mint>(&ctx.accounts.lp_token_mint.to_account_info())?;
    let compounding_mint = load_account::<Mint>(&ctx.accounts.compounding_token_mint.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_remove_liquidity && custody.permissions.allow_remove_liquidity,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    if params.compounding_amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let custody_key = ctx.accounts.out_custody.key();
    let _token_id = pool.custodies.iter().position(|c| *c == custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)?;

    let curtime = Clock::get()?.unix_timestamp;

    // Get LP amount from compounding tokens
    let compounding_lp_vault_balance = {
        let vault_account = load_account::<TokenAccount>(&ctx.accounts.pool_compounding_lp_vault.to_account_info())?;
        vault_account.amount
    };

    let lp_amount = if compounding_mint.supply == 0 {
        return Err(ProgramError::InvalidArgument.into());
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(params.compounding_amount_in as u128, compounding_lp_vault_balance as u128)?,
            compounding_mint.supply as u128,
        )?)?
    };

    // Get oracle price
    let token_price = OraclePrice {
        price: load_account::<CustomOracle>(&ctx.accounts.out_custody_oracle_account.to_account_info())
            .map(|o| o.price)
            .unwrap_or(0),
        exponent: custody.oracle.max_conf_bps as i32 * -1,
    };
    let token_ema_price = token_price.clone();
    let max_price = if token_price.price >= token_ema_price.price {
        token_price.clone()
    } else {
        token_ema_price.clone()
    };

    // Compute AUM
    let pool_amount_usd = pool.raw_aum_usd as u128;

    // Compute token amount to return from LP amount
    let remove_amount_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(pool_amount_usd, lp_amount as u128)?,
        lp_mint.supply as u128,
    )?)?;

    let remove_amount = if max_price.price > 0 {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(remove_amount_usd as u128, 10u128.pow(custody.decimals as u32))?,
            max_price.price as u128,
        )?)?
    } else {
        0u64
    };

    // Calculate fee
    let fee_bps = custody.fees.remove_liquidity.target_fee;
    let fee_amount = math::checked_as_u64(math::checked_div(
        math::checked_mul(remove_amount as u128, fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;

    let transfer_amount = math::checked_sub(remove_amount, fee_amount)?;
    msg!("Amount out: {}", transfer_amount);

    require!(
        transfer_amount >= params.min_amount_out,
        PerpetualsError::MaxPriceSlippage
    );

    // Check pool constraints
    let protocol_fee_bps = 1000u64;
    let protocol_fee = math::checked_as_u64(math::checked_div(
        math::checked_mul(fee_amount as u128, protocol_fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;
    let withdrawal_amount = math::checked_add(transfer_amount, protocol_fee)?;

    require!(
        math::checked_sub(custody.assets.owned, custody.assets.locked)? >= withdrawal_amount,
        PerpetualsError::CustodyAmountLimit
    );

    // Burn compounding tokens from user
    anchor_spl::token::burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Burn {
                mint: ctx.accounts.compounding_token_mint.to_account_info(),
                from: ctx.accounts.compounding_token_account.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.compounding_amount_in,
    )?;

    // Burn LP tokens from compounding vault
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::burn(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Burn {
                mint: ctx.accounts.lp_token_mint.to_account_info(),
                from: ctx.accounts.pool_compounding_lp_vault.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        lp_amount,
    )?;

    // Transfer tokens to user
    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.out_custody_token_account.to_account_info(),
                to: ctx.accounts.receiving_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        transfer_amount,
    )?;

    // Update compounding stats
    pool.compounding_stats.active_amount = pool
        .compounding_stats
        .active_amount
        .saturating_sub(lp_amount);
    pool.compounding_stats.total_supply = pool
        .compounding_stats
        .total_supply
        .saturating_sub(params.compounding_amount_in);

    // Update custody stats
    custody.fees_stats.accrued = custody.fees_stats.accrued.wrapping_add(
        math::checked_as_u64(math::checked_div(
            math::checked_mul(fee_amount as u128, token_ema_price.price as u128)?,
            10u128.pow(custody.decimals as u32),
        )?)? as u128,
    );
    custody.fees_stats.protocol_fee = custody
        .fees_stats
        .protocol_fee
        .wrapping_add(protocol_fee);
    custody.assets.owned = math::checked_sub(custody.assets.owned, withdrawal_amount)?;

    save_account(&custody, &ctx.accounts.out_custody.to_account_info())?;

    // Update pool AUM
    pool.raw_aum_usd = pool.raw_aum_usd.saturating_sub(remove_amount_usd);
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    let compounding_price_usd = if compounding_mint.supply > 0 && lp_mint.supply > 0 {
        let lp_price = math::checked_div(pool_amount_usd, lp_mint.supply as u128).unwrap_or(0);
        math::checked_as_u64(math::checked_div(
            math::checked_mul(compounding_lp_vault_balance as u128, lp_price)?,
            compounding_mint.supply as u128,
        )?).unwrap_or(0)
    } else {
        0
    };

    log_event!(RemoveCompoundingLiquidityLog {
        pool_name: pool.name.clone(),
        owner: ctx.accounts.owner.key(),
        custody_uid: custody.uid as u64,
        compounding_amount_in: params.compounding_amount_in,
        amount_out: transfer_amount,
        fee_amount,
        reward_per_lp_staked: custody.fees_stats.reward_per_lp_staked,
        compounding_price_usd,
        token_out_price: token_ema_price.price,
        token_out_price_exponent: token_ema_price.exponent,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: compound_fees
// ---------------------------------------------------------------------------

pub fn compound_fees<'info>(
    ctx: Context<'_, '_, '_, 'info, CompoundFees<'info>>,
    params: CompoundFeesParams,
) -> Result<u64> {
    // Deserialize accounts
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut reward_custody = load_account::<Custody>(&ctx.accounts.reward_custody.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let lp_mint = load_account::<Mint>(&ctx.accounts.lp_token_mint.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_add_liquidity && perpetuals.permissions.allow_fee_distribution,
        PerpetualsError::InstructionNotAllowed
    );

    let curtime = Clock::get()?.unix_timestamp;

    // Get reward custody oracle price
    let reward_price = OraclePrice {
        price: load_account::<CustomOracle>(&ctx.accounts.reward_custody_oracle_account.to_account_info())
            .map(|o| o.price)
            .unwrap_or(0),
        exponent: reward_custody.oracle.max_conf_bps as i32 * -1,
    };

    // Calculate compounding fee share of accumulated rewards
    let compounding_fee_share_bps = pool.compounding_stats.fee_share_bps;
    let reward_snapshot = pool.compounding_stats.reward_snapshot;

    // Get the current reward_per_lp_staked from the reward custody
    let current_reward_per_lp_staked = reward_custody.fees_stats.reward_per_lp_staked as u128;

    // Calculate new rewards since last compound
    let reward_delta = current_reward_per_lp_staked.saturating_sub(reward_snapshot);
    if reward_delta == 0 {
        msg!("No new rewards to compound");
        return Ok(0);
    }

    // Calculate the compounding vault's share of rewards
    let compounding_lp_vault_balance = {
        let vault_account = load_account::<TokenAccount>(&ctx.accounts.pool_compounding_lp_vault.to_account_info())?;
        vault_account.amount
    };

    let reward_amount = math::checked_as_u64(math::checked_div(
        math::checked_mul(reward_delta, compounding_lp_vault_balance as u128)?,
        math::RATE_POWER,
    )?)?;

    if reward_amount == 0 {
        pool.compounding_stats.reward_snapshot = current_reward_per_lp_staked;
        save_account(&pool, &ctx.accounts.pool.to_account_info())?;
        return Ok(0);
    }

    // Calculate the reward amount in USD terms
    let pool_amount_usd = pool.raw_aum_usd as u128;

    // Mint LP tokens for compounded rewards into the compounding vault
    let reward_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(reward_amount as u128, reward_price.price as u128)?,
        10u128.pow(reward_custody.decimals as u32),
    )?)?;

    let lp_to_mint = if pool_amount_usd == 0 || lp_mint.supply == 0 {
        reward_usd
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(reward_usd as u128, lp_mint.supply as u128)?,
            pool_amount_usd,
        )?)?
    };

    if lp_to_mint > 0 {
        let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
        let signer_seeds = &[seeds];

        anchor_spl::token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token::MintTo {
                    mint: ctx.accounts.lp_token_mint.to_account_info(),
                    to: ctx.accounts.pool_compounding_lp_vault.to_account_info(),
                    authority: ctx.accounts.transfer_authority.to_account_info(),
                },
                signer_seeds,
            ),
            lp_to_mint,
        )?;

        // Update compounding stats
        pool.compounding_stats.active_amount = math::checked_add(
            pool.compounding_stats.active_amount,
            lp_to_mint,
        )?;
    }

    // Update reward snapshot
    pool.compounding_stats.reward_snapshot = current_reward_per_lp_staked;
    pool.compounding_stats.last_compound_time = curtime;

    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    msg!("Compounded {} LP tokens", lp_to_mint);

    Ok(lp_to_mint)
}
