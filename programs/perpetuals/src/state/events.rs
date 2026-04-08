use anchor_lang::prelude::*;
use super::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCollateralLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub collateral_amount: u64,
    pub collateral_price_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCollateralLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_amount: u64,
    pub delta_collateral_usd: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCollateralLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub collateral_amount: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCollateralLogV3 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_amount: u64,
    pub final_collateral_amount: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCompoundingLiquidityLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_uid: u64,
    pub amount_in: u64,
    pub compounding_amount_out: u64,
    pub fee_amount: u64,
    pub reward_per_lp_staked: u64,
    pub compounding_price_usd: u64,
    pub token_in_price: u64,
    pub token_in_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddLiquidityAndStakeLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_uid: u64,
    pub amount_in: u64,
    pub lp_amount_out: u64,
    pub fee_amount: u64,
    pub lp_price_usd: u64,
    pub token_in_price: u64,
    pub token_in_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddLiquidityLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_uid: u64,
    pub amount_in: u64,
    pub lp_amount_out: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddLiquidityLogV2 {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_uid: u64,
    pub amount_in: u64,
    pub lp_amount_out: u64,
    pub fee_amount: u64,
    pub lp_price_usd: u64,
    pub token_in_price: u64,
    pub token_in_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct BurnAndClaimLog {
    pub owner: Pubkey,
    pub nft_mint: Pubkey,
    pub claim_amount: u64,
    pub current_timestamp: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct BurnAndStakeLog {
    pub owner: Pubkey,
    pub nft_mint: Pubkey,
    pub token_stake: Pubkey,
    pub stake_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CancelLimitOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub reserve_price: u64,
    pub reserve_price_exponent: i32,
    pub reserve_amount: u64,
    pub reserve_usd: u64,
    pub stop_loss_price: u64,
    pub stop_loss_price_exponent: i32,
    pub take_profit_price: u64,
    pub take_profit_price_exponent: i32,
    pub receive_custody_uid: u8,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CancelTriggerOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_amount: u64,
    pub receive_custody_uid: u8,
    pub is_stop_loss: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CancelUnstakeTokenRequestLog {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CancelUnstakeTokenRequestLogV2 {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
    pub level_eligible_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CloseAndSwapLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub exit_fee_amount: u64,
    pub receive_custody_uid: u64,
    pub receive_amount: u64,
    pub swap_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CloseAndSwapLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub exit_fee_usd: u64,
    pub output_custody_uid: u8,
    pub output_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub price_impact_usd: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ClosePositionLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price_usd: u64,
    pub size_amount: u64,
    pub size_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ClosePositionLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub exit_fee_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub price_impact_usd: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ClosePositionLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ClosePositionLogV3 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub exit_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectRebateLog {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub rebate_amount: u64,
    pub rebate_usd: u64,
    pub padding: [u64; 2],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectRevenueLog {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub revenue_amount: u64,
    pub last_epoch_count: u32,
    pub padding: [u64; 2],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectRevenueLogV2 {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub revenue_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub active_stake_amount: u64,
    pub level_eligible_amount: u64,
    pub last_epoch_count: u32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectStakeRewardLog {
    pub owner: Pubkey,
    pub pool_name: String,
    pub reward_amount: u64,
    pub reward_mint: Pubkey,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectStakeRewardLogV2 {
    pub owner: Pubkey,
    pub pool_name: String,
    pub reward_amount: u64,
    pub reward_mint: Pubkey,
    pub reward_share: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectTokenRewardLog {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub amount: u64,
    pub last_epoch_count: u32,
    pub padding: [u64; 2],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CompoundingFeesLog {
    pub pool_name: String,
    pub reward_amount: u64,
    pub reward_lp_amount: u64,
    pub reward_per_lp_staked: u64,
    pub lp_price_usd: u64,
    pub compounding_price_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DecreaseSizeLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price_usd: u64,
    pub size_delta: u64,
    pub size_delta_usd: u64,
    pub settled_returns: u64,
    pub delta_profit_usd: u64,
    pub delta_loss_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DecreaseSizeLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub exit_fee_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub price_impact_usd: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DecreaseSizeLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_delta: u64,
    pub size_delta_usd: u64,
    pub settled_returns: u64,
    pub delta_profit_usd: u64,
    pub delta_loss_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DecreaseSizeLogV3 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_amount: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub exit_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DepositStakeLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub lp_tokens: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DepositTokenStakeLog {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub deposit_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DepositTokenStakeLogV2 {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub deposit_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
    pub level_eligible_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DistributeTokenRewardLog {
    pub amount: u64,
    pub epoch_count: u32,
    pub padding: [u64; 2],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct EditLimitOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub reserve_price: u64,
    pub reserve_price_exponent: i32,
    pub reserve_amount: u64,
    pub reserve_usd: u64,
    pub stop_loss_price: u64,
    pub stop_loss_price_exponent: i32,
    pub take_profit_price: u64,
    pub take_profit_price_exponent: i32,
    pub receive_custody_uid: u8,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct EditTriggerOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub receive_custody_uid: u8,
    pub is_stop_loss: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitOrderLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_amount: u64,
    pub delta_collateral_usd: u64,
    pub final_collateral_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub entry_fee_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitOrderLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
    pub entry_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub fee_rebate_usd_amount: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitWithSwapLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
    pub reserve_custody_uid: u64,
    pub reserve_amount: u64,
    pub swap_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitWithSwapLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub reserve_custody_uid: u8,
    pub reserve_price: u64,
    pub reserve_price_exponent: i32,
    pub reserve_amount: u64,
    pub delta_collateral_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub entry_fee_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitWithSwapLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
    pub entry_fee_amount: u64,
    pub reserve_custody_uid: u64,
    pub reserve_amount: u64,
    pub swap_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub fee_rebate_amount: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteTriggerOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub exit_fee_amount: u64,
    pub is_stop_loss: bool,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub trigger_price: u64,
    pub trigger_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteTriggerOrderLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub exit_fee_usd: u64,
    pub out_amount: u64,
    pub is_stop_loss: bool,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub trigger_price: u64,
    pub trigger_price_exponent: i32,
    pub price_impact_usd: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteTriggerWithSwapLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub exit_fee_amount: u64,
    pub is_stop_loss: bool,
    pub receive_custody_uid: u64,
    pub receive_amount: u64,
    pub swap_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub trigger_price: u64,
    pub trigger_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteTriggerWithSwapLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub exit_fee_usd: u64,
    pub out_custody_uid: u8,
    pub out_amount: u64,
    pub is_stop_loss: bool,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub trigger_price: u64,
    pub trigger_price_exponent: i32,
    pub price_impact_usd: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ForceSettleOrderLog {
    pub admin: Pubkey,
    pub owner: Pubkey,
    pub market: Pubkey,
    pub order_id: u8,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub size_amount: u64,
    pub reserve_amount: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ForceSettlePositionLog {
    pub admin: Pubkey,
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub price_impact_usd: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ForceSettleTriggerOrderLog {
    pub admin: Pubkey,
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trigger_orders_cancelled: u8,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct IncreaseSizeLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price_usd: u64,
    pub size_amount: u64,
    pub size_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct IncreaseSizeLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub final_collateral_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub entry_fee_usd: u64,
    pub is_degen: bool,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct IncreaseSizeLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct IncreaseSizeLogV3 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub final_collateral_amount: u64,
    pub final_collateral_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct IncreaseSizeLogV4 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub delta_size_amount: u64,
    pub delta_size_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub final_collateral_amount: u64,
    pub final_collateral_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub entry_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub is_degen: bool,
    pub padding: [u8; 31],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct LiquidateLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price_usd: u64,
    pub size_usd: u64,
    pub size_amount: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct LiquidateLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_usd: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_usd: u64,
    pub penalty_usd: u64,
    pub exit_fee_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct LiquidateLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_usd: u64,
    pub size_amount: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct LiquidateLogV3 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub duration: i64,
    pub exit_price: u64,
    pub exit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub exit_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigrateFlpLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub amount: u64,
    pub lp_amount_out: u64,
    pub reward_lp_amount: u64,
    pub reward_per_lp_staked: u64,
    pub lp_price_usd: u64,
    pub compounding_price_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigrateMarketPositionLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub position: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigratePositionLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub position: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigrateStakeLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub amount: u64,
    pub compounding_amount_out: u64,
    pub pool_lp_amount: u64,
    pub reward_per_lp_staked: u64,
    pub lp_price_usd: u64,
    pub compounding_price_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MoveProtocolFeesLog {
    pub pool_name: String,
    pub revenue_amount: u64,
    pub protocol_fee: u64,
    pub revenue_fee_share: u64,
    pub padding: [u64; 2],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OpenPositionLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price_usd: u64,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OpenPositionLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub input_amount: u64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub entry_fee_usd: u64,
    pub is_degen: bool,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OpenPositionLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OpenPositionLogV3 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OpenPositionLogV4 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub entry_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub is_degen: bool,
    pub padding: [u8; 31],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PlaceLimitOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub limit_price: u64,
    pub limit_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub reserve_price: u64,
    pub reserve_price_exponent: i32,
    pub reserve_amount: u64,
    pub reserve_usd: u64,
    pub stop_loss_price: u64,
    pub stop_loss_price_exponent: i32,
    pub take_profit_price: u64,
    pub take_profit_price_exponent: i32,
    pub receive_custody_uid: u8,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PlaceTriggerOrderLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub price: u64,
    pub price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub receive_custody_uid: u8,
    pub is_stop_loss: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ReferralRebateLog {
    pub token_stake: Pubkey,
    pub owner: Pubkey,
    pub rebate_usd: u64,
    pub volume_usd: u64,
    pub voltage_points_type: u8,
    pub blocked_rebate_usd: u64,
    pub padding: [u64; 3],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshStakeLog {
    pub pool_name: String,
    pub reward_per_lp_staked: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshStakeUserLog {
    pub owner: Pubkey,
    pub pool_name: String,
    pub reward_amount: u64,
    pub reward_mint: Pubkey,
    pub reward_share: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshTokenStakeLog {
    pub revenue_per_faf_staked: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshTokenStakeUserLog {
    pub owner: Pubkey,
    pub revenue_amount: u64,
    pub newly_unlocked_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshTokenStakeUserLogV2 {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub revenue_amount: u64,
    pub newly_unlocked_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
    pub level_eligible_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralAndSwapLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_amount: u64,
    pub final_collateral_amount: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub receive_custody_uid: u64,
    pub receive_amount: u64,
    pub swap_fee_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralAndSwapLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_usd: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub receive_custody_uid: u8,
    pub receive_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub collateral_amount: u64,
    pub collateral_price_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_usd: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub receive_amount: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralLogV2 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub collateral_amount: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralLogV3 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_amount: u64,
    pub final_collateral_amount: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCompoundingLiquidityLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_uid: u64,
    pub compounding_amount_in: u64,
    pub amount_out: u64,
    pub fee_amount: u64,
    pub reward_per_lp_staked: u64,
    pub compounding_price_usd: u64,
    pub token_out_price: u64,
    pub token_out_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveLiquidityLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_uid: u64,
    pub lp_amount_in: u64,
    pub amount_out: u64,
    pub fee_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveLiquidityLogV2 {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_uid: u64,
    pub lp_amount_in: u64,
    pub amount_out: u64,
    pub fee_amount: u64,
    pub lp_price_usd: u64,
    pub token_out_price: u64,
    pub token_out_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetPositionPriceImpactLog {
    pub position: Pubkey,
    pub market: Pubkey,
    pub price_impact_usd: u64,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetTokenRewardLog {
    pub token_stake: Pubkey,
    pub amount: u64,
    pub epoch_count: u32,
    pub padding: [u64; 2],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SettleRebatesLog {
    pub pool_name: String,
    pub rebate_usd: u64,
    pub rebate_amount: u64,
    pub padding: [u64; 2],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAndAddCollateralLog {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub receiving_custody_uid: u64,
    pub receive_amount: u64,
    pub swap_fee_amount: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub delta_collateral_amount: u64,
    pub final_collateral_amount: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAndAddCollateralLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub input_custody_uid: u8,
    pub input_price: u64,
    pub input_price_exponent: i32,
    pub delta_input_amount: u64,
    pub delta_collateral_usd: u64,
    pub final_collateral_usd: u64,
    pub final_size_amount: u64,
    pub final_size_usd: u64,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAndOpenLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub receiving_custody_uid: u64,
    pub collateral_custody_uid: u64,
    pub target_custody_uid: u64,
    pub amount_in: u64,
    pub swap_amount_out: u64,
    pub swap_fee_amount: u64,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub position_fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub receiving_oracle_account_time: i64,
    pub receiving_oracle_account_type: u8,
    pub receiving_oracle_account_price: u64,
    pub receiving_oracle_account_price_exponent: i32,
    pub collateral_oracle_account_time: i64,
    pub collateral_oracle_account_type: u8,
    pub collateral_oracle_account_price: u64,
    pub collateral_oracle_account_price_exponent: i32,
    pub target_oracle_account_time: i64,
    pub target_oracle_account_type: u8,
    pub target_oracle_account_price: u64,
    pub target_oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAndOpenLogUSDv1 {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub trade_id: i64,
    pub input_custody_uid: u8,
    pub input_price: u64,
    pub input_price_exponent: i32,
    pub input_amount: u64,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_usd: u64,
    pub fee_usd: u64,
    pub rebate_usd: u64,
    pub discount_usd: u64,
    pub entry_fee_usd: u64,
    pub is_degen: bool,
    pub oracle_account_time: i64,
    pub oracle_account_type: u8,
    pub oracle_account_price: u64,
    pub oracle_account_price_exponent: i32,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAndOpenLogV2 {
    pub pool_name: String,
    pub owner: Pubkey,
    pub receiving_custody_uid: u64,
    pub collateral_custody_uid: u64,
    pub target_custody_uid: u64,
    pub amount_in: u64,
    pub swap_amount_out: u64,
    pub swap_fee_amount: u64,
    pub market: Pubkey,
    pub entry_price: u64,
    pub entry_price_exponent: i32,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_price: u64,
    pub collateral_price_exponent: i32,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub position_fee_amount: u64,
    pub fee_rebate_amount: u64,
    pub entry_fee_amount: u64,
    pub receiving_oracle_account_time: i64,
    pub receiving_oracle_account_type: u8,
    pub receiving_oracle_account_price: u64,
    pub receiving_oracle_account_price_exponent: i32,
    pub collateral_oracle_account_time: i64,
    pub collateral_oracle_account_type: u8,
    pub collateral_oracle_account_price: u64,
    pub collateral_oracle_account_price_exponent: i32,
    pub target_oracle_account_time: i64,
    pub target_oracle_account_type: u8,
    pub target_oracle_account_price: u64,
    pub target_oracle_account_price_exponent: i32,
    pub is_degen: bool,
    pub padding: [u8; 31],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapFeeInternalLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_in_uid: u64,
    pub custody_out_uid: u64,
    pub swap_amount: u64,
    pub reward_custody_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapFeeInternalLogV2 {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_in_uid: u64,
    pub custody_out_uid: u64,
    pub swap_amount: u64,
    pub reward_custody_amount: u64,
    pub in_oracle_account_time: i64,
    pub in_oracle_account_type: u8,
    pub in_oracle_account_price: u64,
    pub in_oracle_account_price_exponent: i32,
    pub out_oracle_account_time: i64,
    pub out_oracle_account_type: u8,
    pub out_oracle_account_price: u64,
    pub out_oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapFeeInternalLogV3 {
    pub pool_name: String,
    pub owner: Pubkey,
    pub fee_amount: u64,
    pub padding: [u64; 4],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_in_uid: u64,
    pub custody_out_uid: u64,
    pub amount_in: u64,
    pub amount_out: u64,
    pub fee_in_amount: u64,
    pub fee_out_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapLogV2 {
    pub pool_name: String,
    pub owner: Pubkey,
    pub custody_in_uid: u64,
    pub custody_out_uid: u64,
    pub amount_in: u64,
    pub amount_out: u64,
    pub fee_in_amount: u64,
    pub fee_out_amount: u64,
    pub in_oracle_account_time: i64,
    pub in_oracle_account_type: u8,
    pub in_oracle_account_price: u64,
    pub in_oracle_account_price_exponent: i32,
    pub out_oracle_account_time: i64,
    pub out_oracle_account_type: u8,
    pub out_oracle_account_price: u64,
    pub out_oracle_account_price_exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct UnstakeInstantLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub unstake_amount: u64,
    pub reward_per_lp_staked: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct UnstakeRequestLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct UnstakeTokenRequestLog {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub unstake_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct UnstakeTokenRequestLogV2 {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub unstake_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
    pub level_eligible_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct VoltagePointsLog {
    pub token_stake: Pubkey,
    pub voltage_points: u64,
    pub rebate_usd: u64,
    pub voltage_points_type: u8,
    pub benefits_status: u8,
    pub padding: [u8; 31],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawStakeLog {
    pub pool_name: String,
    pub owner: Pubkey,
    pub lp_tokens: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawTokenLog {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub withdraw_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawTokenLogV2 {
    pub owner: Pubkey,
    pub token_stake: Pubkey,
    pub withdraw_amount: u64,
    pub current_timestamp: i64,
    pub last_updated_timestamp: i64,
    pub level: u8,
    pub active_stake_amount: u64,
    pub level_eligible_amount: u64,
}
