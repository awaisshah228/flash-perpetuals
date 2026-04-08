//! Staking instruction handlers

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
pub struct CancelUnstakeTokenRequest<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_stake_account: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CollectStakeFees<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub fee_custody: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub flp_stake_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub fee_custody_token_account: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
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
pub struct CollectTokenReward<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub transfer_authority: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_vault_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_stake_account: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub token_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct DepositStake<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_lp_token_account: UncheckedAccount<'info>,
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
    pub pool_staked_lp_vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_token_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct DepositTokenStake<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub fee_payer: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub funding_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_vault_token_account: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_stake_account: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub token_mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct UnstakeInstant<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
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
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct UnstakeRequest<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub flp_stake_account: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct UnstakeTokenRequest<'info> {
    /// CHECK: Validated in instruction handler
    #[account(signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_vault: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub perpetuals: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub token_stake_account: UncheckedAccount<'info>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct WithdrawStake<'info> {
    /// CHECK: Validated in instruction handler
    #[account(mut, signer)]
    pub owner: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    #[account(mut)]
    pub receiving_lp_token_account: UncheckedAccount<'info>,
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
    pub pool_staked_lp_vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    /// CHECK: Event authority
    pub event_authority: UncheckedAccount<'info>,
    /// CHECK: Perpetuals program
    pub program: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction handler
    pub lp_mint: UncheckedAccount<'info>,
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
// Instruction: deposit_stake
// ---------------------------------------------------------------------------

pub fn deposit_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, DepositStake<'info>>,
    params: DepositStakeParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_lp_staking,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    msg!("Validate inputs");
    if params.deposit_amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let owner_key = ctx.accounts.owner.key();

    // Transfer LP tokens from user to the pool staked LP vault
    anchor_spl::token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.funding_lp_token_account.to_account_info(),
                to: ctx.accounts.pool_staked_lp_vault.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.deposit_amount,
    )?;

    // Load or initialize FlpStake account
    let flp_stake_info = ctx.accounts.flp_stake_account.to_account_info();

    // If the account has no data, allocate it as a PDA
    let is_new = flp_stake_info.data_len() == 0;
    if is_new {
        let flp_stake_size = 8 + std::mem::size_of::<FlpStake>();
        let rent = Rent::get()?;
        let lamports = rent.minimum_balance(flp_stake_size);
        let pool_key = ctx.accounts.pool.key();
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

    let mut flp_stake = load_account::<FlpStake>(&flp_stake_info).unwrap_or(FlpStake {
        owner: owner_key,
        pool: ctx.accounts.pool.key(),
        stake_stats: StakeStats::default(),
        reward_snapshot: 0,
        unclaimed_rewards: 0,
        fee_share_bps: pool.staking_fee_share_bps,
        is_initialized: 1,
        bump: 0,
    });

    // Validate ownership
    if !is_new {
        require!(
            flp_stake.owner == owner_key,
            PerpetualsError::InvalidOwner
        );
    }

    // Add to pending activation
    flp_stake.stake_stats.pending_activation = math::checked_add(
        flp_stake.stake_stats.pending_activation,
        params.deposit_amount,
    )?;

    save_account(&flp_stake, &flp_stake_info)?;

    // Update pool total staked
    pool.total_staked.pending_activation = math::checked_add(
        pool.total_staked.pending_activation,
        params.deposit_amount,
    )?;

    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    log_event!(DepositStakeLog {
        pool_name: pool.name.clone(),
        owner: owner_key,
        lp_tokens: params.deposit_amount,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: deposit_token_stake
// ---------------------------------------------------------------------------

pub fn deposit_token_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, DepositTokenStake<'info>>,
    params: DepositTokenStakeParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut token_vault = load_account::<TokenVault>(&ctx.accounts.token_vault.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        token_vault.token_permissions.allow_deposits,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate inputs
    if params.deposit_amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let owner_key = ctx.accounts.owner.key();
    let curtime = Clock::get()?.unix_timestamp;

    // Transfer tokens from user to vault
    anchor_spl::token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.funding_token_account.to_account_info(),
                to: ctx.accounts.token_vault_token_account.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        params.deposit_amount,
    )?;

    // Load or initialize TokenStake account
    let token_stake_info = ctx.accounts.token_stake_account.to_account_info();
    let mut token_stake = load_account::<TokenStake>(&token_stake_info).unwrap_or(TokenStake {
        owner: owner_key,
        is_initialized: true,
        bump: 0,
        level: 0,
        withdraw_request_count: 0,
        withdraw_request: [
            WithdrawRequest::default(),
            WithdrawRequest::default(),
            WithdrawRequest::default(),
        ],
        rebate_rate: 0,
        active_stake_amount: 0,
        update_timestamp: curtime,
        trade_timestamp: 0,
        trade_counter: 0,
        last_reward_epoch_count: 0,
        reward_tokens: 0,
        unclaimed_revenue_amount: 0,
        revenue_snapshot: 0,
        claimable_rebate_usd: 0,
        rebate_usd_snapshot: 0,
        rebate_day_timestamp: 0,
        max_rebate_usd: 0,
        padding: [0u64; 4],
    });

    // Validate ownership
    require!(
        token_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    // Accrue pending revenue before updating stake
    let current_revenue_per_faf = token_vault.revenue_per_faf_staked;
    if token_stake.active_stake_amount > 0 && current_revenue_per_faf > 0 {
        let revenue_delta = (current_revenue_per_faf as u128)
            .saturating_sub(token_stake.revenue_snapshot);
        if revenue_delta > 0 {
            let new_revenue = math::checked_as_u64(math::checked_div(
                math::checked_mul(revenue_delta, token_stake.active_stake_amount as u128)?,
                math::RATE_POWER,
            )?)?;
            token_stake.unclaimed_revenue_amount = math::checked_add(
                token_stake.unclaimed_revenue_amount,
                new_revenue,
            )?;
        }
    }
    token_stake.revenue_snapshot = current_revenue_per_faf as u128;

    // Update active stake
    token_stake.active_stake_amount = math::checked_add(
        token_stake.active_stake_amount,
        params.deposit_amount,
    )?;
    token_stake.update_timestamp = curtime;

    // Determine level based on stake amount
    for (i, &threshold) in token_vault.stake_level.iter().enumerate().rev() {
        if token_stake.active_stake_amount >= threshold && threshold > 0 {
            token_stake.level = (i + 1) as u8;
            break;
        }
    }

    save_account(&token_stake, &token_stake_info)?;

    // Update vault totals
    token_vault.tokens_staked.active_amount = math::checked_add(
        token_vault.tokens_staked.active_amount,
        params.deposit_amount,
    )?;

    save_account(&token_vault, &ctx.accounts.token_vault.to_account_info())?;

    // Compute level-eligible amount for logging
    let level_eligible_amount = if token_stake.level > 0 && (token_stake.level as usize) <= token_vault.stake_level.len() {
        token_vault.stake_level[(token_stake.level as usize) - 1]
    } else {
        0
    };

    log_event!(DepositTokenStakeLogV2 {
        owner: owner_key,
        token_stake: ctx.accounts.token_stake_account.key(),
        deposit_amount: params.deposit_amount,
        current_timestamp: curtime,
        last_updated_timestamp: token_stake.update_timestamp,
        level: token_stake.level,
        active_stake_amount: token_stake.active_stake_amount,
        level_eligible_amount,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: unstake_request
// ---------------------------------------------------------------------------

pub fn unstake_request<'info>(
    ctx: Context<'_, '_, '_, 'info, UnstakeRequest<'info>>,
    params: UnstakeRequestParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_lp_staking,
        PerpetualsError::InstructionNotAllowed
    );

    if params.unstake_amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let owner_key = ctx.accounts.owner.key();

    // Load FlpStake
    let flp_stake_info = ctx.accounts.flp_stake_account.to_account_info();
    let mut flp_stake = load_account::<FlpStake>(&flp_stake_info)?;

    require!(
        flp_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    // Check sufficient active stake
    require!(
        flp_stake.stake_stats.active_amount >= params.unstake_amount,
        PerpetualsError::InsufficientStakeAmount
    );

    // Move from active to pending_deactivation
    flp_stake.stake_stats.active_amount = math::checked_sub(
        flp_stake.stake_stats.active_amount,
        params.unstake_amount,
    )?;
    flp_stake.stake_stats.pending_deactivation = math::checked_add(
        flp_stake.stake_stats.pending_deactivation,
        params.unstake_amount,
    )?;

    save_account(&flp_stake, &flp_stake_info)?;

    // Update pool totals
    pool.total_staked.active_amount = pool
        .total_staked
        .active_amount
        .saturating_sub(params.unstake_amount);
    pool.total_staked.pending_deactivation = math::checked_add(
        pool.total_staked.pending_deactivation,
        params.unstake_amount,
    )?;

    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    log_event!(UnstakeRequestLog {
        pool_name: pool.name.clone(),
        owner: owner_key,
        amount: params.unstake_amount,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: unstake_instant
// ---------------------------------------------------------------------------

pub fn unstake_instant<'info>(
    ctx: Context<'_, '_, '_, 'info, UnstakeInstant<'info>>,
    params: UnstakeInstantParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let mut reward_custody = load_account::<Custody>(&ctx.accounts.reward_custody.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_lp_staking,
        PerpetualsError::InstructionNotAllowed
    );

    if params.unstake_amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let owner_key = ctx.accounts.owner.key();

    // Load FlpStake
    let flp_stake_info = ctx.accounts.flp_stake_account.to_account_info();
    let mut flp_stake = load_account::<FlpStake>(&flp_stake_info)?;

    require!(
        flp_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    // Check sufficient active stake
    require!(
        flp_stake.stake_stats.active_amount >= params.unstake_amount,
        PerpetualsError::InsufficientStakeAmount
    );

    // Apply instant unstake penalty -- move from active to deactivated
    // with a fee that goes to the reward custody as protocol fees
    let fee_bps = pool.staking_fee_share_bps;
    let fee_amount = math::checked_as_u64(math::checked_div(
        math::checked_mul(params.unstake_amount as u128, fee_bps as u128)?,
        math::BPS_POWER,
    )?)?;

    let net_amount = math::checked_sub(params.unstake_amount, fee_amount)?;

    // Move from active to deactivated (instantly available)
    flp_stake.stake_stats.active_amount = math::checked_sub(
        flp_stake.stake_stats.active_amount,
        params.unstake_amount,
    )?;
    flp_stake.stake_stats.deactivated_amount = math::checked_add(
        flp_stake.stake_stats.deactivated_amount,
        net_amount,
    )?;

    save_account(&flp_stake, &flp_stake_info)?;

    // Update pool totals
    pool.total_staked.active_amount = pool
        .total_staked
        .active_amount
        .saturating_sub(params.unstake_amount);
    pool.total_staked.deactivated_amount = math::checked_add(
        pool.total_staked.deactivated_amount,
        net_amount,
    )?;

    // The fee_amount stays in the staked vault as protocol reward
    let current_reward_per_lp = reward_custody.fees_stats.reward_per_lp_staked;

    save_account(&pool, &ctx.accounts.pool.to_account_info())?;
    save_account(&reward_custody, &ctx.accounts.reward_custody.to_account_info())?;

    log_event!(UnstakeInstantLog {
        pool_name: pool.name.clone(),
        owner: owner_key,
        unstake_amount: params.unstake_amount,
        reward_per_lp_staked: current_reward_per_lp,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: unstake_token_request
// ---------------------------------------------------------------------------

pub fn unstake_token_request<'info>(
    ctx: Context<'_, '_, '_, 'info, UnstakeTokenRequest<'info>>,
    params: UnstakeTokenRequestParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut token_vault = load_account::<TokenVault>(&ctx.accounts.token_vault.to_account_info())?;

    // Check permissions
    require!(
        token_vault.token_permissions.allow_withdrawal,
        PerpetualsError::InstructionNotAllowed
    );

    if params.unstake_amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let owner_key = ctx.accounts.owner.key();
    let curtime = Clock::get()?.unix_timestamp;

    // Load TokenStake
    let token_stake_info = ctx.accounts.token_stake_account.to_account_info();
    let mut token_stake = load_account::<TokenStake>(&token_stake_info)?;

    require!(
        token_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );
    require!(
        token_stake.active_stake_amount >= params.unstake_amount,
        PerpetualsError::InsufficientStakeAmount
    );

    // Find an empty withdraw request slot
    let slot_idx = token_stake.withdraw_request.iter()
        .position(|r| r.locked_amount == 0 && r.withdrawable_amount == 0)
        .ok_or(PerpetualsError::MaxWithdrawTokenRequest)?;

    // Move from active to locked in withdraw request
    token_stake.active_stake_amount = math::checked_sub(
        token_stake.active_stake_amount,
        params.unstake_amount,
    )?;

    token_stake.withdraw_request[slot_idx] = WithdrawRequest {
        withdrawable_amount: 0,
        locked_amount: params.unstake_amount,
        time_remaining: token_vault.withdraw_time_limit,
    };
    token_stake.withdraw_request_count = math::checked_add(token_stake.withdraw_request_count, 1)?;
    token_stake.update_timestamp = curtime;

    // Update level after withdrawal
    token_stake.level = 0;
    for (i, &threshold) in token_vault.stake_level.iter().enumerate().rev() {
        if token_stake.active_stake_amount >= threshold && threshold > 0 {
            token_stake.level = (i + 1) as u8;
            break;
        }
    }

    save_account(&token_stake, &token_stake_info)?;

    // Update vault totals
    token_vault.tokens_staked.active_amount = token_vault
        .tokens_staked
        .active_amount
        .saturating_sub(params.unstake_amount);
    token_vault.tokens_staked.locked_amount = math::checked_add(
        token_vault.tokens_staked.locked_amount,
        params.unstake_amount,
    )?;

    save_account(&token_vault, &ctx.accounts.token_vault.to_account_info())?;

    let level_eligible_amount = if token_stake.level > 0 && (token_stake.level as usize) <= token_vault.stake_level.len() {
        token_vault.stake_level[(token_stake.level as usize) - 1]
    } else {
        0
    };

    log_event!(UnstakeTokenRequestLogV2 {
        owner: owner_key,
        token_stake: ctx.accounts.token_stake_account.key(),
        unstake_amount: params.unstake_amount,
        current_timestamp: curtime,
        last_updated_timestamp: token_stake.update_timestamp,
        level: token_stake.level,
        active_stake_amount: token_stake.active_stake_amount,
        level_eligible_amount,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: cancel_unstake_token_request
// ---------------------------------------------------------------------------

pub fn cancel_unstake_token_request<'info>(
    ctx: Context<'_, '_, '_, 'info, CancelUnstakeTokenRequest<'info>>,
    params: CancelUnstakeTokenRequestParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut token_vault = load_account::<TokenVault>(&ctx.accounts.token_vault.to_account_info())?;

    let owner_key = ctx.accounts.owner.key();
    let curtime = Clock::get()?.unix_timestamp;

    // Load TokenStake
    let token_stake_info = ctx.accounts.token_stake_account.to_account_info();
    let mut token_stake = load_account::<TokenStake>(&token_stake_info)?;

    require!(
        token_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    let idx = params.withdraw_request_id as usize;
    require!(
        idx < token_stake.withdraw_request.len(),
        PerpetualsError::InvalidWithdrawRequestId
    );

    let request = &token_stake.withdraw_request[idx];
    let cancel_amount = math::checked_add(request.locked_amount, request.withdrawable_amount)?;
    require!(cancel_amount > 0, PerpetualsError::InvalidWithdrawal);

    // Move back to active stake
    token_stake.active_stake_amount = math::checked_add(
        token_stake.active_stake_amount,
        cancel_amount,
    )?;

    // Clear the request
    token_stake.withdraw_request[idx] = WithdrawRequest::default();
    token_stake.withdraw_request_count = token_stake.withdraw_request_count.saturating_sub(1);
    token_stake.update_timestamp = curtime;

    // Update level
    token_stake.level = 0;
    for (i, &threshold) in token_vault.stake_level.iter().enumerate().rev() {
        if token_stake.active_stake_amount >= threshold && threshold > 0 {
            token_stake.level = (i + 1) as u8;
            break;
        }
    }

    save_account(&token_stake, &token_stake_info)?;

    // Update vault totals
    token_vault.tokens_staked.active_amount = math::checked_add(
        token_vault.tokens_staked.active_amount,
        cancel_amount,
    )?;
    token_vault.tokens_staked.locked_amount = token_vault
        .tokens_staked
        .locked_amount
        .saturating_sub(cancel_amount);

    save_account(&token_vault, &ctx.accounts.token_vault.to_account_info())?;

    let level_eligible_amount = if token_stake.level > 0 && (token_stake.level as usize) <= token_vault.stake_level.len() {
        token_vault.stake_level[(token_stake.level as usize) - 1]
    } else {
        0
    };

    log_event!(CancelUnstakeTokenRequestLogV2 {
        owner: owner_key,
        token_stake: ctx.accounts.token_stake_account.key(),
        amount: cancel_amount,
        current_timestamp: curtime,
        last_updated_timestamp: token_stake.update_timestamp,
        level: token_stake.level,
        active_stake_amount: token_stake.active_stake_amount,
        level_eligible_amount,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: withdraw_stake
// ---------------------------------------------------------------------------

pub fn withdraw_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, WithdrawStake<'info>>,
    params: WithdrawStakeParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_lp_staking,
        PerpetualsError::InstructionNotAllowed
    );

    let owner_key = ctx.accounts.owner.key();

    // Load FlpStake
    let flp_stake_info = ctx.accounts.flp_stake_account.to_account_info();
    let mut flp_stake = load_account::<FlpStake>(&flp_stake_info)?;

    require!(
        flp_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    // Calculate total withdrawable amount based on params flags
    let mut withdraw_amount: u64 = 0;

    if params.pending_activation {
        withdraw_amount = math::checked_add(
            withdraw_amount,
            flp_stake.stake_stats.pending_activation,
        )?;
        pool.total_staked.pending_activation = pool
            .total_staked
            .pending_activation
            .saturating_sub(flp_stake.stake_stats.pending_activation);
        flp_stake.stake_stats.pending_activation = 0;
    }

    if params.deactivated {
        withdraw_amount = math::checked_add(
            withdraw_amount,
            flp_stake.stake_stats.deactivated_amount,
        )?;
        pool.total_staked.deactivated_amount = pool
            .total_staked
            .deactivated_amount
            .saturating_sub(flp_stake.stake_stats.deactivated_amount);
        flp_stake.stake_stats.deactivated_amount = 0;
    }

    require!(withdraw_amount > 0, PerpetualsError::InsufficientStakeAmount);

    // Transfer LP tokens from vault to user
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.pool_staked_lp_vault.to_account_info(),
                to: ctx.accounts.receiving_lp_token_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        withdraw_amount,
    )?;

    save_account(&flp_stake, &flp_stake_info)?;
    save_account(&pool, &ctx.accounts.pool.to_account_info())?;

    log_event!(WithdrawStakeLog {
        pool_name: pool.name.clone(),
        owner: owner_key,
        lp_tokens: withdraw_amount,
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Instruction: collect_stake_fees
// ---------------------------------------------------------------------------

pub fn collect_stake_fees<'info>(
    ctx: Context<'_, '_, '_, 'info, CollectStakeFees<'info>>,
    params: CollectStakeRewardParams,
) -> Result<u64> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let pool = load_account::<Pool>(&ctx.accounts.pool.to_account_info())?;
    let mut fee_custody = load_account::<Custody>(&ctx.accounts.fee_custody.to_account_info())?;

    // Check permissions
    msg!("Check permissions");
    require!(
        perpetuals.permissions.allow_fee_distribution,
        PerpetualsError::InstructionNotAllowed
    );

    let owner_key = ctx.accounts.owner.key();

    // Load FlpStake
    let flp_stake_info = ctx.accounts.flp_stake_account.to_account_info();
    let mut flp_stake = load_account::<FlpStake>(&flp_stake_info)?;

    require!(
        flp_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    // Calculate reward based on reward_per_lp_staked delta
    let current_reward_per_lp = fee_custody.fees_stats.reward_per_lp_staked as u128;
    let reward_delta = current_reward_per_lp.saturating_sub(flp_stake.reward_snapshot);

    let total_staked = math::checked_add(
        flp_stake.stake_stats.active_amount,
        flp_stake.stake_stats.pending_deactivation,
    )?;

    let reward_amount = if reward_delta > 0 && total_staked > 0 {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(reward_delta, total_staked as u128)?,
            math::RATE_POWER,
        )?)?
    } else {
        0
    };

    // Add unclaimed rewards
    let total_reward = math::checked_add(reward_amount, flp_stake.unclaimed_rewards)?;

    if total_reward == 0 {
        // Update snapshot even if no reward
        flp_stake.reward_snapshot = current_reward_per_lp;
        save_account(&flp_stake, &flp_stake_info)?;
        return Ok(0);
    }

    // Apply fee share boost based on staking tier
    let fee_share = flp_stake.fee_share_bps;

    let boosted_reward = math::checked_as_u64(math::checked_div(
        math::checked_mul(total_reward as u128, fee_share as u128)?,
        math::BPS_POWER,
    )?)?;

    let reward_to_transfer = if boosted_reward > 0 { boosted_reward } else { total_reward };

    // Transfer reward tokens from fee custody to user
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.fee_custody_token_account.to_account_info(),
                to: ctx.accounts.receiving_token_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        reward_to_transfer,
    )?;

    // Update stake snapshot
    flp_stake.reward_snapshot = current_reward_per_lp;
    flp_stake.unclaimed_rewards = 0;

    // Update fee custody distributed stats
    fee_custody.fees_stats.distributed = math::checked_add(
        fee_custody.fees_stats.distributed,
        reward_to_transfer as u128,
    )?;
    fee_custody.fees_stats.paid = math::checked_add(
        fee_custody.fees_stats.paid,
        reward_to_transfer as u128,
    )?;

    save_account(&flp_stake, &flp_stake_info)?;
    save_account(&fee_custody, &ctx.accounts.fee_custody.to_account_info())?;

    log_event!(CollectStakeRewardLogV2 {
        owner: owner_key,
        pool_name: pool.name.clone(),
        reward_amount: reward_to_transfer,
        reward_mint: fee_custody.mint,
        reward_share: fee_share,
    });

    Ok(reward_to_transfer)
}

// ---------------------------------------------------------------------------
// Instruction: collect_token_reward
// ---------------------------------------------------------------------------

pub fn collect_token_reward<'info>(
    ctx: Context<'_, '_, '_, 'info, CollectTokenReward<'info>>,
    params: CollectTokenRewardParams,
) -> Result<()> {
    let perpetuals = load_account::<Perpetuals>(&ctx.accounts.perpetuals.to_account_info())?;
    let mut token_vault = load_account::<TokenVault>(&ctx.accounts.token_vault.to_account_info())?;

    // Check permissions
    require!(
        token_vault.token_permissions.allow_reward_withdrawal,
        PerpetualsError::InstructionNotAllowed
    );

    let owner_key = ctx.accounts.owner.key();

    // Load TokenStake
    let token_stake_info = ctx.accounts.token_stake_account.to_account_info();
    let mut token_stake = load_account::<TokenStake>(&token_stake_info)?;

    require!(
        token_stake.owner == owner_key,
        PerpetualsError::InvalidOwner
    );

    // Calculate revenue based on revenue_per_faf_staked delta
    let current_revenue_per_faf = token_vault.revenue_per_faf_staked as u128;
    let revenue_delta = current_revenue_per_faf.saturating_sub(token_stake.revenue_snapshot);

    let new_revenue = if revenue_delta > 0 && token_stake.active_stake_amount > 0 {
        math::checked_as_u64(math::checked_div(
            math::checked_mul(revenue_delta, token_stake.active_stake_amount as u128)?,
            math::RATE_POWER,
        )?)?
    } else {
        0
    };

    let total_claimable = math::checked_add(
        token_stake.unclaimed_revenue_amount,
        new_revenue,
    )?;

    // Also include reward_tokens
    let reward_tokens_claimable = token_stake.reward_tokens;

    let total_to_transfer = math::checked_add(total_claimable, reward_tokens_claimable)?;

    if total_to_transfer == 0 {
        token_stake.revenue_snapshot = current_revenue_per_faf;
        save_account(&token_stake, &token_stake_info)?;
        return Ok(());
    }

    // Transfer from vault token account to user
    let seeds: &[&[u8]] = &[b"transfer_authority", &[perpetuals.transfer_authority_bump]];
    let signer_seeds = &[seeds];

    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token::Transfer {
                from: ctx.accounts.token_vault_token_account.to_account_info(),
                to: ctx.accounts.receiving_token_account.to_account_info(),
                authority: ctx.accounts.transfer_authority.to_account_info(),
            },
            signer_seeds,
        ),
        total_to_transfer,
    )?;

    // Update state
    token_stake.unclaimed_revenue_amount = 0;
    token_stake.reward_tokens = 0;
    token_stake.revenue_snapshot = current_revenue_per_faf;

    // Update vault paid
    token_vault.revenue_paid = math::checked_add(
        token_vault.revenue_paid,
        total_claimable as u128,
    )?;
    token_vault.reward_tokens_paid = math::checked_add(
        token_vault.reward_tokens_paid,
        reward_tokens_claimable as u128,
    )?;

    save_account(&token_stake, &token_stake_info)?;
    save_account(&token_vault, &ctx.accounts.token_vault.to_account_info())?;

    log_event!(CollectTokenRewardLog {
        owner: owner_key,
        token_stake: ctx.accounts.token_stake_account.key(),
        amount: total_to_transfer,
        last_epoch_count: token_stake.last_reward_epoch_count,
        padding: [0u64; 2],
    });

    Ok(())
}
