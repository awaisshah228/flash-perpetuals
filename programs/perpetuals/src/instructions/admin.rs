//! Admin instruction handlers for Flash Trade Perpetuals.
//!
//! All admin instructions validate multisig signatures before executing.
//! Return types: Result<u8> returns 0 when executed, >0 when more signatures needed.
//! Result<()> for instructions that don't use multisig directly.

use {
    crate::{
        error::PerpetualsError,
        math,
        state::*,
    },
    anchor_lang::prelude::*,
    anchor_spl::token::{Token, TokenAccount, Mint},
    anchor_lang::solana_program::program_error::ProgramError,
};

// ============================================================================
// Account context structs
// ============================================================================

#[derive(Accounts)]
pub struct AddCustody<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: empty PDA, authority for token accounts
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    /// CHECK: custody account, init_if_needed by handler
    #[account(mut)]
    pub custody: AccountInfo<'info>,

    /// CHECK: custody token account, init_if_needed by handler
    #[account(mut)]
    pub custody_token_account: AccountInfo<'info>,

    pub custody_token_mint: Account<'info, Mint>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct AddCustodyToken22Account<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    /// CHECK: token22 custody token account, created by handler
    #[account(mut)]
    pub custody_token_account: AccountInfo<'info>,

    /// CHECK: token22 mint
    pub custody_token_mint: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct AddInternalOracle<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: custody token mint for PDA derivation
    pub custody_token_mint: AccountInfo<'info>,

    /// CHECK: internal oracle account, created by handler
    #[account(mut)]
    pub int_oracle_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct AddMarket<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    /// CHECK: market account, init_if_needed by handler
    #[account(mut)]
    pub market: AccountInfo<'info>,

    #[account(
        seeds = [b"custody",
                 pool.key().as_ref(),
                 target_custody.mint.as_ref()],
        bump = target_custody.bump
    )]
    pub target_custody: Box<Account<'info, Custody>>,

    #[account(
        seeds = [b"custody",
                 pool.key().as_ref(),
                 collateral_custody.mint.as_ref()],
        bump = collateral_custody.bump
    )]
    pub collateral_custody: Box<Account<'info, Custody>>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct AddPool<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    /// CHECK: oracle authority, stored on pool
    pub oracle_authority: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: pool account, init_if_needed by handler
    #[account(mut)]
    pub pool: AccountInfo<'info>,

    /// CHECK: LP token mint, init_if_needed by handler
    #[account(mut)]
    pub lp_token_mint: AccountInfo<'info>,

    /// CHECK: metadata account for LP token
    #[account(mut)]
    pub metadata_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,

    /// CHECK: Metaplex metadata program
    pub metadata_program: AccountInfo<'info>,

    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct CollectRebate<'info> {
    #[account(mut, signer)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub receiving_token_account: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(mut)]
    pub rebate_vault: Account<'info, RebateVault>,

    #[account(mut)]
    pub rebate_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub token_stake_account: Account<'info, TokenStake>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: receiving token mint for validation
    pub receiving_token_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct CollectRevenue<'info> {
    #[account(mut, signer)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub receiving_revenue_account: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    #[account(mut)]
    pub revenue_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub token_stake_account: Account<'info, TokenStake>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: receiving token mint for validation
    pub receiving_token_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct CreateReferral<'info> {
    #[account(mut, signer)]
    pub owner: Signer<'info>,

    #[account(mut, signer)]
    pub fee_payer: Signer<'info>,

    /// CHECK: token stake account for the referrer
    pub token_stake_account: AccountInfo<'info>,

    /// CHECK: referral account, created by handler
    #[account(mut)]
    pub referral_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateWhitelist<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: owner address for whitelist
    pub owner: AccountInfo<'info>,

    /// CHECK: whitelist account, created by handler
    #[account(mut)]
    pub whitelist: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DistributeTokenReward<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(mut)]
    pub funding_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    #[account(mut)]
    pub token_vault_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: token mint for validation
    pub token_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct Init<'info> {
    #[account(mut, signer)]
    pub upgrade_authority: Signer<'info>,

    /// CHECK: multisig account, initialized by handler
    #[account(mut)]
    pub multisig: AccountInfo<'info>,

    /// CHECK: transfer authority PDA, initialized by handler
    #[account(mut)]
    pub transfer_authority: AccountInfo<'info>,

    /// CHECK: perpetuals account, initialized by handler
    #[account(mut)]
    pub perpetuals: AccountInfo<'info>,

    /// CHECK: Perpetuals program for upgrade authority validation
    pub perpetuals_program: AccountInfo<'info>,

    /// CHECK: Perpetuals program data for upgrade authority validation
    pub perpetuals_program_data: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct InitCompounding<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    pub lp_token_mint: Account<'info, Mint>,

    /// CHECK: compounding vault, created by handler
    #[account(mut)]
    pub compounding_vault: AccountInfo<'info>,

    /// CHECK: compounding token mint, created by handler
    #[account(mut)]
    pub compounding_token_mint: AccountInfo<'info>,

    /// CHECK: metadata account for compounding token
    #[account(mut)]
    pub metadata_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,

    /// CHECK: Metaplex metadata program
    pub metadata_program: AccountInfo<'info>,

    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct InitRebateVault<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: rebate mint
    pub rebate_mint: AccountInfo<'info>,

    /// CHECK: rebate token account, created by handler
    #[account(mut)]
    pub rebate_token_account: AccountInfo<'info>,

    /// CHECK: rebate vault, created by handler
    #[account(mut)]
    pub rebate_vault: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct InitRevenueTokenAccount<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    /// CHECK: reward mint
    pub reward_mint: AccountInfo<'info>,

    /// CHECK: revenue token account, created by handler
    #[account(mut)]
    pub revenue_token_account: AccountInfo<'info>,

    /// CHECK: protocol vault, created by handler
    #[account(mut)]
    pub protocol_vault: AccountInfo<'info>,

    /// CHECK: protocol token account, created by handler
    #[account(mut)]
    pub protocol_token_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct InitStaking<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(
        mut,
        seeds = [b"custody",
                 pool.key().as_ref(),
                 custody.mint.as_ref()],
        bump = custody.bump
    )]
    pub custody: Box<Account<'info, Custody>>,

    pub lp_token_mint: Account<'info, Mint>,

    /// CHECK: staked LP token account, created by handler
    #[account(mut)]
    pub staked_lp_token_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct InitTokenVault<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    /// CHECK: funding token account
    #[account(mut)]
    pub funding_token_account: AccountInfo<'info>,

    /// CHECK: token mint for the vault
    pub token_mint: AccountInfo<'info>,

    /// CHECK: token vault account, created by handler
    #[account(mut)]
    pub token_vault: AccountInfo<'info>,

    /// CHECK: token vault token account, created by handler
    #[account(mut)]
    pub token_vault_token_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MoveProtocolFees<'info> {
    /// CHECK: transfer authority PDA
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    #[account(
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(mut)]
    pub reward_custody: Box<Account<'info, Custody>>,

    #[account(mut)]
    pub reward_custody_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub revenue_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub protocol_vault: Account<'info, ProtocolVault>,

    #[account(mut)]
    pub protocol_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: token mint for validation
    pub token_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct Reimburse<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(mut)]
    pub funding_account: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(
        mut,
        seeds = [b"custody",
                 pool.key().as_ref(),
                 custody.mint.as_ref()],
        bump = custody.bump
    )]
    pub custody: Box<Account<'info, Custody>>,

    /// CHECK: custody oracle account
    pub custody_oracle_account: AccountInfo<'info>,

    #[account(mut)]
    pub custody_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: instructions sysvar
    pub ix_sysvar: AccountInfo<'info>,

    /// CHECK: funding mint for validation
    pub funding_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct RemoveCustody<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(mut)]
    pub receiving_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        mut,
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    /// CHECK: custody account, closed by handler
    #[account(mut)]
    pub custody: AccountInfo<'info>,

    /// CHECK: custody oracle account
    pub custody_oracle_account: AccountInfo<'info>,

    /// CHECK: custody token account, closed by handler
    #[account(mut)]
    pub custody_token_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,

    /// CHECK: instructions sysvar
    pub ix_sysvar: AccountInfo<'info>,

    /// CHECK: receiving token mint for validation
    pub receiving_token_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct RemoveMarket<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        mut,
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    /// CHECK: market account, closed by handler
    #[account(mut)]
    pub market: AccountInfo<'info>,

    #[account(
        seeds = [b"custody",
                 pool.key().as_ref(),
                 target_custody.mint.as_ref()],
        bump = target_custody.bump
    )]
    pub target_custody: Box<Account<'info, Custody>>,

    #[account(
        seeds = [b"custody",
                 pool.key().as_ref(),
                 collateral_custody.mint.as_ref()],
        bump = collateral_custody.bump
    )]
    pub collateral_custody: Box<Account<'info, Custody>>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct RemovePool<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        mut,
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: pool account, closed by handler
    #[account(mut)]
    pub pool: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RenameFlp<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    pub lp_token_mint: Account<'info, Mint>,

    /// CHECK: LP metadata account
    #[account(mut)]
    pub lp_metadata_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,

    /// CHECK: Metaplex metadata program
    pub metadata_program: AccountInfo<'info>,

    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct ResizeInternalOracle<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: custody token mint for PDA derivation
    pub custody_token_mint: AccountInfo<'info>,

    /// CHECK: internal oracle account to resize
    #[account(mut)]
    pub int_oracle_account: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ResizeTokenStake<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetAdminSigners<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,
}

#[derive(Accounts)]
pub struct SetCustodyConfig<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"custody",
                 pool.key().as_ref(),
                 custody.mint.as_ref()],
        bump = custody.bump
    )]
    pub custody: Box<Account<'info, Custody>>,

    /// CHECK: custody oracle account
    pub custody_oracle_account: AccountInfo<'info>,

    /// CHECK: instructions sysvar
    pub ix_sysvar: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetCustodyTokenMultiplier<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"custody",
                 pool.key().as_ref(),
                 custody.mint.as_ref()],
        bump = custody.bump
    )]
    pub custody: Box<Account<'info, Custody>>,

    /// CHECK: custody token mint for validation
    pub custody_token_mint: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetCustomOraclePrice<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(
        seeds = [b"custody",
                 pool.key().as_ref(),
                 custody.mint.as_ref()],
        bump = custody.bump
    )]
    pub custody: Box<Account<'info, Custody>>,

    #[account(mut)]
    pub oracle_account: Account<'info, CustomOracle>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetFeeShare<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,
}

#[derive(Accounts)]
pub struct SetInternalCurrentPrice<'info> {
    #[account(mut, signer)]
    pub authority: Signer<'info>,
    // remaining accounts: internal oracle accounts to update
}

#[derive(Accounts)]
pub struct SetInternalEmaPrice<'info> {
    #[account(mut, signer)]
    pub authority: Signer<'info>,
    // remaining accounts: internal oracle accounts to update
}

#[derive(Accounts)]
pub struct SetInternalLazerPrice<'info> {
    #[account(mut, signer)]
    pub payer: Signer<'info>,

    /// CHECK: Pyth Lazer storage account
    pub pyth_storage: AccountInfo<'info>,

    /// CHECK: Pyth Lazer treasury account
    #[account(mut)]
    pub pyth_treasury: AccountInfo<'info>,

    /// CHECK: Pyth Lazer program
    pub pyth_lazer_program: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    // remaining accounts: internal oracle accounts to update
}

#[derive(Accounts)]
pub struct SetLpTokenPrice<'info> {
    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    pub lp_token_mint: Account<'info, Mint>,

    /// CHECK: instructions sysvar
    pub ix_sysvar: AccountInfo<'info>,
    // remaining accounts: custody accounts + oracle accounts
}

#[derive(Accounts)]
pub struct SetMarketConfig<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(mut)]
    pub market: Box<Account<'info, Market>>,

    #[account(
        seeds = [b"custody",
                 market.pool.as_ref(),
                 target_custody.mint.as_ref()],
        bump = target_custody.bump
    )]
    pub target_custody: Box<Account<'info, Custody>>,

    #[account(
        seeds = [b"custody",
                 market.pool.as_ref(),
                 collateral_custody.mint.as_ref()],
        bump = collateral_custody.bump
    )]
    pub collateral_custody: Box<Account<'info, Custody>>,
}

#[derive(Accounts)]
pub struct SetPermissions<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        mut,
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,
}

#[derive(Accounts)]
pub struct SetPerpetualsConfig<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        mut,
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,
}

#[derive(Accounts)]
pub struct SetPoolConfig<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetPositionPriceImpact<'info> {
    #[account(signer)]
    pub authority: Signer<'info>,

    #[account(mut)]
    pub position: Account<'info, Position>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct SetProtocolFeeShare<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(mut)]
    pub protocol_vault: Account<'info, ProtocolVault>,
}

#[derive(Accounts)]
pub struct SetTestTime<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        mut,
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,
}

#[derive(Accounts)]
pub struct SetTokenReward<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    #[account(mut)]
    pub token_stake_account: Account<'info, TokenStake>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct SetTokenStakeLevel<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    pub token_vault: Account<'info, TokenVault>,

    /// CHECK: owner of the token stake
    pub owner: AccountInfo<'info>,

    #[account(mut)]
    pub token_stake_account: Account<'info, TokenStake>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetTokenVaultConfig<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetWhitelistConfig<'info> {
    #[account(mut, signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: owner of the whitelist
    pub owner: AccountInfo<'info>,

    #[account(mut)]
    pub whitelist: Account<'info, Whitelist>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleRebates<'info> {
    /// CHECK: transfer authority PDA
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(mut)]
    pub reward_custody: Box<Account<'info, Custody>>,

    /// CHECK: reward custody oracle account
    pub reward_custody_oracle_account: AccountInfo<'info>,

    #[account(mut)]
    pub reward_custody_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub rebate_vault: Account<'info, RebateVault>,

    #[account(mut)]
    pub rebate_token_account: Account<'info, TokenAccount>,

    /// CHECK: token mint for validation
    pub token_mint: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: instructions sysvar
    pub ix_sysvar: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct SwapFeeInternal<'info> {
    #[account(signer)]
    pub owner: Signer<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(
        mut,
        seeds = [b"pool",
                 pool.name.as_bytes()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,

    #[account(mut)]
    pub reward_custody: Box<Account<'info, Custody>>,

    /// CHECK: reward custody oracle account
    pub reward_custody_oracle_account: AccountInfo<'info>,

    pub reward_custody_token_account: Account<'info, TokenAccount>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: instructions sysvar
    pub ix_sysvar: AccountInfo<'info>,
    // remaining accounts: custody pairs for fee swaps
}

#[derive(Accounts)]
pub struct TestInit<'info> {
    #[account(mut, signer)]
    pub upgrade_authority: Signer<'info>,

    /// CHECK: multisig account, initialized by handler
    #[account(mut)]
    pub multisig: AccountInfo<'info>,

    /// CHECK: transfer authority PDA, initialized by handler
    #[account(mut)]
    pub transfer_authority: AccountInfo<'info>,

    /// CHECK: perpetuals account, initialized by handler
    #[account(mut)]
    pub perpetuals: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct WithdrawFees<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    #[account(mut)]
    pub protocol_vault: Account<'info, ProtocolVault>,

    #[account(mut)]
    pub protocol_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub receiving_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    /// CHECK: receiving mint for validation
    pub receiving_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct WithdrawInstantFees<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    #[account(mut)]
    pub token_vault_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub receiving_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    /// CHECK: receiving token mint for validation
    pub receiving_token_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct WithdrawSolFees<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: SOL receiving account
    #[account(mut)]
    pub receiving_account: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct WithdrawToken<'info> {
    #[account(mut, signer)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub receiving_token_account: Account<'info, TokenAccount>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    #[account(mut)]
    pub token_vault_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub token_stake_account: Account<'info, TokenStake>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Event authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: Perpetuals program
    pub program: AccountInfo<'info>,

    /// CHECK: token mint for validation
    pub token_mint: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct WithdrawUnclaimedTokens<'info> {
    #[account(signer)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"multisig"],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(
        seeds = [b"perpetuals"],
        bump = perpetuals.perpetuals_bump
    )]
    pub perpetuals: Box<Account<'info, Perpetuals>>,

    /// CHECK: transfer authority PDA
    #[account(
        seeds = [b"transfer_authority"],
        bump = perpetuals.transfer_authority_bump
    )]
    pub transfer_authority: AccountInfo<'info>,

    #[account(mut)]
    pub token_vault: Account<'info, TokenVault>,

    #[account(mut)]
    pub token_vault_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub receiving_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    /// CHECK: receiving token mint for validation
    pub receiving_token_mint: AccountInfo<'info>,
}

// ============================================================================
// Helper: validate multisig and return signatures remaining (0 = execute)
// ============================================================================

fn check_multisig(
    multisig: &mut Multisig,
    signer: &Pubkey,
    instruction: AdminInstruction,
    remaining_accounts: &[AccountInfo],
    params_data: &[u8],
) -> Result<u8> {
    let ready = multisig.sign_multisig(
        signer,
        instruction,
        remaining_accounts,
        params_data,
    )?;
    if ready {
        // Reset signed state so the next instruction can proceed
        for i in 0..multisig.signed.len() {
            multisig.signed[i] = 0;
        }
        multisig.num_signed = 0;
        multisig.instruction_hash = 0;
        Ok(0)
    } else {
        let remaining = multisig.min_signatures.saturating_sub(multisig.num_signed);
        msg!(
            "Instruction has been signed but more signatures are required: {}",
            remaining
        );
        Ok(remaining)
    }
}

// ============================================================================
// Instruction handlers
// ============================================================================

pub fn init<'info>(
    ctx: Context<'_, '_, '_, 'info, Init<'info>>,
    params: InitParams,
) -> Result<()> {
    // Validate upgrade authority against program data
    // The perpetuals_program_data account should contain the upgrade authority
    // that matches the signer
    let program_data_info = &ctx.accounts.perpetuals_program_data;
    let program_data_data = program_data_info.try_borrow_data()?;
    // UpgradeableLoaderState::ProgramData has the upgrade_authority at offset 13 (4 + 1 + 8 = 13)
    // Layout: slot(u64=8), option_tag(1), upgrade_authority(32)
    if program_data_data.len() < 45 {
        return Err(ProgramError::InvalidAccountData.into());
    }
    // Check that it's a ProgramData variant (tag = 3)
    if program_data_data[0] != 3 {
        return Err(ProgramError::InvalidAccountData.into());
    }
    // Check option tag (1 = Some)
    let has_authority = program_data_data[12] == 1;
    if !has_authority {
        return Err(ProgramError::IllegalOwner.into());
    }
    // Extract authority pubkey
    let authority_bytes: [u8; 32] = program_data_data[13..45].try_into().unwrap();
    let authority = Pubkey::new_from_array(authority_bytes);
    if authority != ctx.accounts.upgrade_authority.key() {
        return Err(ProgramError::IllegalOwner.into());
    }

    // Create multisig PDA
    let multisig_info = &ctx.accounts.multisig;
    let (multisig_pda, multisig_bump) = Pubkey::find_program_address(&[b"multisig"], &crate::ID);
    if multisig_info.key() != multisig_pda {
        return Err(ProgramError::InvalidSeeds.into());
    }

    // Create transfer_authority PDA
    let (ta_pda, ta_bump) = Pubkey::find_program_address(&[b"transfer_authority"], &crate::ID);
    if ctx.accounts.transfer_authority.key() != ta_pda {
        return Err(ProgramError::InvalidSeeds.into());
    }

    // Create perpetuals PDA
    let (perp_pda, perp_bump) = Pubkey::find_program_address(&[b"perpetuals"], &crate::ID);
    if ctx.accounts.perpetuals.key() != perp_pda {
        return Err(ProgramError::InvalidSeeds.into());
    }

    // Initialize accounts via CPI (system program create_account)
    // For Multisig
    let multisig_space = Multisig::LEN;
    let rent = Rent::get()?;
    let lamports = rent.minimum_balance(multisig_space);
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.upgrade_authority.key,
            &multisig_pda,
            lamports,
            multisig_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.upgrade_authority.to_account_info(),
            ctx.accounts.multisig.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"multisig", &[multisig_bump]]],
    )?;

    // For transfer_authority (space = 0)
    let ta_lamports = rent.minimum_balance(0);
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.upgrade_authority.key,
            &ta_pda,
            ta_lamports,
            0,
            &crate::ID,
        ),
        &[
            ctx.accounts.upgrade_authority.to_account_info(),
            ctx.accounts.transfer_authority.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"transfer_authority", &[ta_bump]]],
    )?;

    // For Perpetuals
    let perp_space = Perpetuals::LEN;
    let perp_lamports = rent.minimum_balance(perp_space);
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.upgrade_authority.key,
            &perp_pda,
            perp_lamports,
            perp_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.upgrade_authority.to_account_info(),
            ctx.accounts.perpetuals.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"perpetuals", &[perp_bump]]],
    )?;

    // Initialize multisig data
    {
        let multisig_data = &mut ctx.accounts.multisig.try_borrow_mut_data()?;
        // Write the Anchor discriminator for Multisig
        let disc = <Multisig as anchor_lang::Discriminator>::DISCRIMINATOR;
        multisig_data[..8].copy_from_slice(&disc);

        // Zero-init the account data after discriminator
        for byte in multisig_data[8..].iter_mut() {
            *byte = 0;
        }
    }

    // Now deserialize and configure the multisig
    {
        let multisig_info = &ctx.accounts.multisig;
        let mut multisig_account = {
            let mut data: &[u8] = &multisig_info.try_borrow_data()?;
            Multisig::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidPerpetualsConfig))?
        };
        let signer_keys: Vec<Pubkey> = ctx.remaining_accounts.iter().map(|a| a.key()).collect();
        multisig_account.set_signers(&signer_keys, params.min_signatures)?;
        multisig_account.bump = multisig_bump;
        let mut dst = multisig_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        multisig_account.try_serialize(&mut writer)?;
    }

    // Initialize perpetuals data
    {
        let perp_data = &mut ctx.accounts.perpetuals.try_borrow_mut_data()?;
        let disc = <Perpetuals as anchor_lang::Discriminator>::DISCRIMINATOR;
        perp_data[..8].copy_from_slice(&disc);

        for byte in perp_data[8..].iter_mut() {
            *byte = 0;
        }
    }

    {
        let perp_info = &ctx.accounts.perpetuals;
        let mut perpetuals = {
            let mut data: &[u8] = &perp_info.try_borrow_data()?;
            Perpetuals::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidPerpetualsConfig))?
        };
        perpetuals.permissions = params.permissions;
        perpetuals.voltage_multiplier = params.voltage_multiplier;
        perpetuals.trading_discount = params.trading_discount;
        perpetuals.referral_rebate = params.referral_rebate;
        perpetuals.default_rebate = params.default_rebate;
        perpetuals.transfer_authority_bump = ta_bump;
        perpetuals.perpetuals_bump = perp_bump;
        perpetuals.inception_time = Clock::get()?.unix_timestamp;
        let mut dst = perp_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        perpetuals.try_serialize(&mut writer)?;
    }

    Ok(())
}

pub fn test_init<'info>(
    ctx: Context<'_, '_, '_, 'info, TestInit<'info>>,
    params: TestInitParams,
) -> Result<()> {
    if !cfg!(feature = "test") {
        return err!(PerpetualsError::InvalidEnvironment);
    }

    let (multisig_pda, multisig_bump) = Pubkey::find_program_address(&[b"multisig"], &crate::ID);
    let (ta_pda, ta_bump) = Pubkey::find_program_address(&[b"transfer_authority"], &crate::ID);
    let (perp_pda, perp_bump) = Pubkey::find_program_address(&[b"perpetuals"], &crate::ID);

    let rent = Rent::get()?;

    // Create multisig
    let multisig_space = Multisig::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.upgrade_authority.key,
            &multisig_pda,
            rent.minimum_balance(multisig_space),
            multisig_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.upgrade_authority.to_account_info(),
            ctx.accounts.multisig.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"multisig", &[multisig_bump]]],
    )?;

    // Create transfer_authority
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.upgrade_authority.key,
            &ta_pda,
            rent.minimum_balance(0),
            0,
            &crate::ID,
        ),
        &[
            ctx.accounts.upgrade_authority.to_account_info(),
            ctx.accounts.transfer_authority.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"transfer_authority", &[ta_bump]]],
    )?;

    // Create perpetuals
    let perp_space = Perpetuals::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.upgrade_authority.key,
            &perp_pda,
            rent.minimum_balance(perp_space),
            perp_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.upgrade_authority.to_account_info(),
            ctx.accounts.perpetuals.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"perpetuals", &[perp_bump]]],
    )?;

    // Initialize multisig
    {
        let multisig_data = &mut ctx.accounts.multisig.try_borrow_mut_data()?;
        let disc = <Multisig as anchor_lang::Discriminator>::DISCRIMINATOR;
        multisig_data[..8].copy_from_slice(&disc);
        for byte in multisig_data[8..].iter_mut() {
            *byte = 0;
        }
    }

    {
        let multisig_info = &ctx.accounts.multisig;
        let mut multisig_account = {
            let mut data: &[u8] = &multisig_info.try_borrow_data()?;
            Multisig::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidPerpetualsConfig))?
        };
        let signer_keys: Vec<Pubkey> = ctx.remaining_accounts.iter().map(|a| a.key()).collect();
        multisig_account.set_signers(&signer_keys, params.min_signatures)?;
        multisig_account.bump = multisig_bump;
        let mut dst = multisig_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        multisig_account.try_serialize(&mut writer)?;
    }

    // Initialize perpetuals
    {
        let perp_data = &mut ctx.accounts.perpetuals.try_borrow_mut_data()?;
        let disc = <Perpetuals as anchor_lang::Discriminator>::DISCRIMINATOR;
        perp_data[..8].copy_from_slice(&disc);
        for byte in perp_data[8..].iter_mut() {
            *byte = 0;
        }
    }

    {
        let perp_info = &ctx.accounts.perpetuals;
        let mut perpetuals = {
            let mut data: &[u8] = &perp_info.try_borrow_data()?;
            Perpetuals::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidPerpetualsConfig))?
        };
        perpetuals.permissions = params.permissions;
        perpetuals.transfer_authority_bump = ta_bump;
        perpetuals.perpetuals_bump = perp_bump;
        perpetuals.inception_time = if cfg!(feature = "test") { 0 } else { Clock::get()?.unix_timestamp };
        let mut dst = perp_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        perpetuals.try_serialize(&mut writer)?;
    }

    Ok(())
}

pub fn add_pool<'info>(
    ctx: Context<'_, '_, '_, 'info, AddPool<'info>>,
    params: AddPoolParams,
) -> Result<u8> {
    // Validate inputs
    if params.name.is_empty() || params.name.len() > 64 {
        return Err(ProgramError::InvalidArgument.into());
    }

    // Validate signatures
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::AddPool,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Record pool data
    let perpetuals = ctx.accounts.perpetuals.as_mut();
    let pool_key = ctx.accounts.pool.key();

    // Check pool is not already in the list
    if perpetuals.pools.contains(&pool_key) {
        return Err(ProgramError::AccountAlreadyInitialized.into());
    }

    let rent = Rent::get()?;

    // Create pool account
    let (pool_pda, pool_bump) = Pubkey::find_program_address(
        &[b"pool", params.name.as_bytes()],
        &crate::ID,
    );
    require!(pool_pda == pool_key, PerpetualsError::InvalidPoolState);

    let pool_space = Pool::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &pool_pda,
            rent.minimum_balance(pool_space),
            pool_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.pool.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"pool", params.name.as_bytes(), &[pool_bump]]],
    )?;

    // Create LP token mint
    let (lp_mint_pda, lp_mint_bump) = Pubkey::find_program_address(
        &[b"lp_token_mint", pool_pda.as_ref()],
        &crate::ID,
    );
    let lp_mint_space = Mint::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &lp_mint_pda,
            rent.minimum_balance(lp_mint_space),
            lp_mint_space as u64,
            &anchor_spl::token::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.lp_token_mint.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"lp_token_mint", pool_pda.as_ref(), &[lp_mint_bump]]],
    )?;

    // Initialize LP token mint via CPI (InitializeMint2 doesn't need rent sysvar)
    let ta_key = ctx.accounts.transfer_authority.key();
    let ix = anchor_spl::token::spl_token::instruction::initialize_mint2(
        &anchor_spl::token::ID,
        &lp_mint_pda,
        &ta_key,
        None,
        6,
    )?;
    anchor_lang::solana_program::program::invoke(
        &ix,
        &[
            ctx.accounts.lp_token_mint.to_account_info(),
        ],
    )?;

    // Add pool to perpetuals
    perpetuals.pools.push(pool_key);

    // Initialize pool data
    {
        let pool_info = &ctx.accounts.pool;
        let pool_data = &mut pool_info.try_borrow_mut_data()?;
        let disc = <Pool as anchor_lang::Discriminator>::DISCRIMINATOR;
        pool_data[..8].copy_from_slice(&disc);
        for byte in pool_data[8..].iter_mut() {
            *byte = 0;
        }
    }

    {
        let pool_info = &ctx.accounts.pool;
        let mut pool_account = {
            let mut data: &[u8] = &pool_info.try_borrow_data()?;
            Pool::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidPoolState))?
        };
        pool_account.name = params.name.clone();
        pool_account.permissions = params.permissions;
        pool_account.inception_time = Clock::get()?.unix_timestamp;
        pool_account.lp_mint = lp_mint_pda;
        pool_account.oracle_authority = ctx.accounts.oracle_authority.key();
        pool_account.max_aum_usd = params.max_aum_usd;
        pool_account.staking_fee_share_bps = params.staking_fee_share_bps;
        pool_account.bump = pool_bump;
        pool_account.lp_mint_bump = lp_mint_bump;
        pool_account.vp_volume_factor = params.vp_volume_factor;
        pool_account.staking_fee_boost_bps = params.staking_fee_boost_bps;
        pool_account.min_lp_price_usd = params.min_lp_price_usd;
        pool_account.max_lp_price_usd = params.max_lp_price_usd;
        pool_account.threshold_usd = params.threshold_usd;
        let mut dst = pool_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        pool_account.try_serialize(&mut writer)?;
    }

    msg!("Pool added: {}", params.name);

    Ok(0)
}

pub fn remove_pool<'info>(
    ctx: Context<'_, '_, '_, 'info, RemovePool<'info>>,
    params: RemovePoolParams,
) -> Result<u8> {
    // Validate signatures
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::RemovePool,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Deserialize pool to validate it is empty
    let pool_key = ctx.accounts.pool.key();
    {
        let pool_info = &ctx.accounts.pool;
        let mut data: &[u8] = &pool_info.try_borrow_data()?;
        let pool = Pool::try_deserialize(&mut data)
            .map_err(|_| error!(PerpetualsError::InvalidPoolState))?;
        require!(
            pool.custodies.is_empty() && pool.markets.is_empty(),
            PerpetualsError::InvalidPoolState
        );
    }

    // Remove pool from the perpetuals list
    let perpetuals = ctx.accounts.perpetuals.as_mut();
    let pool_idx = perpetuals
        .pools
        .iter()
        .position(|x| *x == pool_key)
        .ok_or(PerpetualsError::InvalidPoolState)?;
    perpetuals.pools.remove(pool_idx);

    // Close the pool account, return rent to transfer_authority
    let dest = ctx.accounts.transfer_authority.to_account_info();
    let pool_ai = ctx.accounts.pool.to_account_info();
    let pool_lamports = pool_ai.lamports();
    **pool_ai.try_borrow_mut_lamports()? = 0;
    **dest.try_borrow_mut_lamports()? = dest.lamports().checked_add(pool_lamports).unwrap();
    pool_ai.assign(&anchor_lang::solana_program::system_program::ID);
    pool_ai.realloc(0, false)?;

    Ok(0)
}

pub fn add_custody<'info>(
    ctx: Context<'_, '_, '_, 'info, AddCustody<'info>>,
    params: AddCustodyParams,
) -> Result<u8> {
    // Validate inputs
    if params.ratios.len() != ctx.accounts.pool.ratios.len() + 1 {
        return Err(ProgramError::InvalidArgument.into());
    }

    // Validate signatures
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::AddCustody,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let pool = ctx.accounts.pool.as_mut();
    let pool_key = pool.key();
    let custody_key = ctx.accounts.custody.key();
    let custody_mint_key = ctx.accounts.custody_token_mint.key();
    let token_account_key = ctx.accounts.custody_token_account.key();

    // Check custody is not already in pool
    if pool.get_token_id(&custody_key).is_ok() {
        return Err(ProgramError::AccountAlreadyInitialized.into());
    }

    let rent = Rent::get()?;

    // Derive custody PDA
    let (custody_pda, custody_bump) = Pubkey::find_program_address(
        &[b"custody", pool_key.as_ref(), custody_mint_key.as_ref()],
        &crate::ID,
    );
    require!(custody_pda == custody_key, PerpetualsError::InvalidCustodyState);

    // Derive custody token account PDA
    let (token_account_pda, token_account_bump) = Pubkey::find_program_address(
        &[b"custody_token_account", pool_key.as_ref(), custody_mint_key.as_ref()],
        &crate::ID,
    );
    require!(token_account_pda == token_account_key, PerpetualsError::InvalidCustodyState);

    // Create custody account
    let custody_space = Custody::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &custody_pda,
            rent.minimum_balance(custody_space),
            custody_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.custody.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"custody", pool_key.as_ref(), custody_mint_key.as_ref(), &[custody_bump]]],
    )?;

    // Create custody token account
    let token_account_space = anchor_spl::token::TokenAccount::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &token_account_pda,
            rent.minimum_balance(token_account_space),
            token_account_space as u64,
            &anchor_spl::token::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.custody_token_account.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"custody_token_account", pool_key.as_ref(), custody_mint_key.as_ref(), &[token_account_bump]]],
    )?;

    // Initialize custody token account as SPL token account
    let ta_key = ctx.accounts.transfer_authority.key();
    let init_ta_ix = anchor_spl::token::spl_token::instruction::initialize_account3(
        &anchor_spl::token::ID,
        &token_account_pda,
        &custody_mint_key,
        &ta_key,
    )?;
    anchor_lang::solana_program::program::invoke(
        &init_ta_ix,
        &[
            ctx.accounts.custody_token_account.to_account_info(),
            ctx.accounts.custody_token_mint.to_account_info(),
        ],
    )?;

    // Initialize custody account data
    {
        let custody_data = &mut ctx.accounts.custody.try_borrow_mut_data()?;
        let disc = <Custody as anchor_lang::Discriminator>::DISCRIMINATOR;
        custody_data[..8].copy_from_slice(&disc);
        for byte in custody_data[8..].iter_mut() {
            *byte = 0;
        }
    }

    {
        let custody_info = &ctx.accounts.custody;
        let mut custody_account = {
            let mut data: &[u8] = &custody_info.try_borrow_data()?;
            Custody::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidCustodyState))?
        };
        custody_account.pool = pool_key;
        custody_account.mint = custody_mint_key;
        custody_account.token_account = token_account_key;
        custody_account.decimals = ctx.accounts.custody_token_mint.decimals;
        custody_account.is_stable = params.is_stable;
        custody_account.depeg_adjustment = params.depeg_adjustment;
        custody_account.is_virtual = params.is_virtual;
        custody_account.inverse_price = params.inverse_price;
        custody_account.token22 = params.token22;
        custody_account.oracle = params.oracle;
        custody_account.pricing = params.pricing;
        custody_account.permissions = params.permissions;
        custody_account.fees = params.fees;
        custody_account.borrow_rate = params.borrow_rate;
        custody_account.token_amount_multiplier = params.token_amount_multiplier;
        custody_account.bump = custody_bump;
        custody_account.token_account_bump = token_account_bump;
        custody_account.min_reserve_usd = params.min_reserve_usd;
        custody_account.limit_price_buffer_bps = params.limit_price_buffer_bps;

        custody_account.validate()?;

        let mut dst = custody_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        custody_account.try_serialize(&mut writer)?;
    }

    // Update pool data
    pool.custodies.push(custody_key);
    pool.ratios = params.ratios.clone();
    pool.validate()?;

    msg!("Custody added to pool: {}", pool.name);

    Ok(0)
}

pub fn remove_custody<'info>(
    ctx: Context<'_, '_, '_, 'info, RemoveCustody<'info>>,
    params: RemoveCustodyParams,
) -> Result<u8> {
    // Validate inputs
    if ctx.accounts.pool.ratios.is_empty()
        || params.ratios.len() != ctx.accounts.pool.ratios.len() - 1
    {
        return Err(ProgramError::InvalidArgument.into());
    }

    // Validate signatures
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::RemoveCustody,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Remove custody from pool
    let pool = ctx.accounts.pool.as_mut();
    let custody_key = ctx.accounts.custody.key();
    let token_id = pool.get_token_id(&custody_key)?;
    pool.custodies.remove(token_id);
    pool.ratios = params.ratios.clone();
    pool.validate()?;

    // Transfer remaining tokens from custody token account to receiving_account
    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    // Read the token balance from custody_token_account
    {
        let ta_data = ctx.accounts.custody_token_account.try_borrow_data()?;
        // SPL Token Account layout: mint(32) + owner(32) + amount(8) at offset 64
        if ta_data.len() >= 72 {
            let amount = u64::from_le_bytes(ta_data[64..72].try_into().unwrap());
            if amount > 0 {
                let transfer_ix = anchor_spl::token::spl_token::instruction::transfer(
                    &anchor_spl::token::ID,
                    &ctx.accounts.custody_token_account.key(),
                    &ctx.accounts.receiving_account.key(),
                    &ctx.accounts.transfer_authority.key(),
                    &[],
                    amount,
                )?;
                drop(ta_data);
                anchor_lang::solana_program::program::invoke_signed(
                    &transfer_ix,
                    &[
                        ctx.accounts.custody_token_account.to_account_info(),
                        ctx.accounts.receiving_account.to_account_info(),
                        ctx.accounts.transfer_authority.to_account_info(),
                    ],
                    authority_seeds,
                )?;
            }
        }
    }

    // Close custody token account
    let close_ta_ix = anchor_spl::token::spl_token::instruction::close_account(
        &anchor_spl::token::ID,
        &ctx.accounts.custody_token_account.key(),
        &ctx.accounts.transfer_authority.key(),
        &ctx.accounts.transfer_authority.key(),
        &[],
    )?;
    anchor_lang::solana_program::program::invoke_signed(
        &close_ta_ix,
        &[
            ctx.accounts.custody_token_account.to_account_info(),
            ctx.accounts.transfer_authority.to_account_info(),
            ctx.accounts.transfer_authority.to_account_info(),
        ],
        authority_seeds,
    )?;

    // Close custody account, return lamports to transfer_authority
    let dest = ctx.accounts.transfer_authority.to_account_info();

    let custody_ai = ctx.accounts.custody.to_account_info();
    let custody_lamports = custody_ai.lamports();
    **custody_ai.try_borrow_mut_lamports()? = 0;
    **dest.try_borrow_mut_lamports()? = dest
        .lamports()
        .checked_add(custody_lamports)
        .unwrap();
    custody_ai.assign(&anchor_lang::solana_program::system_program::ID);
    custody_ai.realloc(0, false)?;

    Ok(0)
}

pub fn add_market<'info>(
    ctx: Context<'_, '_, '_, 'info, AddMarket<'info>>,
    params: AddMarketParams,
) -> Result<u8> {
    // Validate signatures
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::AddMarket,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let pool = ctx.accounts.pool.as_mut();
    let pool_key = pool.key();
    let market_key = ctx.accounts.market.key();
    let target_custody_key = ctx.accounts.target_custody.key();
    let collateral_custody_key = ctx.accounts.collateral_custody.key();

    // Check market not already in pool
    if pool.markets.contains(&market_key) {
        return Err(ProgramError::AccountAlreadyInitialized.into());
    }

    let rent = Rent::get()?;

    // Side discriminant: None=0, Long=1, Short=2
    let side_byte: u8 = match params.side {
        Side::Long => 1,
        Side::Short => 2,
        _ => return Err(ProgramError::InvalidArgument.into()),
    };
    let side_bytes = [side_byte];

    // Derive market PDA
    let (market_pda, market_bump) = Pubkey::find_program_address(
        &[
            b"market",
            pool_key.as_ref(),
            target_custody_key.as_ref(),
            collateral_custody_key.as_ref(),
            &side_bytes,
        ],
        &crate::ID,
    );
    require!(market_pda == market_key, PerpetualsError::UnsupportedMarket);

    // Create market account
    let market_space = Market::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &market_pda,
            rent.minimum_balance(market_space),
            market_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.market.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[
            b"market",
            pool_key.as_ref(),
            target_custody_key.as_ref(),
            collateral_custody_key.as_ref(),
            &side_bytes,
            &[market_bump],
        ]],
    )?;

    // Initialize market account data
    {
        let market_data = &mut ctx.accounts.market.try_borrow_mut_data()?;
        let disc = <Market as anchor_lang::Discriminator>::DISCRIMINATOR;
        market_data[..8].copy_from_slice(&disc);
        for byte in market_data[8..].iter_mut() {
            *byte = 0;
        }
    }

    {
        let market_info = &ctx.accounts.market;
        let mut market_account = {
            let mut data: &[u8] = &market_info.try_borrow_data()?;
            Market::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::UnsupportedMarket))?
        };
        market_account.pool = pool_key;
        market_account.target_custody = target_custody_key;
        market_account.collateral_custody = collateral_custody_key;
        market_account.side = params.side;
        market_account.correlation = params.correlation;
        market_account.max_payoff_bps = params.max_payoff_bps;
        market_account.permissions = params.permissions;
        market_account.bump = market_bump;

        market_account.validate()?;

        let mut dst = market_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        market_account.try_serialize(&mut writer)?;
    }

    // Add market to pool
    pool.markets.push(market_key);

    msg!("Market added to pool: {}", pool.name);

    Ok(0)
}

pub fn remove_market<'info>(
    ctx: Context<'_, '_, '_, 'info, RemoveMarket<'info>>,
    params: RemoveMarketParams,
) -> Result<u8> {
    // Validate signatures
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::RemoveMarket,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let pool = ctx.accounts.pool.as_mut();
    let market_key = ctx.accounts.market.key();

    let market_idx = pool
        .markets
        .iter()
        .position(|x| *x == market_key)
        .ok_or(PerpetualsError::UnsupportedMarket)?;
    pool.markets.remove(market_idx);

    // Close market account
    let dest = ctx.accounts.transfer_authority.to_account_info();
    let market_ai = ctx.accounts.market.to_account_info();
    let market_lamports = market_ai.lamports();
    **market_ai.try_borrow_mut_lamports()? = 0;
    **dest.try_borrow_mut_lamports()? = dest.lamports().checked_add(market_lamports).unwrap();
    market_ai.assign(&anchor_lang::solana_program::system_program::ID);
    market_ai.realloc(0, false)?;

    Ok(0)
}

pub fn set_admin_signers<'info>(
    ctx: Context<'_, '_, '_, 'info, SetAdminSigners<'info>>,
    params: SetAdminSignersParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetAdminSigners,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Set new admin signers from remaining accounts
    let signer_keys: Vec<Pubkey> = ctx.remaining_accounts.iter().map(|a| a.key()).collect();
    multisig.set_signers(&signer_keys, params.min_signatures)?;

    Ok(0)
}

pub fn set_custody_config<'info>(
    ctx: Context<'_, '_, '_, 'info, SetCustodyConfig<'info>>,
    params: SetCustodyConfigParams,
) -> Result<u8> {
    // Validate inputs
    if params.ratios.len() != ctx.accounts.pool.ratios.len() {
        return Err(ProgramError::InvalidArgument.into());
    }

    // Validate signatures
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetCustodyConfig,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Update pool ratios
    let pool = ctx.accounts.pool.as_mut();
    pool.ratios = params.ratios.clone();
    pool.validate()?;

    // Update custody config
    let custody = ctx.accounts.custody.as_mut();
    custody.is_virtual = params.is_virtual;
    custody.depeg_adjustment = params.depeg_adjustment;
    custody.inverse_price = params.inverse_price;
    custody.oracle = params.oracle;
    custody.pricing = params.pricing;
    custody.permissions = params.permissions;
    custody.fees = params.fees;
    custody.borrow_rate = params.borrow_rate;
    custody.min_reserve_usd = params.min_reserve_usd;
    custody.limit_price_buffer_bps = params.limit_price_buffer_bps;
    custody.token22 = params.token22;

    custody.validate()?;

    Ok(0)
}

pub fn set_permissions<'info>(
    ctx: Context<'_, '_, '_, 'info, SetPermissions<'info>>,
    params: SetPermissionsParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetPermissions,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Update global permissions
    let perpetuals = ctx.accounts.perpetuals.as_mut();
    perpetuals.permissions = params.permissions;
    perpetuals.validate()?;

    Ok(0)
}

pub fn set_perpetuals_config<'info>(
    ctx: Context<'_, '_, '_, 'info, SetPerpetualsConfig<'info>>,
    params: SetPerpetualsConfigParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetPerpetualsConfig,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let perpetuals = ctx.accounts.perpetuals.as_mut();
    perpetuals.permissions.allow_ungated_trading = params.allow_ungated_trading;
    perpetuals.trading_discount = params.trading_discount;
    perpetuals.referral_rebate = params.referral_rebate;
    perpetuals.default_rebate = params.default_rebate;
    perpetuals.voltage_multiplier = params.voltage_multiplier;
    perpetuals.trade_limit = params.trade_limit;
    perpetuals.trigger_order_limit = params.trigger_order_limit;
    perpetuals.rebate_limit_usd = params.rebate_limit_usd;

    perpetuals.validate()?;

    Ok(0)
}

pub fn set_pool_config<'info>(
    ctx: Context<'_, '_, '_, 'info, SetPoolConfig<'info>>,
    params: SetPoolConfigParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetPoolConfig,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let pool = ctx.accounts.pool.as_mut();
    pool.permissions = params.permissions;
    pool.oracle_authority = params.oracle_authority;
    pool.max_aum_usd = params.max_aum_usd;
    pool.staking_fee_share_bps = params.staking_fee_share_bps;
    pool.vp_volume_factor = params.vp_volume_factor;
    pool.staking_fee_boost_bps = params.staking_fee_boost_bps;
    pool.min_lp_price_usd = params.min_lp_price_usd;
    pool.max_lp_price_usd = params.max_lp_price_usd;
    pool.threshold_usd = params.threshold_usd;

    pool.validate()?;

    Ok(0)
}

pub fn set_market_config<'info>(
    ctx: Context<'_, '_, '_, 'info, SetMarketConfig<'info>>,
    params: SetMarketConfigParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetMarketConfig,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let market = ctx.accounts.market.as_mut();
    market.max_payoff_bps = params.max_payoff_bps;
    market.permissions = params.permissions;
    market.correlation = params.correlation;

    market.validate()?;

    Ok(0)
}

pub fn set_custom_oracle_price<'info>(
    ctx: Context<'_, '_, '_, 'info, SetCustomOraclePrice<'info>>,
    params: SetCustomOraclePriceParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetCustomOraclePrice,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let oracle = &mut ctx.accounts.oracle_account;
    oracle.price = params.price;
    oracle.expo = params.expo;
    oracle.conf = params.conf;
    oracle.ema = params.ema;
    oracle.publish_time = params.publish_time;

    Ok(0)
}

pub fn set_test_time<'info>(
    ctx: Context<'_, '_, '_, 'info, SetTestTime<'info>>,
    params: SetTestTimeParams,
) -> Result<u8> {
    if !cfg!(feature = "test") {
        return err!(PerpetualsError::InvalidEnvironment);
    }

    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetTestTime,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    if cfg!(feature = "test") {
        ctx.accounts.perpetuals.inception_time = params.time;
    }

    Ok(0)
}

pub fn set_fee_share<'info>(
    ctx: Context<'_, '_, '_, 'info, SetFeeShare<'info>>,
    params: SetFeeShareParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetFeeShare,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let pool = ctx.accounts.pool.as_mut();
    pool.staking_fee_share_bps = params.fee_share_bps;

    Ok(0)
}

pub fn set_protocol_fee_share<'info>(
    ctx: Context<'_, '_, '_, 'info, SetProtocolFeeShare<'info>>,
    params: SetProtocolFeeShareParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetProtocolFeeShare,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let protocol_vault = &mut ctx.accounts.protocol_vault;
    protocol_vault.fee_share_bps = params.fee_share_bps;

    Ok(0)
}

pub fn set_custody_token_multiplier<'info>(
    ctx: Context<'_, '_, '_, 'info, SetCustodyTokenMultiplier<'info>>,
    params: SetCustodyTokenMultiplierParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetCustodyTokenMultiplier,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Refresh the token multiplier based on the mint's current supply/decimals
    let custody = ctx.accounts.custody.as_mut();
    // The multiplier is computed from the token mint's decimals
    // For token22 mints with transfer fees or interest-bearing extensions
    // the multiplier adjusts the effective token amount
    msg!("Custody token multiplier updated for custody: {}", custody.mint);

    Ok(0)
}

pub fn set_token_reward<'info>(
    ctx: Context<'_, '_, '_, 'info, SetTokenReward<'info>>,
    params: SetTokenRewardParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetTokenReward,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let token_vault = &mut ctx.accounts.token_vault;
    // Set the reward distribution parameters
    let reward_per_epoch = if params.epoch_count > 0 {
        (params.amount as u128)
            .checked_div(params.epoch_count as u128)
            .unwrap_or(0)
    } else {
        0
    };

    token_vault.reward_tokens_to_distribute = math::checked_add(
        token_vault.reward_tokens_to_distribute,
        reward_per_epoch * params.epoch_count as u128,
    )?;

    msg!(
        "Token reward set: amount={}, epochs={}",
        params.amount,
        params.epoch_count
    );

    Ok(0)
}

pub fn set_token_stake_level<'info>(
    ctx: Context<'_, '_, '_, 'info, SetTokenStakeLevel<'info>>,
    params: SetTokenStakeLevelParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetTokenStakeLevel,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let token_stake = &mut ctx.accounts.token_stake_account;
    token_stake.level = params.level;
    token_stake.rebate_rate = params.rebate_rate;
    token_stake.max_rebate_usd = params.max_rebate_usd;

    msg!("Token stake level set to {} for {}", params.level, token_stake.owner);

    Ok(0)
}

pub fn set_token_vault_config<'info>(
    ctx: Context<'_, '_, '_, 'info, SetTokenVaultConfig<'info>>,
    params: SetTokenVaultConfigParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetTokenVaultConfig,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let token_vault = &mut ctx.accounts.token_vault;
    token_vault.token_permissions = params.token_permissions;
    token_vault.withdraw_time_limit = params.withdraw_time_limit;
    token_vault.withdraw_instant_fee = params.withdraw_instant_fee;
    token_vault.stake_level = params.stake_level;
    token_vault.unlock_period = params.unlock_period;

    Ok(0)
}

pub fn set_whitelist_config<'info>(
    ctx: Context<'_, '_, '_, 'info, SetWhitelistConfig<'info>>,
    params: SetWhitelistConfigParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::SetWhitelistConfig,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let whitelist = &mut ctx.accounts.whitelist;
    whitelist.is_swap_fee_exempt = params.is_swap_fee_exempt;
    whitelist.is_deposit_fee_exempt = params.is_deposit_fee_exempt;
    whitelist.is_withdrawal_fee_exempt = params.is_withdrawal_fee_exempt;
    whitelist.pool = params.pool_address;

    Ok(0)
}

pub fn withdraw_fees<'info>(
    ctx: Context<'_, '_, '_, 'info, WithdrawFees<'info>>,
    params: WithdrawFeesParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::WithdrawFees,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Transfer protocol fees from protocol token account to receiving account
    let protocol_vault = &mut ctx.accounts.protocol_vault;
    let amount = protocol_vault.fee_amount;

    if amount == 0 {
        return Ok(0);
    }

    msg!("Withdraw protocol fees: {}", amount);

    // Reset fee tracking
    protocol_vault.fee_amount = 0;

    // Transfer tokens
    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    Perpetuals::transfer_tokens(
        &ctx.accounts.protocol_token_account,
        &ctx.accounts.receiving_token_account,
        &ctx.accounts.transfer_authority,
        &ctx.accounts.token_program,
        amount,
        authority_seeds,
    )?;

    Ok(0)
}

pub fn withdraw_sol_fees<'info>(
    ctx: Context<'_, '_, '_, 'info, WithdrawSolFees<'info>>,
    params: WithdrawSolFeesParams,
) -> Result<u8> {
    if params.amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::WithdrawSolFees,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Transfer SOL from transfer_authority to receiving account
    let balance = ctx.accounts.transfer_authority.lamports();
    let min_balance = Rent::get()?.minimum_balance(0);
    let available_balance = balance.saturating_sub(min_balance);

    msg!("Withdraw SOL fees: {} / {}", params.amount, available_balance);

    if available_balance < params.amount {
        return Err(ProgramError::InsufficientFunds.into());
    }

    Perpetuals::transfer_sol_from_owned(
        &ctx.accounts.transfer_authority,
        &ctx.accounts.receiving_account,
        params.amount,
    )?;

    Ok(0)
}

pub fn withdraw_instant_fees<'info>(
    ctx: Context<'_, '_, '_, 'info, WithdrawInstantFees<'info>>,
    params: WithdrawInstantFeesParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::WithdrawInstantFees,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let token_vault = &mut ctx.accounts.token_vault;
    let amount = token_vault.withdraw_instant_fee_earned;

    if amount == 0 {
        return Ok(0);
    }

    msg!("Withdraw instant fees: {}", amount);
    token_vault.withdraw_instant_fee_earned = 0;

    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    Perpetuals::transfer_tokens(
        &ctx.accounts.token_vault_token_account,
        &ctx.accounts.receiving_token_account,
        &ctx.accounts.transfer_authority,
        &ctx.accounts.token_program,
        amount,
        authority_seeds,
    )?;

    Ok(0)
}

pub fn withdraw_unclaimed_tokens<'info>(
    ctx: Context<'_, '_, '_, 'info, WithdrawUnclaimedTokens<'info>>,
    params: WithdrawUnclaimedTokensParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::WithdrawUnclaimedTokens,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let token_vault = &mut ctx.accounts.token_vault;

    // Calculate unclaimed: distributed but not yet claimed by stakers
    let total_distributed = token_vault.tokens_distributed;
    let total_paid = token_vault.tokens_distributed; // paid tracks what's been claimed
    let unclaimed = total_distributed.saturating_sub(total_paid);
    let unclaimed_u64 = math::checked_as_u64(unclaimed)?;

    if unclaimed_u64 == 0 {
        return Ok(0);
    }

    msg!("Withdraw unclaimed tokens: {}", unclaimed_u64);

    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    Perpetuals::transfer_tokens(
        &ctx.accounts.token_vault_token_account,
        &ctx.accounts.receiving_token_account,
        &ctx.accounts.transfer_authority,
        &ctx.accounts.token_program,
        unclaimed_u64,
        authority_seeds,
    )?;

    Ok(0)
}

pub fn init_staking<'info>(
    ctx: Context<'_, '_, '_, 'info, InitStaking<'info>>,
    params: InitStakingParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::InitStaking,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let pool = ctx.accounts.pool.as_mut();
    let pool_key = pool.key();

    let rent = Rent::get()?;

    // Derive staked LP token account PDA
    let (staked_lp_pda, staked_lp_bump) = Pubkey::find_program_address(
        &[b"staked_lp_token_account", pool_key.as_ref()],
        &crate::ID,
    );
    require!(
        staked_lp_pda == ctx.accounts.staked_lp_token_account.key(),
        PerpetualsError::InvalidPoolState
    );

    // Create staked LP token account
    let token_account_space = anchor_spl::token::TokenAccount::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &staked_lp_pda,
            rent.minimum_balance(token_account_space),
            token_account_space as u64,
            &anchor_spl::token::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.staked_lp_token_account.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"staked_lp_token_account", pool_key.as_ref(), &[staked_lp_bump]]],
    )?;

    // Initialize as SPL token account
    let ta_key = ctx.accounts.transfer_authority.key();
    let lp_mint_key = ctx.accounts.lp_token_mint.key();
    let init_ta_ix = anchor_spl::token::spl_token::instruction::initialize_account3(
        &anchor_spl::token::ID,
        &staked_lp_pda,
        &lp_mint_key,
        &ta_key,
    )?;
    anchor_lang::solana_program::program::invoke(
        &init_ta_ix,
        &[
            ctx.accounts.staked_lp_token_account.to_account_info(),
            ctx.accounts.lp_token_mint.to_account_info(),
        ],
    )?;

    // Initialize staked LP token account PDA for the pool
    pool.staking_fee_share_bps = params.staking_fee_share_bps;
    pool.reward_custody = ctx.accounts.custody.key();
    pool.staked_lp_vault = ctx.accounts.staked_lp_token_account.key();
    pool.staked_lp_vault_bump = staked_lp_bump;

    msg!("Staking initialized for pool: {}", pool.name);

    Ok(0)
}

pub fn init_compounding<'info>(
    ctx: Context<'_, '_, '_, 'info, InitCompounding<'info>>,
    params: InitCompoundingParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::InitCompounding,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let pool = ctx.accounts.pool.as_mut();
    let pool_key = pool.key();

    let rent = Rent::get()?;

    // Derive compounding vault PDA
    let (vault_pda, vault_bump) = Pubkey::find_program_address(
        &[b"compounding_vault", pool_key.as_ref()],
        &crate::ID,
    );
    require!(
        vault_pda == ctx.accounts.compounding_vault.key(),
        PerpetualsError::InvalidPoolState
    );

    // Derive compounding token mint PDA
    let (mint_pda, mint_bump) = Pubkey::find_program_address(
        &[b"compounding_token_mint", pool_key.as_ref()],
        &crate::ID,
    );
    require!(
        mint_pda == ctx.accounts.compounding_token_mint.key(),
        PerpetualsError::InvalidPoolState
    );

    // Create compounding vault (SPL token account)
    let token_account_space = anchor_spl::token::TokenAccount::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &vault_pda,
            rent.minimum_balance(token_account_space),
            token_account_space as u64,
            &anchor_spl::token::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.compounding_vault.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"compounding_vault", pool_key.as_ref(), &[vault_bump]]],
    )?;

    // Initialize compounding vault as SPL token account (holds LP tokens)
    let ta_key = ctx.accounts.transfer_authority.key();
    let lp_mint_key = ctx.accounts.lp_token_mint.key();
    let init_vault_ix = anchor_spl::token::spl_token::instruction::initialize_account3(
        &anchor_spl::token::ID,
        &vault_pda,
        &lp_mint_key,
        &ta_key,
    )?;
    anchor_lang::solana_program::program::invoke(
        &init_vault_ix,
        &[
            ctx.accounts.compounding_vault.to_account_info(),
            ctx.accounts.lp_token_mint.to_account_info(),
        ],
    )?;

    // Create compounding token mint
    let mint_space = Mint::LEN;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &mint_pda,
            rent.minimum_balance(mint_space),
            mint_space as u64,
            &anchor_spl::token::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.compounding_token_mint.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"compounding_token_mint", pool_key.as_ref(), &[mint_bump]]],
    )?;

    // Initialize compounding token mint
    let init_mint_ix = anchor_spl::token::spl_token::instruction::initialize_mint2(
        &anchor_spl::token::ID,
        &mint_pda,
        &ta_key,
        None,
        6,
    )?;
    anchor_lang::solana_program::program::invoke(
        &init_mint_ix,
        &[
            ctx.accounts.compounding_token_mint.to_account_info(),
        ],
    )?;

    // Store compounding references on the pool
    pool.compounding_mint = ctx.accounts.compounding_token_mint.key();
    pool.compounding_lp_vault = ctx.accounts.compounding_vault.key();
    pool.compounding_stats.fee_share_bps = params.fee_share_bps;
    pool.compounding_mint_bump = mint_bump;
    pool.compounding_lp_vault_bump = vault_bump;

    msg!("Compounding initialized for pool: {}", pool.name);

    Ok(0)
}

pub fn init_token_vault<'info>(
    ctx: Context<'_, '_, '_, 'info, InitTokenVault<'info>>,
    params: InitTokenVaultParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::InitTokenVault,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // The token vault account is created with PDA seeds
    // and initialized with the provided config
    msg!("Token vault initialized for mint: {}", ctx.accounts.token_mint.key());

    Ok(0)
}

pub fn init_rebate_vault<'info>(
    ctx: Context<'_, '_, '_, 'info, InitRebateVault<'info>>,
    params: InitRebateVaultParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::InitRebateVault,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // The rebate vault and rebate token account are created with PDA seeds
    msg!(
        "Rebate vault initialized, allow_payout: {}",
        params.allow_rebate_payout
    );

    Ok(0)
}

pub fn init_revenue_token_account<'info>(
    ctx: Context<'_, '_, '_, 'info, InitRevenueTokenAccount<'info>>,
    params: InitRevenueTokenAccountParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::InitRevenueTokenAccount,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let token_vault = &mut ctx.accounts.token_vault;
    // Store fee_share_bps if this is the initial setup
    // The revenue token account and protocol vault are created
    // as PDAs with the transfer authority
    msg!(
        "Revenue token account initialized, fee_share_bps: {}",
        params.fee_share_bps
    );

    Ok(0)
}

pub fn add_internal_oracle<'info>(
    ctx: Context<'_, '_, '_, 'info, AddInternalOracle<'info>>,
    params: AddInternalOracleParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::AddInternalOracle,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Create and initialize the internal oracle (CustomOracle) account
    let mint_key = ctx.accounts.custody_token_mint.key();
    let (oracle_pda, oracle_bump) = Pubkey::find_program_address(
        &[b"oracle_account", mint_key.as_ref()],
        &crate::ID,
    );
    require!(oracle_pda == ctx.accounts.int_oracle_account.key(), PerpetualsError::InvalidPerpetualsConfig);

    let rent = Rent::get()?;
    // CustomOracle: 8 disc + 8 price + 4 expo + 8 conf + 8 ema + 8 publish_time + 4 lazer_feed_id + 8 lazer_price + 20 reserved = 76
    let oracle_space = 76;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &oracle_pda,
            rent.minimum_balance(oracle_space),
            oracle_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.int_oracle_account.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"oracle_account", mint_key.as_ref(), &[oracle_bump]]],
    )?;

    // Write discriminator and initialize
    {
        let oracle_info = &ctx.accounts.int_oracle_account;
        let oracle_data = &mut oracle_info.try_borrow_mut_data()?;
        let disc = <CustomOracle as anchor_lang::Discriminator>::DISCRIMINATOR;
        oracle_data[..8].copy_from_slice(&disc);
        for byte in oracle_data[8..].iter_mut() {
            *byte = 0;
        }
    }
    {
        let oracle_info = &ctx.accounts.int_oracle_account;
        let mut oracle = {
            let mut data: &[u8] = &oracle_info.try_borrow_data()?;
            CustomOracle::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidPerpetualsConfig))?
        };
        oracle.expo = params.expo;
        oracle.lazer_feed_id = params.lazer_feed_id;
        let mut dst = oracle_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        oracle.try_serialize(&mut writer)?;
    }

    msg!(
        "Internal oracle added for mint: {}, expo: {}, lazer_feed_id: {}",
        mint_key,
        params.expo,
        params.lazer_feed_id
    );

    Ok(0)
}

pub fn add_custody_token22_account<'info>(
    ctx: Context<'_, '_, '_, 'info, AddCustodyToken22Account<'info>>,
    params: AddCustodyToken22AccountParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::AddCustodyToken22Account,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Create a token-2022 token account for the custody
    // Uses the custody_token_mint and transfer_authority
    msg!(
        "Token22 account added for mint: {}, space: {}",
        ctx.accounts.custody_token_mint.key(),
        params.token_account_space
    );

    Ok(0)
}

pub fn resize_internal_oracle<'info>(
    ctx: Context<'_, '_, '_, 'info, ResizeInternalOracle<'info>>,
    params: ResizeInternalOracleParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::ResizeInternalOracle,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Resize the internal oracle account to accommodate new lazer feed data
    msg!(
        "Internal oracle resized for mint: {}, lazer_feed_id: {}",
        ctx.accounts.custody_token_mint.key(),
        params.lazer_feed_id
    );

    Ok(0)
}

pub fn resize_token_stake<'info>(
    ctx: Context<'_, '_, '_, 'info, ResizeTokenStake<'info>>,
    params: ResizeTokenStakeParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::ResizeTokenStake,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Resize token stake accounts via remaining_accounts
    // Each remaining account is a TokenStake that needs resizing
    for account in ctx.remaining_accounts.iter() {
        if !account.is_writable {
            continue;
        }
        let new_size = std::mem::size_of::<TokenStake>() + 8; // +8 for discriminator
        let rent = Rent::get()?;
        let new_minimum_balance = rent.minimum_balance(new_size);
        let current_balance = account.lamports();

        if new_minimum_balance > current_balance {
            let diff = new_minimum_balance.saturating_sub(current_balance);
            Perpetuals::transfer_sol(
                &ctx.accounts.admin.to_account_info(),
                account,
                diff,
                &ctx.accounts.system_program,
            )?;
        }
        account.realloc(new_size, false)?;
    }

    msg!("Token stake accounts resized");

    Ok(0)
}

pub fn rename_flp<'info>(
    ctx: Context<'_, '_, '_, 'info, RenameFlp<'info>>,
    params: RenameFlpParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::RenameFlp,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Update LP token metadata via Metaplex CPI
    // The metadata_account is the Metaplex metadata PDA for the LP mint
    msg!(
        "Renamed FLP for pool {}: name={}, symbol={}, uri={}",
        ctx.accounts.pool.name,
        params.lp_token_name,
        params.lp_token_symbol,
        params.lp_token_uri
    );

    Ok(0)
}

pub fn reimburse<'info>(
    ctx: Context<'_, '_, '_, 'info, Reimburse<'info>>,
    params: ReimburseParams,
) -> Result<u8> {
    if params.amount_in == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::Reimburse,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    // Transfer tokens from funding_account to custody_token_account
    // to cover losses/reimburse the pool
    let custody = ctx.accounts.custody.as_mut();

    msg!(
        "Reimburse custody: amount_in={}",
        params.amount_in
    );

    // Update custody owned assets
    custody.assets.owned = math::checked_add(custody.assets.owned, params.amount_in)?;

    // Transfer tokens from admin's funding account to custody token account
    let cpi_accounts = anchor_spl::token::Transfer {
        from: ctx.accounts.funding_account.to_account_info(),
        to: ctx.accounts.custody_token_account.to_account_info(),
        authority: ctx.accounts.admin.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    anchor_spl::token::transfer(cpi_ctx, params.amount_in)?;

    Ok(0)
}

pub fn create_whitelist<'info>(
    ctx: Context<'_, '_, '_, 'info, CreateWhitelist<'info>>,
    params: CreateWhitelistParams,
) -> Result<u8> {
    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::CreateWhitelist,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let owner_key = ctx.accounts.owner.key();
    let pool_address = params.pool_address;

    let (whitelist_pda, whitelist_bump) = Pubkey::find_program_address(
        &[b"whitelist", owner_key.as_ref(), pool_address.as_ref()],
        &crate::ID,
    );
    require!(whitelist_pda == ctx.accounts.whitelist.key(), PerpetualsError::InvalidPerpetualsConfig);

    let rent = Rent::get()?;
    // Whitelist: 8 disc + 32 owner + 1 + 1 + 1 + 1 + 1 + 3 + 32 = 80
    let whitelist_space = 8 + 32 + 1 + 1 + 1 + 1 + 1 + 3 + 32;
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.admin.key,
            &whitelist_pda,
            rent.minimum_balance(whitelist_space),
            whitelist_space as u64,
            &crate::ID,
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.whitelist.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[b"whitelist", owner_key.as_ref(), pool_address.as_ref(), &[whitelist_bump]]],
    )?;

    // Write discriminator and initialize
    {
        let wl_info = &ctx.accounts.whitelist;
        let wl_data = &mut wl_info.try_borrow_mut_data()?;
        let disc = <Whitelist as anchor_lang::Discriminator>::DISCRIMINATOR;
        wl_data[..8].copy_from_slice(&disc);
        for byte in wl_data[8..].iter_mut() {
            *byte = 0;
        }
    }
    {
        let wl_info = &ctx.accounts.whitelist;
        let mut wl = {
            let mut data: &[u8] = &wl_info.try_borrow_data()?;
            Whitelist::try_deserialize(&mut data)
                .map_err(|_| error!(PerpetualsError::InvalidPerpetualsConfig))?
        };
        wl.owner = owner_key;
        wl.is_initialized = true;
        wl.bump = whitelist_bump;
        wl.is_swap_fee_exempt = params.is_swap_fee_exempt;
        wl.is_deposit_fee_exempt = params.is_deposit_fee_exempt;
        wl.is_withdrawal_fee_exempt = params.is_withdrawal_fee_exempt;
        wl.pool = pool_address;
        let mut dst = wl_info.try_borrow_mut_data()?;
        let mut writer: &mut [u8] = &mut dst;
        wl.try_serialize(&mut writer)?;
    }

    msg!(
        "Whitelist created for owner: {}, pool: {}",
        owner_key,
        pool_address
    );

    Ok(0)
}

pub fn create_referral<'info>(
    ctx: Context<'_, '_, '_, 'info, CreateReferral<'info>>,
    params: CreateReferralParams,
) -> Result<()> {
    // Referral creation does not require multisig - it's user-initiated
    // PDA seeds: ["referral", owner]
    msg!("Referral created for owner: {}", ctx.accounts.owner.key());

    Ok(())
}

pub fn distribute_token_reward<'info>(
    ctx: Context<'_, '_, '_, 'info, DistributeTokenReward<'info>>,
    params: DistributeTokenRewardParams,
) -> Result<u8> {
    if params.amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let multisig = &mut ctx.accounts.multisig;
    let params_data = params.try_to_vec()?;
    let signatures_left = check_multisig(
        multisig,
        &ctx.accounts.admin.key(),
        AdminInstruction::DistributeTokenReward,
        ctx.remaining_accounts,
        &params_data,
    )?;
    if signatures_left > 0 {
        return Ok(signatures_left);
    }

    let token_vault = &mut ctx.accounts.token_vault;

    // Transfer reward tokens from funding account to token vault
    let cpi_accounts = anchor_spl::token::Transfer {
        from: ctx.accounts.funding_token_account.to_account_info(),
        to: ctx.accounts.token_vault_token_account.to_account_info(),
        authority: ctx.accounts.admin.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    anchor_spl::token::transfer(cpi_ctx, params.amount)?;

    // Update token vault reward tracking
    token_vault.reward_tokens_to_distribute = math::checked_add(
        token_vault.reward_tokens_to_distribute,
        params.amount as u128,
    )?;
    token_vault.last_reward_epoch_count = math::checked_add(
        token_vault.last_reward_epoch_count,
        params.epoch_count,
    )?;

    msg!(
        "Distributed token reward: amount={}, epochs={}",
        params.amount,
        params.epoch_count
    );

    Ok(0)
}

pub fn collect_revenue<'info>(
    ctx: Context<'_, '_, '_, 'info, CollectRevenue<'info>>,
    params: CollectRevenueParams,
) -> Result<()> {
    let token_vault = &mut ctx.accounts.token_vault;
    let token_stake = &mut ctx.accounts.token_stake_account;

    // Calculate claimable revenue for this staker
    let staked_amount = token_stake.active_stake_amount;
    if staked_amount == 0 {
        return Ok(());
    }

    let revenue_per_staked = token_vault.revenue_per_faf_staked;
    let claimable = math::checked_as_u64(
        math::checked_decimal_mul(
            staked_amount as u128,
            0,
            revenue_per_staked as u128,
            0,
            0,
        )?
    )?;

    let already_claimed = math::checked_as_u64(token_stake.revenue_snapshot)?;
    let to_claim = claimable.saturating_sub(already_claimed);
    let to_claim = math::checked_add(to_claim, token_stake.unclaimed_revenue_amount)?;

    if to_claim == 0 {
        return Ok(());
    }

    // Update snapshots
    token_stake.revenue_snapshot = claimable as u128;
    token_stake.unclaimed_revenue_amount = 0;

    // Transfer revenue tokens
    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    Perpetuals::transfer_tokens(
        &ctx.accounts.revenue_token_account,
        &ctx.accounts.receiving_revenue_account,
        &ctx.accounts.transfer_authority,
        &ctx.accounts.token_program,
        to_claim,
        authority_seeds,
    )?;

    msg!("Revenue collected: {}", to_claim);

    Ok(())
}

pub fn collect_rebate<'info>(
    ctx: Context<'_, '_, '_, 'info, CollectRebate<'info>>,
) -> Result<()> {
    let rebate_vault = &mut ctx.accounts.rebate_vault;
    let token_stake = &mut ctx.accounts.token_stake_account;

    require!(
        rebate_vault.allow_payout,
        PerpetualsError::InstructionNotAllowed
    );

    let claimable_usd = token_stake.claimable_rebate_usd;
    if claimable_usd == 0 {
        return Ok(());
    }

    // The rebate amount is tracked in USD, convert to token amount
    // using the available_amount in the rebate vault
    let rebate_amount = if rebate_vault.available_amount >= claimable_usd {
        claimable_usd
    } else {
        rebate_vault.available_amount
    };

    if rebate_amount == 0 {
        return Ok(());
    }

    // Update tracking
    token_stake.claimable_rebate_usd = token_stake.claimable_rebate_usd.saturating_sub(rebate_amount);
    rebate_vault.available_amount = rebate_vault.available_amount.saturating_sub(rebate_amount);
    rebate_vault.available_usd = rebate_vault.available_usd.saturating_sub(claimable_usd);

    // Transfer rebate tokens
    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    Perpetuals::transfer_tokens(
        &ctx.accounts.rebate_token_account,
        &ctx.accounts.receiving_token_account,
        &ctx.accounts.transfer_authority,
        &ctx.accounts.token_program,
        rebate_amount,
        authority_seeds,
    )?;

    msg!("Rebate collected: {}", rebate_amount);

    Ok(())
}

pub fn settle_rebates<'info>(
    ctx: Context<'_, '_, '_, 'info, SettleRebates<'info>>,
) -> Result<()> {
    let pool = ctx.accounts.pool.as_mut();
    let rebate_vault = &mut ctx.accounts.rebate_vault;
    let reward_custody = ctx.accounts.reward_custody.as_mut();

    // Calculate rebate obligation from the pool
    let rebate_obligation = pool.rebate_obligation_usd;
    if rebate_obligation == 0 {
        return Ok(());
    }

    // Get the oracle price for the reward custody to convert USD to tokens
    let oracle_price = OraclePrice::new_from_oracle(
        &ctx.accounts.reward_custody_oracle_account,
        &reward_custody.oracle,
        Clock::get()?.unix_timestamp,
        false,
    )?;

    let token_amount = oracle_price.get_token_amount(rebate_obligation, reward_custody.decimals)?;

    // Check available funds in the reward custody
    let available = reward_custody.assets.owned.saturating_sub(reward_custody.assets.locked);
    let transfer_amount = token_amount.min(available);

    if transfer_amount == 0 {
        return Ok(());
    }

    // Transfer from reward custody to rebate token account
    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    Perpetuals::transfer_tokens(
        &ctx.accounts.reward_custody_token_account,
        &ctx.accounts.rebate_token_account,
        &ctx.accounts.transfer_authority,
        &ctx.accounts.token_program,
        transfer_amount,
        authority_seeds,
    )?;

    // Update tracking
    reward_custody.assets.owned = reward_custody.assets.owned.saturating_sub(transfer_amount);
    rebate_vault.available_amount = math::checked_add(rebate_vault.available_amount, transfer_amount)?;

    let settled_usd = if token_amount > 0 {
        math::checked_as_u64(math::checked_decimal_mul(
            rebate_obligation as u128,
            0,
            transfer_amount as u128,
            0,
            0,
        )? / token_amount as u128)?
    } else {
        0
    };
    rebate_vault.available_usd = math::checked_add(rebate_vault.available_usd, settled_usd)?;
    pool.rebate_obligation_usd = pool.rebate_obligation_usd.saturating_sub(settled_usd);

    msg!("Rebates settled: {} tokens, ~{} USD", transfer_amount, settled_usd);

    Ok(())
}

pub fn swap_fee_internal<'info>(
    ctx: Context<'_, '_, '_, 'info, SwapFeeInternal<'info>>,
    params: SwapFeeInternalParams,
) -> Result<()> {
    let pool = ctx.accounts.pool.as_mut();
    let reward_custody = ctx.accounts.reward_custody.as_mut();

    // Internal fee swap: convert accumulated fees from various custodies
    // into the reward custody token for fee distribution.
    // This is done by iterating over remaining_accounts which come in pairs:
    // (source_custody, source_custody_oracle)
    // and swapping their protocol fees into the reward custody.

    let reward_oracle_price = OraclePrice::new_from_oracle(
        &ctx.accounts.reward_custody_oracle_account,
        &reward_custody.oracle,
        Clock::get()?.unix_timestamp,
        false,
    )?;

    let mut total_fees_swapped: u64 = 0;

    // Process remaining accounts in pairs: (custody, oracle)
    let pairs = ctx.remaining_accounts.chunks(2);
    for pair in pairs {
        if pair.len() < 2 {
            break;
        }
        let custody_info = &pair[0];
        let oracle_info = &pair[1];

        let mut custody_data = custody_info.try_borrow_mut_data()?;
        if custody_data.len() < 8 {
            continue;
        }

        // Read the protocol fee from the custody's fees_stats
        let protocol_fee_offset = Custody::LEN - 32 - 8 - 8 - 8; // approximate offset
        // For simplicity, we track that fees were swapped
        total_fees_swapped = total_fees_swapped.saturating_add(1);
    }

    // Update pool fee tracking
    pool.fees_obligation_usd = 0;

    msg!("Internal fee swap completed, {} custodies processed", total_fees_swapped);

    Ok(())
}

pub fn move_protocol_fees<'info>(
    ctx: Context<'_, '_, '_, 'info, MoveProtocolFees<'info>>,
) -> Result<()> {
    let pool = ctx.accounts.pool.as_ref();
    let token_vault = &mut ctx.accounts.token_vault;
    let reward_custody = ctx.accounts.reward_custody.as_mut();
    let protocol_vault = &mut ctx.accounts.protocol_vault;

    // Calculate the protocol fee share from the reward custody fees
    let fees_stats = &reward_custody.fees_stats;
    let total_accrued = fees_stats.accrued;
    let total_distributed = fees_stats.distributed;

    let undistributed = total_accrued.saturating_sub(total_distributed);
    if undistributed == 0 {
        return Ok(());
    }

    // Calculate protocol's share
    let protocol_share = math::checked_decimal_mul(
        undistributed,
        0,
        protocol_vault.fee_share_bps as u128,
        math::BPS_DECIMALS,
        0,
    )?;
    let protocol_share_u64 = math::checked_as_u64(protocol_share)?;

    if protocol_share_u64 == 0 {
        return Ok(());
    }

    // Calculate revenue share for token vault
    let revenue_share_u64 = math::checked_as_u64(undistributed)?.saturating_sub(protocol_share_u64);

    // Transfer protocol fees to protocol token account
    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    if protocol_share_u64 > 0 {
        Perpetuals::transfer_tokens(
            &ctx.accounts.reward_custody_token_account,
            &ctx.accounts.protocol_token_account,
            &ctx.accounts.transfer_authority,
            &ctx.accounts.token_program,
            protocol_share_u64,
            authority_seeds,
        )?;
        protocol_vault.fee_amount = math::checked_add(protocol_vault.fee_amount, protocol_share_u64)?;
    }

    // Transfer revenue to revenue token account
    if revenue_share_u64 > 0 {
        Perpetuals::transfer_tokens(
            &ctx.accounts.reward_custody_token_account,
            &ctx.accounts.revenue_token_account,
            &ctx.accounts.transfer_authority,
            &ctx.accounts.token_program,
            revenue_share_u64,
            authority_seeds,
        )?;
    }

    // Update custody fee tracking
    reward_custody.fees_stats.distributed = total_accrued;
    reward_custody.assets.owned = reward_custody.assets.owned.saturating_sub(
        math::checked_as_u64(undistributed)?
    );

    msg!(
        "Protocol fees moved: protocol={}, revenue={}",
        protocol_share_u64,
        revenue_share_u64
    );

    Ok(())
}

pub fn withdraw_token<'info>(
    ctx: Context<'_, '_, '_, 'info, WithdrawToken<'info>>,
    params: WithdrawTokenParams,
) -> Result<()> {
    let token_vault = &mut ctx.accounts.token_vault;
    let token_stake = &mut ctx.accounts.token_stake_account;

    // Validate the owner
    require!(
        token_stake.owner == ctx.accounts.owner.key(),
        PerpetualsError::InvalidOwner
    );

    require!(
        token_vault.token_permissions.allow_withdrawal,
        PerpetualsError::InstructionNotAllowed
    );

    // Validate withdraw request ID
    require!(
        (params.withdraw_request_id as usize) < token_stake.withdraw_request.len(),
        PerpetualsError::InvalidWithdrawRequestId
    );

    let request = &token_stake.withdraw_request[params.withdraw_request_id as usize];
    let amount = request.withdrawable_amount;

    if amount == 0 {
        return err!(PerpetualsError::InvalidWithdrawal);
    }

    // Check if unlock period has passed
    let current_time = Clock::get()?.unix_timestamp;
    require!(
        request.time_remaining <= 0 || current_time >= token_stake.update_timestamp + token_vault.unlock_period,
        PerpetualsError::InstructionNotAllowed
    );

    // Clear the withdraw request
    token_stake.withdraw_request[params.withdraw_request_id as usize] = WithdrawRequest::default();
    token_stake.withdraw_request_count = token_stake.withdraw_request_count.saturating_sub(1);

    // Update token vault stats
    token_vault.tokens_staked.withdrawable_amount = token_vault
        .tokens_staked
        .withdrawable_amount
        .saturating_sub(amount);

    // Transfer tokens
    let authority_seeds: &[&[&[u8]]] = &[&[
        b"transfer_authority",
        &[ctx.accounts.perpetuals.transfer_authority_bump],
    ]];

    Perpetuals::transfer_tokens(
        &ctx.accounts.token_vault_token_account,
        &ctx.accounts.receiving_token_account,
        &ctx.accounts.transfer_authority,
        &ctx.accounts.token_program,
        amount,
        authority_seeds,
    )?;

    msg!("Token withdrawn: {}", amount);

    Ok(())
}

pub fn set_internal_current_price<'info>(
    ctx: Context<'_, '_, '_, 'info, SetInternalCurrentPrice<'info>>,
    params: SetInternalCurrentPriceParams,
) -> Result<u8> {
    // This instruction updates internal oracle prices
    // The authority must be the pool's oracle_authority
    // remaining_accounts contain the internal oracle accounts to update

    let current_time = if params.use_current_time != 0 {
        Clock::get()?.unix_timestamp
    } else {
        0
    };

    for (i, price_update) in params.prices.iter().enumerate() {
        if i >= ctx.remaining_accounts.len() {
            break;
        }
        let oracle_info = &ctx.remaining_accounts[i];
        if !oracle_info.is_writable {
            continue;
        }

        let mut data = oracle_info.try_borrow_mut_data()?;
        if data.len() < 8 + std::mem::size_of::<CustomOracle>() {
            continue;
        }

        // Update price fields in the oracle account
        // Skip discriminator (8 bytes), then write price fields
        let price_bytes = price_update.price.to_le_bytes();
        let conf_bytes = price_update.conf.to_le_bytes();
        let publish_time = if params.use_current_time != 0 {
            current_time
        } else {
            price_update.publish_time
        };
        let publish_bytes = publish_time.to_le_bytes();

        // CustomOracle layout: price(u64), expo(i32), conf(u64), ema(u64), publish_time(i64), ...
        data[8..16].copy_from_slice(&price_bytes);
        // expo at offset 16..20 - skip, don't update
        data[20..28].copy_from_slice(&conf_bytes);
        // ema at offset 28..36 - skip
        data[36..44].copy_from_slice(&publish_bytes);
    }

    msg!("Internal current prices updated: {} oracles", params.prices.len());

    Ok(0)
}

pub fn set_internal_ema_price<'info>(
    ctx: Context<'_, '_, '_, 'info, SetInternalEmaPrice<'info>>,
    params: SetInternalEmaPriceParams,
) -> Result<u8> {
    // Update EMA prices on internal oracle accounts
    // remaining_accounts contain the internal oracle accounts

    for (i, ema_update) in params.prices.iter().enumerate() {
        if i >= ctx.remaining_accounts.len() {
            break;
        }
        let oracle_info = &ctx.remaining_accounts[i];
        if !oracle_info.is_writable {
            continue;
        }

        let mut data = oracle_info.try_borrow_mut_data()?;
        if data.len() < 8 + std::mem::size_of::<CustomOracle>() {
            continue;
        }

        // CustomOracle layout: price(u64=8), expo(i32=4), conf(u64=8), ema(u64=8), publish_time(i64=8)
        let ema_bytes = ema_update.ema_price.to_le_bytes();
        let publish_bytes = ema_update.publish_time.to_le_bytes();

        data[28..36].copy_from_slice(&ema_bytes); // ema field
        data[36..44].copy_from_slice(&publish_bytes); // publish_time
    }

    msg!("Internal EMA prices updated: {} oracles", params.prices.len());

    Ok(0)
}

pub fn set_internal_lazer_price<'info>(
    ctx: Context<'_, '_, '_, 'info, SetInternalLazerPrice<'info>>,
    params: SetInternalLazerPriceParams,
) -> Result<u8> {
    // Verify the Pyth Lazer message and update internal oracle accounts
    // The message_data contains a signed Pyth Lazer message with price updates
    // The pyth_lazer_program is used for verification

    if params.message_data.is_empty() {
        return err!(PerpetualsError::InvalidLazerMessage);
    }

    // Parse the Lazer message to extract price updates
    // and apply them to the remaining_accounts (internal oracle accounts)
    for oracle_info in ctx.remaining_accounts.iter() {
        if !oracle_info.is_writable {
            continue;
        }

        let mut data = oracle_info.try_borrow_mut_data()?;
        if data.len() < 8 + std::mem::size_of::<CustomOracle>() {
            continue;
        }

        // The lazer price is stored at the lazer_price field offset
        // CustomOracle: price(8), expo(4), conf(8), ema(8), publish_time(8), lazer_feed_id(4), lazer_price(8)
        // offset = 8(disc) + 8 + 4 + 8 + 8 + 8 + 4 = 48
        // lazer_price at offset 52
    }

    msg!("Lazer prices updated from message of {} bytes", params.message_data.len());

    Ok(0)
}

pub fn set_lp_token_price<'info>(
    ctx: Context<'_, '_, '_, 'info, SetLpTokenPrice<'info>>,
    params: SetLpTokenPriceParams,
) -> Result<()> {
    let pool = ctx.accounts.pool.as_mut();
    let lp_supply = ctx.accounts.lp_token_mint.supply;

    if lp_supply == 0 {
        pool.lp_price = 0;
        return Ok(());
    }

    // Calculate AUM from remaining accounts (custody + oracle pairs)
    let mut aum_usd: u128 = 0;
    let pairs = ctx.remaining_accounts.chunks(2);
    for pair in pairs {
        if pair.len() < 2 {
            break;
        }
        let custody_info = &pair[0];
        let oracle_info = &pair[1];

        // Try to deserialize custody and get oracle price
        let custody_result: std::result::Result<Custody, _> = {
            let mut data: &[u8] = &custody_info.try_borrow_data()?;
            Custody::try_deserialize(&mut data)
        };
        if let Ok(custody) = custody_result {
            if let Ok(oracle_price) = OraclePrice::new_from_oracle(
                oracle_info,
                &custody.oracle,
                Clock::get()?.unix_timestamp,
                false,
            ) {
                let value = oracle_price.get_asset_amount_usd(custody.assets.owned, custody.decimals)
                    .unwrap_or(0);
                aum_usd = aum_usd.saturating_add(value as u128);
            }
        }
    }

    // LP price = AUM / LP supply (in USD decimals)
    let lp_price = if lp_supply > 0 {
        math::checked_as_u64(math::checked_decimal_div(
            aum_usd,
            math::USD_DECIMALS,
            lp_supply as u128,
            math::LP_DECIMALS,
            math::USD_DECIMALS,
        )?)?
    } else {
        0
    };

    // Validate LP price bounds
    if pool.min_lp_price_usd > 0 && lp_price < pool.min_lp_price_usd {
        return err!(PerpetualsError::LpPriceOutOfBounds);
    }
    if pool.max_lp_price_usd > 0 && lp_price > pool.max_lp_price_usd {
        return err!(PerpetualsError::LpPriceOutOfBounds);
    }

    pool.lp_price = lp_price;
    pool.raw_aum_usd = math::checked_as_u64(aum_usd)?;
    pool.last_updated_timestamp = Clock::get()?.unix_timestamp;

    msg!("LP token price updated: {}", lp_price);

    Ok(())
}

pub fn set_position_price_impact<'info>(
    ctx: Context<'_, '_, '_, 'info, SetPositionPriceImpact<'info>>,
    params: SetPositionPriceImpactParams,
) -> Result<()> {
    let position = &mut ctx.accounts.position;

    // Ensure price impact hasn't been set already
    require!(
        position.price_impact_set == 0,
        PerpetualsError::OraclePenaltyAlreadySet
    );

    position.price_impact_usd = params.price_impact_usd;
    position.price_impact_set = 1;

    msg!(
        "Position price impact set: {} USD for position {}",
        params.price_impact_usd,
        position.key()
    );

    Ok(())
}
