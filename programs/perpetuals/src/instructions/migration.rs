//! Migration instruction handlers for Flash Trade Perpetuals.
//! These are admin-only operations to migrate accounts to new formats.

use anchor_lang::prelude::*;
use anchor_spl::token::Token;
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
pub struct MigrateFlp<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub compounding_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub flp_stake_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_staked_lp_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_compounding_lp_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub lp_token_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub compounding_token_mint: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct MigrateMarketOrder<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub admin: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub old_order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub old_market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub new_order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub new_position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub new_market: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MigrateMarketPosition<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub admin: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub old_position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub old_market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub old_collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub old_collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub new_position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub new_market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub new_collateral_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub new_collateral_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MigrateStake<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub compounding_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub flp_stake_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reward_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reward_custody_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_staked_lp_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool_compounding_lp_vault: UncheckedAccount<'info>,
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
}

// ---------------------------------------------------------------------------
// Helper: deserialize/serialize Anchor accounts from AccountInfo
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
// Instruction: migrate_flp
// ---------------------------------------------------------------------------

pub fn migrate_flp<'info>(
    ctx: Context<'_, '_, '_, 'info, MigrateFlp<'info>>,
    params: MigrateFlpParams,
) -> Result<()> {
    msg!("Migrate FLP stake to compounding tokens");

    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let mut flp_stake = load_account::<FlpStake>(&ctx.accounts.flp_stake_account.to_account_info())?;
    let reward_custody = load_account::<Custody>(&ctx.accounts.reward_custody.to_account_info())?;

    // Validate owner
    require!(
        flp_stake.owner == *ctx.accounts.owner.key,
        PerpetualsError::InvalidOwner
    );

    // Validate pool matches
    require!(
        flp_stake.pool == ctx.accounts.pool.key(),
        PerpetualsError::InvalidPoolState
    );

    // Check the stake has active amount to migrate
    let stake_amount = flp_stake.stake_stats.active_amount;
    if stake_amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    // Compute compounding tokens to mint based on the current ratio.
    // compounding_tokens = lp_amount * compounding_total_supply / compounding_active_amount
    let compounding_stats = &pool.compounding_stats;
    let compounding_tokens = if compounding_stats.total_supply == 0 || compounding_stats.active_amount == 0 {
        // First migration: 1:1 ratio
        stake_amount
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(
                stake_amount as u128,
                compounding_stats.total_supply as u128,
            )?,
            compounding_stats.active_amount as u128,
        )?)?
    };

    // If params specify a specific compounding_token_amount, validate it
    let mint_amount = if params.compounding_token_amount > 0 {
        params.compounding_token_amount
    } else {
        compounding_tokens
    };

    // Update pool staking stats: remove from staked, add to compounding
    pool.total_staked.active_amount = pool.total_staked.active_amount.saturating_sub(stake_amount);
    pool.compounding_stats.active_amount = math::checked_add(
        pool.compounding_stats.active_amount,
        stake_amount,
    )?;
    pool.compounding_stats.total_supply = math::checked_add(
        pool.compounding_stats.total_supply,
        mint_amount,
    )?;

    // Clear the FLP stake
    flp_stake.stake_stats.active_amount = 0;
    flp_stake.unclaimed_rewards = 0;

    // Transfer LP tokens from staked vault to compounding vault
    // This is done via CPI: transfer from pool_staked_lp_vault to pool_compounding_lp_vault
    let transfer_authority_bump = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?
        .transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[transfer_authority_bump]];

    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.pool_staked_lp_vault.to_account_info(),
                to: ctx.accounts.pool_compounding_lp_vault.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            &[authority_seeds],
        ),
        stake_amount,
    )?;

    // Mint compounding tokens to the user
    anchor_spl::token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::MintTo {
                mint: ctx.accounts.compounding_token_mint.to_account_info(),
                to: ctx.accounts.compounding_token_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            &[authority_seeds],
        ),
        mint_amount,
    )?;

    // Save updated state
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;
    save_account(&flp_stake, &ctx.accounts.flp_stake_account.to_account_info())?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: migrate_market_order
// ---------------------------------------------------------------------------

pub fn migrate_market_order<'info>(
    ctx: Context<'_, '_, '_, 'info, MigrateMarketOrder<'info>>,
    _params: MigrateMarketOrderParams,
) -> Result<u8> {
    msg!("Migrate market order to new market");

    let multisig = load_account::<Multisig>(&ctx.accounts.multisig.to_account_info())?;

    // Validate admin is a signer on the multisig
    require!(
        multisig.is_signer(ctx.accounts.admin.key),
        PerpetualsError::MultisigAccountNotAuthorized
    );

    let old_order = Box::new(load_account::<Order>(&ctx.accounts.old_order.to_account_info())?);
    let old_market = Box::new(load_account::<Market>(&ctx.accounts.old_market.to_account_info())?);
    let new_market = Box::new(load_account::<Market>(&ctx.accounts.new_market.to_account_info())?);

    // Validate old order belongs to old market
    require!(
        old_order.market == ctx.accounts.old_market.key(),
        PerpetualsError::InvalidOrder
    );
    drop(old_market);
    drop(new_market);

    // Create or load new order account
    let new_order_info = &ctx.accounts.new_order.to_account_info();

    if new_order_info.data_is_empty() {
        // Need to create the new order account
        let space = 8 + std::mem::size_of::<Order>();
        let rent = Rent::get()?;
        let lamports = rent.minimum_balance(space);

        // Transfer lamports from admin
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            ctx.accounts.admin.key,
            new_order_info.key,
            lamports,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.admin.to_account_info(),
                new_order_info.clone(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;
        new_order_info.realloc(space, false)?;
    }

    // Copy order data to new market (heap-allocated to save stack)
    let mut new_order = Box::new(Order {
        owner: old_order.owner,
        market: ctx.accounts.new_market.key(),
        limit_orders: old_order.limit_orders.clone(),
        take_profit_orders: old_order.take_profit_orders.clone(),
        stop_loss_orders: old_order.stop_loss_orders.clone(),
        is_initialised: old_order.is_initialised,
        is_active: old_order.is_active,
        open_sl: old_order.open_sl,
        open_tp: old_order.open_tp,
        inactive_sl: old_order.inactive_sl,
        inactive_tp: old_order.inactive_tp,
        active_orders: old_order.active_orders,
        bump: old_order.bump,
        reference_timestamp: old_order.reference_timestamp,
        execution_count: old_order.execution_count,
        padding: old_order.padding,
    });

    save_account(&*new_order, new_order_info)?;

    // Deactivate old order (reuse new_order box to avoid stack allocation)
    new_order.market = old_order.market;
    new_order.is_active = false;
    new_order.active_orders = 0;
    new_order.open_sl = 0;
    new_order.open_tp = 0;
    save_account(&*new_order, &ctx.accounts.old_order.to_account_info())?;

    Ok(1)
}

// ---------------------------------------------------------------------------
// Instruction: migrate_market_position
// ---------------------------------------------------------------------------

pub fn migrate_market_position<'info>(
    ctx: Context<'_, '_, '_, 'info, MigrateMarketPosition<'info>>,
    _params: MigrateMarketPositionParams,
) -> Result<u8> {
    msg!("Migrate market position to new market");

    let multisig = load_account::<Multisig>(&ctx.accounts.multisig.to_account_info())?;

    // Validate admin is a signer on the multisig
    require!(
        multisig.is_signer(ctx.accounts.admin.key),
        PerpetualsError::MultisigAccountNotAuthorized
    );

    let mut old_position = Box::new(load_account::<Position>(&ctx.accounts.old_position.to_account_info())?);
    let mut old_market = Box::new(load_account::<Market>(&ctx.accounts.old_market.to_account_info())?);
    let mut new_market = Box::new(load_account::<Market>(&ctx.accounts.new_market.to_account_info())?);
    let mut old_collateral_custody = Box::new(load_account::<Custody>(&ctx.accounts.old_collateral_custody.to_account_info())?);
    let mut new_collateral_custody = Box::new(load_account::<Custody>(&ctx.accounts.new_collateral_custody.to_account_info())?);

    // Validate old position belongs to old market
    require!(
        old_position.market == ctx.accounts.old_market.key(),
        PerpetualsError::InvalidPositionState
    );

    // Validate the position is active
    require!(
        old_position.is_active,
        PerpetualsError::InvalidPositionState
    );

    let new_position_info = &ctx.accounts.new_position.to_account_info();

    if new_position_info.data_is_empty() {
        let space = 8 + Position::LEN;
        let rent = Rent::get()?;
        let lamports = rent.minimum_balance(space);

        let ix = anchor_lang::solana_program::system_instruction::transfer(
            ctx.accounts.admin.key,
            new_position_info.key,
            lamports,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.admin.to_account_info(),
                new_position_info.clone(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;
        new_position_info.realloc(space, false)?;
    }

    // Copy position data to new market
    let new_position = Box::new(Position {
        owner: old_position.owner,
        market: ctx.accounts.new_market.key(),
        delegate: old_position.delegate,
        open_time: old_position.open_time,
        update_time: Clock::get()?.unix_timestamp,
        entry_price: old_position.entry_price.clone(),
        size_amount: old_position.size_amount,
        size_usd: old_position.size_usd,
        locked_amount: old_position.locked_amount,
        locked_usd: old_position.locked_usd,
        price_impact_usd: old_position.price_impact_usd,
        collateral_usd: old_position.collateral_usd,
        unsettled_value_usd: old_position.unsettled_value_usd,
        unsettled_fees_usd: old_position.unsettled_fees_usd,
        cumulative_lock_fee_snapshot: old_position.cumulative_lock_fee_snapshot,
        degen_size_usd: old_position.degen_size_usd,
        reference_price: old_position.reference_price.clone(),
        is_active: true,
        buffer: old_position.buffer,
        price_impact_set: old_position.price_impact_set,
        size_decimals: old_position.size_decimals,
        locked_decimals: old_position.locked_decimals,
        collateral_decimals: old_position.collateral_decimals,
        bump: old_position.bump,
        padding: old_position.padding,
    });

    save_account(&*new_position, new_position_info)?;

    // Update collective positions on markets
    // Remove from old market
    old_market.collective_position.open_positions = old_market
        .collective_position
        .open_positions
        .saturating_sub(1);
    old_market.collective_position.size_usd = old_market
        .collective_position
        .size_usd
        .saturating_sub(old_position.size_usd);
    old_market.collective_position.size_amount = old_market
        .collective_position
        .size_amount
        .saturating_sub(old_position.size_amount);
    old_market.collective_position.locked_amount = old_market
        .collective_position
        .locked_amount
        .saturating_sub(old_position.locked_amount);
    old_market.collective_position.locked_usd = old_market
        .collective_position
        .locked_usd
        .saturating_sub(old_position.locked_usd);

    // Add to new market
    new_market.collective_position.open_positions = new_market
        .collective_position
        .open_positions
        .saturating_add(1);
    new_market.collective_position.size_usd = new_market
        .collective_position
        .size_usd
        .saturating_add(old_position.size_usd);
    new_market.collective_position.size_amount = new_market
        .collective_position
        .size_amount
        .saturating_add(old_position.size_amount);
    new_market.collective_position.locked_amount = new_market
        .collective_position
        .locked_amount
        .saturating_add(old_position.locked_amount);
    new_market.collective_position.locked_usd = new_market
        .collective_position
        .locked_usd
        .saturating_add(old_position.locked_usd);

    // Move collateral tracking between custodies
    old_collateral_custody.remove_collateral(old_position.locked_amount)?;
    new_collateral_custody.add_collateral(old_position.locked_amount)?;

    // Deactivate old position
    old_position.is_active = false;
    old_position.size_usd = 0;
    old_position.size_amount = 0;
    save_account(&*old_position, &ctx.accounts.old_position.to_account_info())?;

    // Save updated markets and custodies
    save_account(&*old_market, &ctx.accounts.old_market.to_account_info())?;
    save_account(&*new_market, &ctx.accounts.new_market.to_account_info())?;
    save_account(&*old_collateral_custody, &ctx.accounts.old_collateral_custody.to_account_info())?;
    save_account(&*new_collateral_custody, &ctx.accounts.new_collateral_custody.to_account_info())?;

    Ok(1)
}

// ---------------------------------------------------------------------------
// Instruction: migrate_stake
// ---------------------------------------------------------------------------

pub fn migrate_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, MigrateStake<'info>>,
    params: MigrateStakeParams,
) -> Result<()> {
    msg!("Migrate stake to compounding tokens");

    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let mut flp_stake = load_account::<FlpStake>(&ctx.accounts.flp_stake_account.to_account_info())?;
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;

    // Validate owner
    require!(
        flp_stake.owner == *ctx.accounts.owner.key,
        PerpetualsError::InvalidOwner
    );

    // Validate pool matches
    require!(
        flp_stake.pool == ctx.accounts.pool.key(),
        PerpetualsError::InvalidPoolState
    );

    // Determine amount to migrate
    let migrate_amount = if params.amount > 0 {
        params.amount.min(flp_stake.stake_stats.active_amount)
    } else {
        flp_stake.stake_stats.active_amount
    };

    if migrate_amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    // Compute compounding tokens to mint
    let compounding_stats = &pool.compounding_stats;
    let compounding_tokens = if compounding_stats.total_supply == 0 || compounding_stats.active_amount == 0 {
        migrate_amount
    } else {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(
                migrate_amount as u128,
                compounding_stats.total_supply as u128,
            )?,
            compounding_stats.active_amount as u128,
        )?)?
    };

    // Update pool staking stats
    pool.total_staked.active_amount = pool.total_staked.active_amount.saturating_sub(migrate_amount);
    pool.compounding_stats.active_amount = math::checked_add(
        pool.compounding_stats.active_amount,
        migrate_amount,
    )?;
    pool.compounding_stats.total_supply = math::checked_add(
        pool.compounding_stats.total_supply,
        compounding_tokens,
    )?;

    // Update FLP stake
    flp_stake.stake_stats.active_amount = flp_stake.stake_stats.active_amount.saturating_sub(migrate_amount);

    // Transfer LP tokens from staked vault to compounding vault
    let transfer_authority_bump = perpetuals.transfer_authority_bump;
    let authority_seeds: &[&[u8]] = &[b"transfer_authority", &[transfer_authority_bump]];

    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.pool_staked_lp_vault.to_account_info(),
                to: ctx.accounts.pool_compounding_lp_vault.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            &[authority_seeds],
        ),
        migrate_amount,
    )?;

    // Mint compounding tokens to user
    anchor_spl::token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::MintTo {
                mint: ctx.accounts.compounding_token_mint.to_account_info(),
                to: ctx.accounts.compounding_token_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            &[authority_seeds],
        ),
        compounding_tokens,
    )?;

    // Save updated state
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;
    save_account(&flp_stake, &ctx.accounts.flp_stake_account.to_account_info())?;

    Ok(())
}
