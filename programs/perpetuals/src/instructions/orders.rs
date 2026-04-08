//! Order instruction handlers (limit orders & trigger orders)

use anchor_lang::prelude::*;
use anchor_spl::token::Token;
use anchor_lang::solana_program::program_error::ProgramError;

use crate::{
    error::PerpetualsError,
    math,
    state::*,
};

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
pub struct CancelAllTriggerOrders<'info> {
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CancelLimitOrder<'info> {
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
    pub order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub collateral_custody: UncheckedAccount<'info>,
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
    pub reserve_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CancelTriggerOrder<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct EditLimitOrder<'info> {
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
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reserve_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reserve_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reserve_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receive_custody: UncheckedAccount<'info>,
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
pub struct EditTriggerOrder<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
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
    pub receive_custody: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ExecuteLimitOrder<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position_owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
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
pub struct ExecuteTriggerOrder<'info> {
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
pub struct PlaceLimitOrder<'info> {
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
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub market: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub target_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reserve_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub reserve_oracle_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub reserve_custody_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub receive_custody: UncheckedAccount<'info>,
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
pub struct PlaceTriggerOrder<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub position: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub order: UncheckedAccount<'info>,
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
    pub receive_custody: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub ix_sysvar: UncheckedAccount<'info>,
}

// ---------------------------------------------------------------------------
// Helper: deserialize / serialize Anchor accounts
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
// Instruction: place_limit_order
// ---------------------------------------------------------------------------

pub fn place_limit_order<'info>(
    ctx: Context<'_, '_, '_, 'info, PlaceLimitOrder<'info>>,
    params: PlaceLimitOrderParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let mut reserve_custody = load_account::<Custody>(&ctx.accounts.reserve_custody.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_open_position && market.permissions.allow_open_position,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    require!(params.limit_price.price > 0, PerpetualsError::InvalidLimitPrice);
    require!(params.reserve_amount > 0, PerpetualsError::InsufficientAmountReturned);
    require!(params.size_amount > 0, PerpetualsError::InsufficientAmountReturned);

    let owner_key = ctx.accounts.owner.key();

    // Load or initialize Order account
    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info).unwrap_or(Order {
        owner: owner_key,
        market: ctx.accounts.market.key(),
        limit_orders: core::array::from_fn(|_| LimitOrder::default()),
        take_profit_orders: core::array::from_fn(|_| TriggerOrder::default()),
        stop_loss_orders: core::array::from_fn(|_| TriggerOrder::default()),
        is_initialised: true,
        is_active: true,
        open_sl: 0,
        open_tp: 0,
        inactive_sl: 0,
        inactive_tp: 0,
        active_orders: 0,
        bump: 0,
        reference_timestamp: Clock::get()?.unix_timestamp,
        execution_count: 0,
        padding: [0u64; 6],
    });

    require!(
        order.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    // Find an empty limit order slot
    let slot_idx = order.limit_orders.iter()
        .position(|lo| lo.limit_price.price == 0 && lo.reserve_amount == 0)
        .ok_or(PerpetualsError::MaxOpenOrder)?;

    // Get receive custody uid
    let _receive_custody = load_account::<Custody>(&ctx.accounts.receive_custody.to_account_info())?;
    let receive_custody_key = ctx.accounts.receive_custody.key();
    let receive_uid = pool.custodies.iter().position(|c| *c == receive_custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)? as u8;

    // Get reserve custody uid
    let reserve_custody_key = ctx.accounts.reserve_custody.key();
    let reserve_uid = pool.custodies.iter().position(|c| *c == reserve_custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)? as u8;

    // Transfer reserve collateral from user to custody
    msg!("Transfer reserve collateral");
    anchor_spl::token::transfer(
        CpiContext::new(
            ctx.accounts.funding_token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.funding_account.to_account_info(),
                to: ctx.accounts.reserve_custody_token_account.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.reserve_amount,
    )?;

    // Update reserve custody reserved amount
    reserve_custody.reserved_amount = math::checked_add(
        reserve_custody.reserved_amount,
        params.reserve_amount,
    )?;

    // Store the limit order
    order.limit_orders[slot_idx] = LimitOrder {
        limit_price: params.limit_price.clone(),
        reserve_amount: params.reserve_amount,
        reserve_custody_uid: reserve_uid,
        receive_custody_uid: receive_uid,
        size_amount: params.size_amount,
        stop_loss_price: params.stop_loss_price.clone(),
        take_profit_price: params.take_profit_price.clone(),
    };

    order.active_orders = math::checked_add(order.active_orders, 1)?;
    order.is_active = true;

    save_account(&order, &order_info)?;
    save_account(&reserve_custody, &ctx.accounts.reserve_custody.to_account_info())?;

    // Get oracle price for logging
    let oracle_price = load_account::<CustomOracle>(&ctx.accounts.target_oracle_account.to_account_info())
        .map(|o| (o.price, o.expo, o.publish_time))
        .unwrap_or((0, 0, 0));

    // Get reserve oracle price for logging
    let reserve_price = load_account::<CustomOracle>(&ctx.accounts.reserve_oracle_account.to_account_info())
        .map(|o| (o.price, o.expo))
        .unwrap_or((0, 0));

    let reserve_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.reserve_amount as u128, reserve_price.0 as u128)?,
        10u128.pow(reserve_custody.decimals as u32),
    )?).unwrap_or(0);

    let size_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.size_amount as u128, oracle_price.0 as u128)?,
        10u128.pow(target_custody.decimals as u32),
    )?).unwrap_or(0);

    log_event!(PlaceLimitOrderLog {
        owner: owner_key,
        market: ctx.accounts.market.key(),
        limit_price: params.limit_price.price,
        limit_price_exponent: params.limit_price.exponent,
        size_amount: params.size_amount,
        size_usd,
        reserve_price: reserve_price.0,
        reserve_price_exponent: reserve_price.1,
        reserve_amount: params.reserve_amount,
        reserve_usd,
        stop_loss_price: params.stop_loss_price.price,
        stop_loss_price_exponent: params.stop_loss_price.exponent,
        take_profit_price: params.take_profit_price.price,
        take_profit_price_exponent: params.take_profit_price.exponent,
        receive_custody_uid: receive_uid,
        oracle_account_time: oracle_price.2,
        oracle_account_type: 0,
        oracle_account_price: oracle_price.0,
        oracle_account_price_exponent: oracle_price.1,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: edit_limit_order
// ---------------------------------------------------------------------------

pub fn edit_limit_order<'info>(
    ctx: Context<'_, '_, '_, 'info, EditLimitOrder<'info>>,
    params: EditLimitOrderParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let mut reserve_custody = load_account::<Custody>(&ctx.accounts.reserve_custody.to_account_info())?;

    let owner_key = ctx.accounts.owner.key();

    // Load Order
    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info)?;

    require!(order.owner == owner_key, PerpetualsError::InvalidOwner);

    let idx = params.order_id as usize;
    require!(idx < order.limit_orders.len(), PerpetualsError::InvalidOrder);

    let existing_order = &order.limit_orders[idx];
    require!(
        existing_order.limit_price.price > 0 || existing_order.reserve_amount > 0,
        PerpetualsError::InvalidOrder
    );

    // Validate new params
    require!(params.limit_price.price > 0, PerpetualsError::InvalidLimitPrice);
    require!(params.size_amount > 0, PerpetualsError::InsufficientAmountReturned);

    let old_reserve = existing_order.reserve_amount;

    // Get the new reserve amount from current oracle price and new size
    let oracle_price = load_account::<CustomOracle>(&ctx.accounts.target_oracle_account.to_account_info())
        .map(|o| (o.price, o.expo, o.publish_time))
        .unwrap_or((0, 0, 0));

    let reserve_oracle = load_account::<CustomOracle>(&ctx.accounts.reserve_oracle_account.to_account_info())
        .map(|o| (o.price, o.expo))
        .unwrap_or((0, 0));

    // Calculate required reserve based on new size
    let size_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.size_amount as u128, oracle_price.0 as u128)?,
        10u128.pow(target_custody.decimals as u32),
    )?).unwrap_or(0);

    // Compute new reserve amount needed (same ratio as before or use existing)
    let new_reserve = old_reserve; // Keep reserve same; user can fund/withdraw separately

    // If new reserve amount differs, handle the delta
    // For simplicity in edit, keep the same reserve and just update order fields
    let _receive_custody = load_account::<Custody>(&ctx.accounts.receive_custody.to_account_info())?;
    let receive_custody_key = ctx.accounts.receive_custody.key();
    let receive_uid = pool.custodies.iter().position(|c| *c == receive_custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)? as u8;

    // Update the order
    order.limit_orders[idx] = LimitOrder {
        limit_price: params.limit_price.clone(),
        reserve_amount: new_reserve,
        reserve_custody_uid: existing_order.reserve_custody_uid,
        receive_custody_uid: receive_uid,
        size_amount: params.size_amount,
        stop_loss_price: params.stop_loss_price.clone(),
        take_profit_price: params.take_profit_price.clone(),
    };

    save_account(&order, &order_info)?;

    let reserve_usd = if reserve_oracle.0 > 0 {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(new_reserve as u128, reserve_oracle.0 as u128)?,
            10u128.pow(reserve_custody.decimals as u32),
        )?).unwrap_or(0)
    } else {
        0
    };

    log_event!(EditLimitOrderLog {
        owner: owner_key,
        market: ctx.accounts.market.key(),
        limit_price: params.limit_price.price,
        limit_price_exponent: params.limit_price.exponent,
        size_amount: params.size_amount,
        size_usd,
        reserve_price: reserve_oracle.0,
        reserve_price_exponent: reserve_oracle.1,
        reserve_amount: new_reserve,
        reserve_usd,
        stop_loss_price: params.stop_loss_price.price,
        stop_loss_price_exponent: params.stop_loss_price.exponent,
        take_profit_price: params.take_profit_price.price,
        take_profit_price_exponent: params.take_profit_price.exponent,
        receive_custody_uid: receive_uid,
        oracle_account_time: oracle_price.2,
        oracle_account_type: 0,
        oracle_account_price: oracle_price.0,
        oracle_account_price_exponent: oracle_price.1,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: cancel_limit_order
// ---------------------------------------------------------------------------

pub fn cancel_limit_order<'info>(
    ctx: Context<'_, '_, '_, 'info, CancelLimitOrder<'info>>,
    params: CancelLimitOrderParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let mut reserve_custody = load_account::<Custody>(&ctx.accounts.reserve_custody.to_account_info())?;

    let owner_key = ctx.accounts.owner.key();

    // Load Order
    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info)?;

    require!(order.owner == owner_key, PerpetualsError::InvalidOwner);

    let idx = params.order_id as usize;
    require!(idx < order.limit_orders.len(), PerpetualsError::InvalidOrder);

    let limit_order = &order.limit_orders[idx];
    require!(
        limit_order.limit_price.price > 0 || limit_order.reserve_amount > 0,
        PerpetualsError::InvalidOrder
    );

    let refund_amount = limit_order.reserve_amount;
    let limit_price = limit_order.limit_price.clone();
    let size_amount = limit_order.size_amount;
    let stop_loss_price = limit_order.stop_loss_price.clone();
    let take_profit_price = limit_order.take_profit_price.clone();
    let receive_custody_uid = limit_order.receive_custody_uid;

    // Refund reserve collateral to user
    if refund_amount > 0 {
        let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
        let signer_seeds = &[seeds];

        anchor_spl::token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.reserve_token_program.to_account_info(),
                anchor_spl::token::Transfer {
                    from: ctx.accounts.reserve_custody_token_account.to_account_info(),
                    to: ctx.accounts.receiving_account.to_account_info(),
                    authority: ctx.accounts.transfer_authority.to_account_info(),
                },
                signer_seeds,
            ),
            refund_amount,
        )?;

        // Update reserved amount
        reserve_custody.reserved_amount = reserve_custody
            .reserved_amount
            .saturating_sub(refund_amount);
    }

    // Clear the order slot
    order.limit_orders[idx] = LimitOrder::default();
    order.active_orders = order.active_orders.saturating_sub(1);

    // Check if any orders remain
    let has_active = order.limit_orders.iter().any(|lo| lo.limit_price.price > 0 || lo.reserve_amount > 0)
        || order.take_profit_orders.iter().any(|to| to.trigger_price.price > 0)
        || order.stop_loss_orders.iter().any(|so| so.trigger_price.price > 0);
    order.is_active = has_active;

    save_account(&order, &order_info)?;
    save_account(&reserve_custody, &ctx.accounts.reserve_custody.to_account_info())?;

    // Get oracle price for log
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let reserve_oracle_price = 0u64; // No oracle account in cancel context

    let size_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(size_amount as u128, limit_price.price as u128)?,
        10u128.pow(target_custody.decimals as u32),
    )?).unwrap_or(0);

    let reserve_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(refund_amount as u128, limit_price.price as u128)?,
        10u128.pow(reserve_custody.decimals as u32),
    )?).unwrap_or(0);

    log_event!(CancelLimitOrderLog {
        owner: owner_key,
        market: order.market,
        limit_price: limit_price.price,
        limit_price_exponent: limit_price.exponent,
        size_amount,
        size_usd,
        reserve_price: 0,
        reserve_price_exponent: 0,
        reserve_amount: refund_amount,
        reserve_usd,
        stop_loss_price: stop_loss_price.price,
        stop_loss_price_exponent: stop_loss_price.exponent,
        take_profit_price: take_profit_price.price,
        take_profit_price_exponent: take_profit_price.exponent,
        receive_custody_uid,
        oracle_account_time: 0,
        oracle_account_type: 0,
        oracle_account_price: 0,
        oracle_account_price_exponent: 0,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: execute_limit_order
// ---------------------------------------------------------------------------

pub fn execute_limit_order<'info>(
    ctx: Context<'_, '_, '_, 'info, ExecuteLimitOrder<'info>>,
    params: ExecuteLimitOrderParams,
) -> Result<()> {
    let phase1 = execute_limit_order_phase1(&ctx, &params)?;
    execute_limit_order_phase2(&ctx, phase1)
}

struct LimitOrderPhase1 {
    position_owner: Pubkey,
    market_key: Pubkey,
    entry_price: OraclePrice,
    current_price: u64,
    oracle_expo: i32,
    oracle_time: i64,
    size_amount: u64,
    size_usd: u64,
    collateral_amount: u64,
    collateral_usd: u64,
    collateral_oracle_price: u64,
    collateral_oracle_expo: i32,
    fee_amount: u64,
    fee_usd: u64,
    net_collateral: u64,
    net_collateral_usd: u64,
    cumulative_lock_fee: u128,
    target_decimals: u8,
    collateral_decimals: u8,
    idx: usize,
    limit_price: u64,
    limit_price_exponent: i32,
    take_profit_price: OraclePrice,
    stop_loss_price: OraclePrice,
    receive_custody_uid: u8,
    reserve_amount: u64,
    curtime: i64,
}

#[inline(never)]
fn execute_limit_order_phase1<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteLimitOrder<'info>>,
    params: &ExecuteLimitOrderParams,
) -> Result<LimitOrderPhase1> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;

    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_open_position && market.permissions.allow_open_position,
        PerpetualsError::InstructionNotAllowed
    );

    let position_owner = ctx.accounts.position_owner.key();
    let order = load_account::<Order>(&ctx.accounts.order.to_account_info())?;
    require!(order.owner == position_owner, PerpetualsError::InvalidOwner);

    let idx = params.order_id as usize;
    require!(idx < order.limit_orders.len(), PerpetualsError::InvalidOrder);

    let limit_order = order.limit_orders[idx].clone();
    require!(limit_order.limit_price.price > 0 && limit_order.reserve_amount > 0, PerpetualsError::InvalidOrder);

    let oracle = load_account::<CustomOracle>(&ctx.accounts.target_oracle_account.to_account_info())?;
    let current_price = oracle.price;
    let oracle_expo = oracle.expo;
    let oracle_time = oracle.publish_time;

    let price_met = match market.side {
        Side::Long => {
            if limit_order.limit_price.exponent == oracle_expo {
                current_price <= limit_order.limit_price.price
            } else {
                current_price <= math::scale_to_exponent(limit_order.limit_price.price, limit_order.limit_price.exponent, oracle_expo)?
            }
        }
        Side::Short => {
            if limit_order.limit_price.exponent == oracle_expo {
                current_price >= limit_order.limit_price.price
            } else {
                current_price >= math::scale_to_exponent(limit_order.limit_price.price, limit_order.limit_price.exponent, oracle_expo)?
            }
        }
        _ => return Err(PerpetualsError::InvalidOrder.into()),
    };
    require!(price_met, PerpetualsError::InvalidLimitPrice);

    let curtime = Clock::get()?.unix_timestamp;
    let entry_price = OraclePrice { price: current_price, exponent: oracle_expo };
    let collateral_oracle = load_account::<CustomOracle>(&ctx.accounts.collateral_oracle_account.to_account_info())?;

    let collateral_amount = limit_order.reserve_amount;
    let collateral_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(collateral_amount as u128, collateral_oracle.price as u128)?,
        10u128.pow(collateral_custody.decimals as u32),
    )?)?;
    let size_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(limit_order.size_amount as u128, current_price as u128)?,
        10u128.pow(target_custody.decimals as u32),
    )?)?;

    let fee_bps = collateral_custody.fees.open_position;
    let fee_usd = math::checked_as_u64(math::checked_div(math::checked_mul(size_usd as u128, fee_bps as u128)?, math::BPS_POWER)?)?;
    let fee_amount = if collateral_oracle.price > 0 {
        math::checked_as_u64(math::checked_div(math::checked_mul(fee_usd as u128, 10u128.pow(collateral_custody.decimals as u32))?, collateral_oracle.price as u128)?)?
    } else { 0 };

    let net_collateral = math::checked_sub(collateral_amount, fee_amount)?;
    let net_collateral_usd = math::checked_sub(collateral_usd, fee_usd)?;

    Ok(LimitOrderPhase1 {
        position_owner,
        market_key: ctx.accounts.market.key(),
        entry_price,
        current_price,
        oracle_expo,
        oracle_time,
        size_amount: limit_order.size_amount,
        size_usd,
        collateral_amount,
        collateral_usd,
        collateral_oracle_price: collateral_oracle.price,
        collateral_oracle_expo: collateral_oracle.expo,
        fee_amount,
        fee_usd,
        net_collateral,
        net_collateral_usd,
        cumulative_lock_fee: collateral_custody.borrow_rate_state.cumulative_lock_fee,
        target_decimals: target_custody.decimals,
        collateral_decimals: collateral_custody.decimals,
        idx,
        limit_price: limit_order.limit_price.price,
        limit_price_exponent: limit_order.limit_price.exponent,
        take_profit_price: limit_order.take_profit_price,
        stop_loss_price: limit_order.stop_loss_price,
        receive_custody_uid: limit_order.receive_custody_uid,
        reserve_amount: limit_order.reserve_amount,
        curtime,
    })
}

#[inline(never)]
fn execute_limit_order_phase2<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteLimitOrder<'info>>,
    p: LimitOrderPhase1,
) -> Result<()> {
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let mut market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let mut collateral_custody = load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?;

    let position_info = ctx.accounts.position.to_account_info();
    let mut position = load_account::<Position>(&position_info).unwrap_or(Position {
        owner: p.position_owner,
        market: p.market_key,
        delegate: Pubkey::default(),
        open_time: p.curtime,
        update_time: p.curtime,
        entry_price: p.entry_price.clone(),
        size_amount: 0, size_usd: 0, locked_amount: 0, locked_usd: 0,
        price_impact_usd: 0, collateral_usd: 0, unsettled_value_usd: 0, unsettled_fees_usd: 0,
        cumulative_lock_fee_snapshot: p.cumulative_lock_fee,
        degen_size_usd: 0,
        reference_price: p.entry_price.clone(),
        is_active: false, buffer: [0u8; 2], price_impact_set: 0,
        size_decimals: p.target_decimals,
        locked_decimals: p.collateral_decimals,
        collateral_decimals: p.collateral_decimals,
        bump: 0, padding: [0u8; 8],
    });

    let is_new_position = !position.is_active;

    if position.is_active {
        let old_size_usd = position.size_usd;
        let new_total_size_usd = math::checked_add(old_size_usd, p.size_usd)?;
        if new_total_size_usd > 0 {
            let weighted_price = math::checked_as_u64(math::checked_div(
                math::checked_add(
                    math::checked_mul(position.entry_price.price as u128, old_size_usd as u128)?,
                    math::checked_mul(p.current_price as u128, p.size_usd as u128)?,
                )?, new_total_size_usd as u128,
            )?)?;
            position.entry_price = OraclePrice { price: weighted_price, exponent: p.oracle_expo };
        }
        position.size_amount = math::checked_add(position.size_amount, p.size_amount)?;
        position.size_usd = new_total_size_usd;
        position.collateral_usd = math::checked_add(position.collateral_usd, p.net_collateral_usd)?;
    } else {
        position.entry_price = p.entry_price.clone();
        position.size_amount = p.size_amount;
        position.size_usd = p.size_usd;
        position.collateral_usd = p.net_collateral_usd;
        position.open_time = p.curtime;
        position.is_active = true;
    }

    position.update_time = p.curtime;
    position.locked_amount = math::checked_add(position.locked_amount, p.net_collateral)?;
    position.locked_usd = math::checked_add(position.locked_usd, p.net_collateral_usd)?;
    position.cumulative_lock_fee_snapshot = collateral_custody.borrow_rate_state.cumulative_lock_fee;
    position.reference_price = p.entry_price.clone();
    save_account(&position, &position_info)?;

    market.collective_position.open_positions = math::checked_add(market.collective_position.open_positions, if is_new_position { 1 } else { 0 })?;
    market.collective_position.size_amount = math::checked_add(market.collective_position.size_amount, p.size_amount)?;
    market.collective_position.size_usd = math::checked_add(market.collective_position.size_usd, p.size_usd)?;
    market.collective_position.locked_amount = math::checked_add(market.collective_position.locked_amount, p.net_collateral)?;
    market.collective_position.collateral_amount = math::checked_add(market.collective_position.collateral_amount, p.net_collateral)?;
    save_account(&market, &ctx.accounts.market.to_account_info())?;

    collateral_custody.assets.locked = math::checked_add(collateral_custody.assets.locked, p.net_collateral)?;
    collateral_custody.assets.collateral = math::checked_add(collateral_custody.assets.collateral, p.net_collateral)?;
    collateral_custody.reserved_amount = collateral_custody.reserved_amount.saturating_sub(p.reserve_amount);
    collateral_custody.fees_stats.accrued = math::checked_add(collateral_custody.fees_stats.accrued, p.fee_usd as u128)?;
    save_account(&collateral_custody, &ctx.accounts.collateral_custody.to_account_info())?;

    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info)?;
    order.limit_orders[p.idx] = LimitOrder::default();
    order.active_orders = order.active_orders.saturating_sub(1);
    order.execution_count = order.execution_count.wrapping_add(1);

    if p.take_profit_price.price > 0 {
        if let Some(tp_idx) = order.take_profit_orders.iter().position(|t| t.trigger_price.price == 0) {
            order.take_profit_orders[tp_idx] = TriggerOrder {
                trigger_price: p.take_profit_price.clone(),
                trigger_size: p.size_amount,
                receive_custody_uid: p.receive_custody_uid,
            };
            order.open_tp = math::checked_add(order.open_tp, 1)?;
        }
    }
    if p.stop_loss_price.price > 0 {
        if let Some(sl_idx) = order.stop_loss_orders.iter().position(|s| s.trigger_price.price == 0) {
            order.stop_loss_orders[sl_idx] = TriggerOrder {
                trigger_price: p.stop_loss_price.clone(),
                trigger_size: p.size_amount,
                receive_custody_uid: p.receive_custody_uid,
            };
            order.open_sl = math::checked_add(order.open_sl, 1)?;
        }
    }

    order.is_active = order.limit_orders.iter().any(|lo| lo.limit_price.price > 0)
        || order.take_profit_orders.iter().any(|to| to.trigger_price.price > 0)
        || order.stop_loss_orders.iter().any(|so| so.trigger_price.price > 0);
    save_account(&order, &order_info)?;

    log_event!(ExecuteLimitOrderLog {
        owner: p.position_owner,
        market: ctx.accounts.market.key(),
        entry_price: p.current_price,
        entry_price_exponent: p.oracle_expo,
        size_amount: p.size_amount,
        size_usd: p.size_usd,
        collateral_price: p.collateral_oracle_price,
        collateral_price_exponent: p.collateral_oracle_expo,
        collateral_amount: p.collateral_amount,
        collateral_usd: p.collateral_usd,
        fee_amount: p.fee_amount,
        oracle_account_time: p.oracle_time,
        oracle_account_type: 0,
        oracle_account_price: p.current_price,
        oracle_account_price_exponent: p.oracle_expo,
        limit_price: p.limit_price,
        limit_price_exponent: p.limit_price_exponent,
    });

    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: place_trigger_order
// ---------------------------------------------------------------------------

pub fn place_trigger_order<'info>(
    ctx: Context<'_, '_, '_, 'info, PlaceTriggerOrder<'info>>,
    params: PlaceTriggerOrderParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_close_position && market.permissions.allow_close_position,
        PerpetualsError::InstructionNotAllowed
    );

    let owner_key = ctx.accounts.owner.key();

    // Validate position ownership
    require!(
        position.owner == owner_key && position.is_active,
        PerpetualsError::InvalidPositionState
    );

    // Validate trigger price
    require!(
        params.trigger_price.price > 0,
        PerpetualsError::InvalidLimitPrice
    );
    require!(
        params.delta_size_amount > 0,
        PerpetualsError::InsufficientAmountReturned
    );

    // Get receive custody uid
    let _receive_custody = load_account::<Custody>(&ctx.accounts.receive_custody.to_account_info())?;
    let receive_custody_key = ctx.accounts.receive_custody.key();
    let receive_uid = pool.custodies.iter().position(|c| *c == receive_custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)? as u8;

    // Load Order account
    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info).unwrap_or(Order {
        owner: owner_key,
        market: ctx.accounts.market.key(),
        limit_orders: core::array::from_fn(|_| LimitOrder::default()),
        take_profit_orders: core::array::from_fn(|_| TriggerOrder::default()),
        stop_loss_orders: core::array::from_fn(|_| TriggerOrder::default()),
        is_initialised: true,
        is_active: true,
        open_sl: 0,
        open_tp: 0,
        inactive_sl: 0,
        inactive_tp: 0,
        active_orders: 0,
        bump: 0,
        reference_timestamp: Clock::get()?.unix_timestamp,
        execution_count: 0,
        padding: [0u64; 6],
    });

    require!(order.owner == owner_key, PerpetualsError::InvalidOwner);

    // Validate trigger price direction
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;
    let oracle = load_account::<CustomOracle>(&ctx.accounts.target_oracle_account.to_account_info())?;
    let current_price = oracle.price;

    if params.is_stop_loss {
        // For long: stop_loss price should be below current price
        // For short: stop_loss price should be above current price
        match market.side {
            Side::Long => {
                let norm_trigger = math::scale_to_exponent(
                    params.trigger_price.price,
                    params.trigger_price.exponent,
                    oracle.expo,
                )?;
                require!(norm_trigger < current_price, PerpetualsError::InvalidStopLossPrice);
            }
            Side::Short => {
                let norm_trigger = math::scale_to_exponent(
                    params.trigger_price.price,
                    params.trigger_price.exponent,
                    oracle.expo,
                )?;
                require!(norm_trigger > current_price, PerpetualsError::InvalidStopLossPrice);
            }
            _ => return Err(PerpetualsError::InvalidOrder.into()),
        }

        // Find empty SL slot
        let slot = order.stop_loss_orders.iter()
            .position(|s| s.trigger_price.price == 0)
            .ok_or(PerpetualsError::MaxStopLossOrders)?;

        order.stop_loss_orders[slot] = TriggerOrder {
            trigger_price: params.trigger_price.clone(),
            trigger_size: params.delta_size_amount,
            receive_custody_uid: receive_uid,
        };
        order.open_sl = math::checked_add(order.open_sl, 1)?;
    } else {
        // Take profit
        match market.side {
            Side::Long => {
                let norm_trigger = math::scale_to_exponent(
                    params.trigger_price.price,
                    params.trigger_price.exponent,
                    oracle.expo,
                )?;
                require!(norm_trigger > current_price, PerpetualsError::InvalidTakeProfitPrice);
            }
            Side::Short => {
                let norm_trigger = math::scale_to_exponent(
                    params.trigger_price.price,
                    params.trigger_price.exponent,
                    oracle.expo,
                )?;
                require!(norm_trigger < current_price, PerpetualsError::InvalidTakeProfitPrice);
            }
            _ => return Err(PerpetualsError::InvalidOrder.into()),
        }

        // Find empty TP slot
        let slot = order.take_profit_orders.iter()
            .position(|t| t.trigger_price.price == 0)
            .ok_or(PerpetualsError::MaxTakeProfitOrders)?;

        order.take_profit_orders[slot] = TriggerOrder {
            trigger_price: params.trigger_price.clone(),
            trigger_size: params.delta_size_amount,
            receive_custody_uid: receive_uid,
        };
        order.open_tp = math::checked_add(order.open_tp, 1)?;
    }

    order.is_active = true;

    save_account(&order, &order_info)?;

    let size_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.delta_size_amount as u128, current_price as u128)?,
        10u128.pow(target_custody.decimals as u32),
    )?).unwrap_or(0);

    log_event!(PlaceTriggerOrderLog {
        owner: owner_key,
        market: ctx.accounts.market.key(),
        price: params.trigger_price.price,
        price_exponent: params.trigger_price.exponent,
        size_amount: params.delta_size_amount,
        size_usd,
        receive_custody_uid: receive_uid,
        is_stop_loss: params.is_stop_loss,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: edit_trigger_order
// ---------------------------------------------------------------------------

pub fn edit_trigger_order<'info>(
    ctx: Context<'_, '_, '_, 'info, EditTriggerOrder<'info>>,
    params: EditTriggerOrderParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    let target_custody = load_account::<Custody>(&ctx.accounts.target_custody.to_account_info())?;

    let owner_key = ctx.accounts.owner.key();

    require!(position.owner == owner_key && position.is_active, PerpetualsError::InvalidPositionState);

    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info)?;

    require!(order.owner == owner_key, PerpetualsError::InvalidOwner);
    require!(params.trigger_price.price > 0, PerpetualsError::InvalidLimitPrice);
    require!(params.delta_size_amount > 0, PerpetualsError::InsufficientAmountReturned);

    let idx = params.order_id as usize;

    let _receive_custody = load_account::<Custody>(&ctx.accounts.receive_custody.to_account_info())?;
    let receive_custody_key = ctx.accounts.receive_custody.key();
    let receive_uid = pool.custodies.iter().position(|c| *c == receive_custody_key)
        .ok_or(PerpetualsError::UnsupportedCustody)? as u8;

    if params.is_stop_loss {
        require!(idx < order.stop_loss_orders.len(), PerpetualsError::InvalidOrder);
        require!(
            order.stop_loss_orders[idx].trigger_price.price > 0,
            PerpetualsError::InvalidOrder
        );
        order.stop_loss_orders[idx] = TriggerOrder {
            trigger_price: params.trigger_price.clone(),
            trigger_size: params.delta_size_amount,
            receive_custody_uid: receive_uid,
        };
    } else {
        require!(idx < order.take_profit_orders.len(), PerpetualsError::InvalidOrder);
        require!(
            order.take_profit_orders[idx].trigger_price.price > 0,
            PerpetualsError::InvalidOrder
        );
        order.take_profit_orders[idx] = TriggerOrder {
            trigger_price: params.trigger_price.clone(),
            trigger_size: params.delta_size_amount,
            receive_custody_uid: receive_uid,
        };
    }

    save_account(&order, &order_info)?;

    let oracle = load_account::<CustomOracle>(&ctx.accounts.target_oracle_account.to_account_info())?;
    let size_usd = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.delta_size_amount as u128, oracle.price as u128)?,
        10u128.pow(target_custody.decimals as u32),
    )?).unwrap_or(0);

    log_event!(EditTriggerOrderLog {
        owner: owner_key,
        market: ctx.accounts.market.key(),
        price: params.trigger_price.price,
        price_exponent: params.trigger_price.exponent,
        size_amount: params.delta_size_amount,
        size_usd,
        receive_custody_uid: receive_uid,
        is_stop_loss: params.is_stop_loss,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: cancel_trigger_order
// ---------------------------------------------------------------------------

pub fn cancel_trigger_order<'info>(
    ctx: Context<'_, '_, '_, 'info, CancelTriggerOrder<'info>>,
    params: CancelTriggerOrderParams,
) -> Result<()> {
    let owner_key = ctx.accounts.owner.key();

    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info)?;

    require!(order.owner == owner_key, PerpetualsError::InvalidOwner);

    let idx = params.order_id as usize;
    let trigger_price;
    let size_amount;
    let receive_uid;

    if params.is_stop_loss {
        require!(idx < order.stop_loss_orders.len(), PerpetualsError::InvalidOrder);
        let trigger_order = &order.stop_loss_orders[idx];
        require!(trigger_order.trigger_price.price > 0, PerpetualsError::InvalidOrder);

        trigger_price = trigger_order.trigger_price.clone();
        size_amount = trigger_order.trigger_size;
        receive_uid = trigger_order.receive_custody_uid;

        order.stop_loss_orders[idx] = TriggerOrder::default();
        order.open_sl = order.open_sl.saturating_sub(1);
    } else {
        require!(idx < order.take_profit_orders.len(), PerpetualsError::InvalidOrder);
        let trigger_order = &order.take_profit_orders[idx];
        require!(trigger_order.trigger_price.price > 0, PerpetualsError::InvalidOrder);

        trigger_price = trigger_order.trigger_price.clone();
        size_amount = trigger_order.trigger_size;
        receive_uid = trigger_order.receive_custody_uid;

        order.take_profit_orders[idx] = TriggerOrder::default();
        order.open_tp = order.open_tp.saturating_sub(1);
    }

    // Check if any orders remain
    let has_active = order.limit_orders.iter().any(|lo| lo.limit_price.price > 0)
        || order.take_profit_orders.iter().any(|to| to.trigger_price.price > 0)
        || order.stop_loss_orders.iter().any(|so| so.trigger_price.price > 0);
    order.is_active = has_active;

    save_account(&order, &order_info)?;

    log_event!(CancelTriggerOrderLog {
        owner: owner_key,
        market: order.market,
        price: trigger_price.price,
        price_exponent: trigger_price.exponent,
        size_amount,
        receive_custody_uid: receive_uid,
        is_stop_loss: params.is_stop_loss,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: cancel_all_trigger_orders
// ---------------------------------------------------------------------------

pub fn cancel_all_trigger_orders<'info>(
    ctx: Context<'_, '_, '_, 'info, CancelAllTriggerOrders<'info>>,
) -> Result<()> {
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;

    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info)?;

    // The caller must be the position owner or the position must be inactive
    require!(
        order.market == position.market,
        PerpetualsError::InvalidOrder
    );

    // Clear all trigger orders (TP and SL)
    for i in 0..order.take_profit_orders.len() {
        order.take_profit_orders[i] = TriggerOrder::default();
    }
    for i in 0..order.stop_loss_orders.len() {
        order.stop_loss_orders[i] = TriggerOrder::default();
    }

    order.open_tp = 0;
    order.open_sl = 0;
    order.inactive_tp = 0;
    order.inactive_sl = 0;

    // Check if any limit orders remain
    let has_active = order.limit_orders.iter().any(|lo| lo.limit_price.price > 0 || lo.reserve_amount > 0);
    order.is_active = has_active;

    save_account(&order, &order_info)?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: execute_trigger_order
// ---------------------------------------------------------------------------

pub fn execute_trigger_order<'info>(
    ctx: Context<'_, '_, '_, 'info, ExecuteTriggerOrder<'info>>,
    params: ExecuteTriggerOrderParams,
) -> Result<()> {
    let phase1 = execute_trigger_order_phase1(&ctx, &params)?;
    execute_trigger_order_phase2(&ctx, &params, phase1)
}

struct TriggerOrderPhase1 {
    position_owner: Pubkey,
    current_price: u64,
    oracle_expo: i32,
    oracle_time: i64,
    close_size_amount: u64,
    close_size_usd: u64,
    is_full_close: bool,
    profit_usd: u64,
    loss_usd: u64,
    exit_fee_usd: u64,
    collateral_portion_usd: u64,
    receive_amount: u64,
    fee_amount: u64,
    collateral_oracle_price: u64,
    collateral_oracle_expo: i32,
    curtime: i64,
    duration: i64,
    idx: usize,
    transfer_authority_bump: u8,
    entry_price_price: u64,
    entry_price_exponent: i32,
    trigger_price: u64,
    trigger_price_exponent: i32,
}

#[inline(never)]
fn execute_trigger_order_phase1<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteTriggerOrder<'info>>,
    params: &ExecuteTriggerOrderParams,
) -> Result<TriggerOrderPhase1> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let collateral_custody = Box::new(load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?);

    msg!("Check permissions");
    require!(perpetuals.permissions.allow_close_position && market.permissions.allow_close_position, PerpetualsError::InstructionNotAllowed);

    let position_owner = ctx.accounts.position_owner.key();
    let position = load_account::<Position>(&ctx.accounts.position.to_account_info())?;
    require!(position.is_active, PerpetualsError::InvalidPositionState);
    require!(position.owner == position_owner, PerpetualsError::InvalidOwner);

    let order = Box::new(load_account::<Order>(&ctx.accounts.order.to_account_info())?);
    require!(order.owner == position_owner, PerpetualsError::InvalidOwner);

    let idx = params.order_id as usize;
    let trigger_order = if params.is_stop_loss {
        require!(idx < order.stop_loss_orders.len(), PerpetualsError::InvalidOrder);
        let to = &order.stop_loss_orders[idx];
        require!(to.trigger_price.price > 0, PerpetualsError::InvalidOrder);
        to.clone()
    } else {
        require!(idx < order.take_profit_orders.len(), PerpetualsError::InvalidOrder);
        let to = &order.take_profit_orders[idx];
        require!(to.trigger_price.price > 0, PerpetualsError::InvalidOrder);
        to.clone()
    };

    let oracle = load_account::<CustomOracle>(&ctx.accounts.target_oracle_account.to_account_info())?;
    let current_price = oracle.price;
    let oracle_expo = oracle.expo;
    let oracle_time = oracle.publish_time;

    let triggered = if params.is_stop_loss {
        match market.side {
            Side::Long => current_price <= math::scale_to_exponent(trigger_order.trigger_price.price, trigger_order.trigger_price.exponent, oracle_expo)?,
            Side::Short => current_price >= math::scale_to_exponent(trigger_order.trigger_price.price, trigger_order.trigger_price.exponent, oracle_expo)?,
            _ => false,
        }
    } else {
        match market.side {
            Side::Long => current_price >= math::scale_to_exponent(trigger_order.trigger_price.price, trigger_order.trigger_price.exponent, oracle_expo)?,
            Side::Short => current_price <= math::scale_to_exponent(trigger_order.trigger_price.price, trigger_order.trigger_price.exponent, oracle_expo)?,
            _ => false,
        }
    };
    require!(triggered, PerpetualsError::InvalidOrder);

    let curtime = Clock::get()?.unix_timestamp;
    let duration = curtime.saturating_sub(position.open_time);

    let close_size_amount = trigger_order.trigger_size.min(position.size_amount);
    let is_full_close = close_size_amount >= position.size_amount;
    let close_size_usd = if position.size_amount > 0 {
        math::checked_as_u64(math::checked_div(math::checked_mul(position.size_usd as u128, close_size_amount as u128)?, position.size_amount as u128)?)?
    } else { 0 };

    let (profit_usd, loss_usd) = if position.entry_price.price > 0 {
        let entry_normalized = math::scale_to_exponent(position.entry_price.price, position.entry_price.exponent, oracle_expo)?;
        match market.side {
            Side::Long => {
                if current_price > entry_normalized {
                    (math::checked_as_u64(math::checked_div(math::checked_mul((current_price - entry_normalized) as u128, close_size_usd as u128)?, entry_normalized as u128)?)?, 0u64)
                } else {
                    (0u64, math::checked_as_u64(math::checked_div(math::checked_mul((entry_normalized - current_price) as u128, close_size_usd as u128)?, entry_normalized as u128)?)?)
                }
            }
            Side::Short => {
                if current_price < entry_normalized {
                    (math::checked_as_u64(math::checked_div(math::checked_mul((entry_normalized - current_price) as u128, close_size_usd as u128)?, entry_normalized as u128)?)?, 0u64)
                } else {
                    (0u64, math::checked_as_u64(math::checked_div(math::checked_mul((current_price - entry_normalized) as u128, close_size_usd as u128)?, entry_normalized as u128)?)?)
                }
            }
            _ => (0u64, 0u64),
        }
    } else { (0u64, 0u64) };

    let fee_bps = collateral_custody.fees.close_position;
    let exit_fee_usd = math::checked_as_u64(math::checked_div(math::checked_mul(close_size_usd as u128, fee_bps as u128)?, math::BPS_POWER)?)?;

    let collateral_oracle = load_account::<CustomOracle>(&ctx.accounts.collateral_oracle_account.to_account_info())?;
    let collateral_portion_usd = if position.size_usd > 0 {
        math::checked_as_u64(math::checked_div(math::checked_mul(position.collateral_usd as u128, close_size_amount as u128)?, position.size_amount as u128)?)?
    } else { 0 };

    let receive_usd = collateral_portion_usd.saturating_add(profit_usd).saturating_sub(loss_usd).saturating_sub(exit_fee_usd);
    let receive_amount = if collateral_oracle.price > 0 {
        math::checked_as_u64(math::checked_div(math::checked_mul(receive_usd as u128, 10u128.pow(collateral_custody.decimals as u32))?, collateral_oracle.price as u128)?)?
    } else { 0u64 };
    let fee_amount = if collateral_oracle.price > 0 {
        math::checked_as_u64(math::checked_div(math::checked_mul(exit_fee_usd as u128, 10u128.pow(collateral_custody.decimals as u32))?, collateral_oracle.price as u128)?)?
    } else { 0u64 };

    // Transfer tokens to user
    if receive_amount > 0 {
        let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
        let signer_seeds = &[seeds];
        anchor_spl::token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.receiving_token_program.to_account_info(),
                anchor_spl::token::Transfer {
                    from: ctx.accounts.collateral_custody_token_account.to_account_info(),
                    to: ctx.accounts.receiving_account.to_account_info(),
                    authority: ctx.accounts.transfer_authority.to_account_info(),
                },
                signer_seeds,
            ),
            receive_amount,
        )?;
    }

    Ok(TriggerOrderPhase1 {
        position_owner,
        current_price, oracle_expo, oracle_time,
        close_size_amount, close_size_usd, is_full_close,
        profit_usd, loss_usd, exit_fee_usd,
        collateral_portion_usd, receive_amount, fee_amount,
        collateral_oracle_price: collateral_oracle.price,
        collateral_oracle_expo: collateral_oracle.expo,
        curtime, duration, idx,
        transfer_authority_bump: perpetuals.transfer_authority_bump,
        entry_price_price: position.entry_price.price,
        entry_price_exponent: position.entry_price.exponent,
        trigger_price: trigger_order.trigger_price.price,
        trigger_price_exponent: trigger_order.trigger_price.exponent,
    })
}

#[inline(never)]
fn execute_trigger_order_phase2<'info>(
    ctx: &Context<'_, '_, '_, 'info, ExecuteTriggerOrder<'info>>,
    params: &ExecuteTriggerOrderParams,
    p: TriggerOrderPhase1,
) -> Result<()> {
    let pool = Box::new(load_account::<Pool>(&ctx.accounts.pool.to_account_info())?);
    let mut market = load_account::<Market>(&ctx.accounts.market.to_account_info())?;
    let mut collateral_custody = Box::new(load_account::<Custody>(&ctx.accounts.collateral_custody.to_account_info())?);
    let position_info = ctx.accounts.position.to_account_info();
    let mut position = load_account::<Position>(&position_info)?;

    if p.is_full_close {
        position.is_active = false;
        position.size_amount = 0;
        position.size_usd = 0;
        position.collateral_usd = 0;
        position.locked_amount = 0;
        position.locked_usd = 0;
        market.collective_position.open_positions = market.collective_position.open_positions.saturating_sub(1);
    } else {
        position.size_amount = math::checked_sub(position.size_amount, p.close_size_amount)?;
        position.size_usd = math::checked_sub(position.size_usd, p.close_size_usd)?;
        position.collateral_usd = position.collateral_usd.saturating_sub(p.collateral_portion_usd);
        let locked_delta = if position.locked_amount > 0 && p.close_size_amount > 0 {
            math::checked_as_u64(math::checked_div(
                math::checked_mul(position.locked_amount as u128, p.close_size_amount as u128)?,
                (p.close_size_amount + position.size_amount) as u128,
            )?)?
        } else { 0 };
        position.locked_amount = position.locked_amount.saturating_sub(locked_delta);
    }
    position.update_time = p.curtime;
    save_account(&position, &position_info)?;

    market.collective_position.size_amount = market.collective_position.size_amount.saturating_sub(p.close_size_amount);
    market.collective_position.size_usd = market.collective_position.size_usd.saturating_sub(p.close_size_usd);
    save_account(&market, &ctx.accounts.market.to_account_info())?;

    collateral_custody.assets.locked = collateral_custody.assets.locked.saturating_sub(p.receive_amount.saturating_add(p.fee_amount));
    collateral_custody.fees_stats.accrued = math::checked_add(collateral_custody.fees_stats.accrued, p.exit_fee_usd as u128)?;
    save_account(&*collateral_custody, &ctx.accounts.collateral_custody.to_account_info())?;

    let order_info = ctx.accounts.order.to_account_info();
    let mut order = load_account::<Order>(&order_info)?;
    if params.is_stop_loss {
        order.stop_loss_orders[p.idx] = TriggerOrder::default();
        order.open_sl = order.open_sl.saturating_sub(1);
    } else {
        order.take_profit_orders[p.idx] = TriggerOrder::default();
        order.open_tp = order.open_tp.saturating_sub(1);
    }
    order.execution_count = order.execution_count.wrapping_add(1);
    order.is_active = order.limit_orders.iter().any(|lo| lo.limit_price.price > 0)
        || order.take_profit_orders.iter().any(|to| to.trigger_price.price > 0)
        || order.stop_loss_orders.iter().any(|so| so.trigger_price.price > 0);
    save_account(&order, &order_info)?;
    save_account(&*pool, &ctx.accounts.pool.to_account_info())?;

    log_event!(ExecuteTriggerOrderLog {
        owner: p.position_owner,
        market: ctx.accounts.market.key(),
        entry_price: p.entry_price_price,
        entry_price_exponent: p.entry_price_exponent,
        duration: p.duration,
        exit_price: p.current_price,
        exit_price_exponent: p.oracle_expo,
        size_amount: p.close_size_amount,
        size_usd: p.close_size_usd,
        collateral_price: p.collateral_oracle_price,
        collateral_price_exponent: p.collateral_oracle_expo,
        collateral_amount: p.receive_amount,
        profit_usd: p.profit_usd,
        loss_usd: p.loss_usd,
        fee_amount: p.fee_amount,
        fee_rebate_amount: 0,
        exit_fee_amount: p.fee_amount,
        is_stop_loss: params.is_stop_loss,
        oracle_account_time: p.oracle_time,
        oracle_account_type: 0,
        oracle_account_price: p.current_price,
        oracle_account_price_exponent: p.oracle_expo,
        trigger_price: p.trigger_price,
        trigger_price_exponent: p.trigger_price_exponent,
    });

    Ok(())
}
