use anchor_lang::prelude::*;
use super::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCollateralParams {
    pub collateral_delta: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCompoundingLiquidityParams {
    pub amount_in: u64,
    pub min_compounding_amount_out: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCustodyParams {
    pub is_stable: bool,
    pub depeg_adjustment: bool,
    pub is_virtual: bool,
    pub inverse_price: bool,
    pub token22: bool,
    pub oracle: OracleParams,
    pub pricing: PricingParams,
    pub permissions: Permissions,
    pub fees: Fees,
    pub borrow_rate: BorrowRateParams,
    pub ratios: Vec<TokenRatios>,
    pub token_amount_multiplier: u64,
    pub min_reserve_usd: u64,
    pub limit_price_buffer_bps: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCustodyToken22AccountParams {
    pub token_account_space: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddInternalOracleParams {
    pub expo: i32,
    pub lazer_feed_id: u32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddLiquidityAndStakeParams {
    pub amount_in: u64,
    pub min_lp_amount_out: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddLiquidityParams {
    pub amount_in: u64,
    pub min_lp_amount_out: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddMarketParams {
    pub side: Side,
    pub correlation: bool,
    pub max_payoff_bps: u64,
    pub permissions: MarketPermissions,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddPoolParams {
    pub name: String,
    pub permissions: Permissions,
    pub max_aum_usd: u64,
    pub metadata_title: String,
    pub metadata_symbol: String,
    pub metadata_uri: String,
    pub staking_fee_share_bps: u64,
    pub vp_volume_factor: u8,
    pub staking_fee_boost_bps: [u64; 6],
    pub min_lp_price_usd: u64,
    pub max_lp_price_usd: u64,
    pub threshold_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct BorrowRateParams {
    pub base_rate: u64,
    pub slope1: u64,
    pub slope2: u64,
    pub optimal_utilization: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CancelLimitOrderParams {
    pub order_id: u8,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CancelTriggerOrderParams {
    pub order_id: u8,
    pub is_stop_loss: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CancelUnstakeTokenRequestParams {
    pub withdraw_request_id: u8,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CloseAndSwapParams {
    pub price_with_slippage: OraclePrice,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ClosePositionParams {
    pub price_with_slippage: OraclePrice,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectRevenueParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectStakeRewardParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CollectTokenRewardParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CompoundFeesParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CreateReferralParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CreateWhitelistParams {
    pub is_swap_fee_exempt: bool,
    pub is_deposit_fee_exempt: bool,
    pub is_withdrawal_fee_exempt: bool,
    pub pool_address: Pubkey,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DecreaseSizeParams {
    pub price_with_slippage: OraclePrice,
    pub size_delta: u64,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DepositStakeParams {
    pub deposit_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DepositTokenStakeParams {
    pub deposit_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct DistributeTokenRewardParams {
    pub amount: u64,
    pub epoch_count: u32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct EditLimitOrderParams {
    pub order_id: u8,
    pub limit_price: OraclePrice,
    pub size_amount: u64,
    pub stop_loss_price: OraclePrice,
    pub take_profit_price: OraclePrice,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct EditTriggerOrderParams {
    pub order_id: u8,
    pub trigger_price: OraclePrice,
    pub delta_size_amount: u64,
    pub is_stop_loss: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitOrderParams {
    pub order_id: u8,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteLimitWithSwapParams {
    pub order_id: u8,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteTriggerOrderParams {
    pub is_stop_loss: bool,
    pub order_id: u8,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ExecuteTriggerWithSwapParams {
    pub is_stop_loss: bool,
    pub order_id: u8,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ForceSettleOrderParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ForceSettlePositionParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetAddCollateralQuoteParams {
    pub amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetAddCompoundingLiquidityAmountAndFeeParams {
    pub amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetAddLiquidityAmountAndFeeParams {
    pub amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetAssetsUnderManagementParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetClosePositionQuoteParams {
    pub size_delta_usd: u64,
    pub privilege: Privilege,
    pub discount_index: Option<u8>,
    pub trigger_price: Option<OraclePrice>,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetCompoundingTokenDataParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetCompoundingTokenPriceParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetEntryPriceAndFeeParams {
    pub collateral: u64,
    pub size: u64,
    pub side: Side,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetExitPriceAndFeeParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetLiquidationPriceParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetLiquidationStateParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetLpTokenPriceParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetOpenPositionQuoteParams {
    pub amount_in: u64,
    pub leverage: u64,
    pub privilege: Privilege,
    pub discount_index: Option<u8>,
    pub limit_price: Option<OraclePrice>,
    pub take_profit_price: Option<OraclePrice>,
    pub stop_loss_price: Option<OraclePrice>,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetOraclePriceParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetPnlParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetPositionDataParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetRemoveCollateralQuoteParams {
    pub collateral_delta_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetRemoveCompoundingLiquidityAmountAndFeeParams {
    pub compounding_amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetRemoveLiquidityAmountAndFeeParams {
    pub lp_amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct GetSwapAmountAndFeesParams {
    pub amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct IncreaseSizeParams {
    pub price_with_slippage: OraclePrice,
    pub size_delta: u64,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InitCompoundingParams {
    pub fee_share_bps: u64,
    pub metadata_title: String,
    pub metadata_symbol: String,
    pub metadata_uri: String,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InitParams {
    pub min_signatures: u8,
    pub permissions: Permissions,
    pub voltage_multiplier: VoltageMultiplier,
    pub trading_discount: [u64; 6],
    pub referral_rebate: [u64; 6],
    pub default_rebate: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InitRebateVaultParams {
    pub allow_rebate_payout: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InitRevenueTokenAccountParams {
    pub fee_share_bps: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InitStakingParams {
    pub staking_fee_share_bps: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InitTokenVaultParams {
    pub token_permissions: TokenPermissions,
    pub amount: u64,
    pub withdraw_time_limit: i64,
    pub withdraw_instant_fee: u64,
    pub stake_level: [u64; 6],
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct LiquidateParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigrateFlpParams {
    pub compounding_token_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigrateMarketOrderParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigrateMarketPositionParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MigrateStakeParams {
    pub amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OpenPositionParams {
    pub price_with_slippage: OraclePrice,
    pub collateral_amount: u64,
    pub size_amount: u64,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OracleParams {
    pub int_oracle_account: Pubkey,
    pub ext_oracle_account: Pubkey,
    pub oracle_type: OracleType,
    pub max_divergence_bps: u64,
    pub max_conf_bps: u64,
    pub max_price_age_sec: u32,
    pub max_backup_age_sec: u32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PlaceLimitOrderParams {
    pub limit_price: OraclePrice,
    pub reserve_amount: u64,
    pub size_amount: u64,
    pub stop_loss_price: OraclePrice,
    pub take_profit_price: OraclePrice,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PlaceTriggerOrderParams {
    pub trigger_price: OraclePrice,
    pub delta_size_amount: u64,
    pub is_stop_loss: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PricingParams {
    pub trade_spread_min: u64,
    pub trade_spread_max: u64,
    pub swap_spread: u64,
    pub min_init_leverage: u32,
    pub min_init_degen_leverage: u32,
    pub max_init_leverage: u32,
    pub max_init_degen_leverage: u32,
    pub max_leverage: u32,
    pub max_degen_leverage: u32,
    pub min_collateral_usd: u32,
    pub min_degen_collateral_usd: u32,
    pub delay_seconds: i64,
    pub max_utilization: u32,
    pub degen_position_factor: u16,
    pub degen_exposure_factor: u16,
    pub max_position_size_usd: u64,
    pub max_exposure_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshOrdersStatusParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshPositionsStatusParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshStakeParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RefreshTokenStakeParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ReimburseParams {
    pub amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralAndSwapParams {
    pub collateral_delta_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralParams {
    pub collateral_delta_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCompoundingLiquidityParams {
    pub compounding_amount_in: u64,
    pub min_amount_out: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCustodyParams {
    pub ratios: Vec<TokenRatios>,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveLiquidityParams {
    pub lp_amount_in: u64,
    pub min_amount_out: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveMarketParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemovePoolParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RenameFlpParams {
    pub flag: u64,
    pub lp_token_name: String,
    pub lp_token_symbol: String,
    pub lp_token_uri: String,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ResizeInternalOracleParams {
    pub lazer_feed_id: u32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ResizeTokenStakeParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetAdminSignersParams {
    pub min_signatures: u8,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetCustodyConfigParams {
    pub is_virtual: bool,
    pub depeg_adjustment: bool,
    pub inverse_price: bool,
    pub oracle: OracleParams,
    pub pricing: PricingParams,
    pub permissions: Permissions,
    pub fees: Fees,
    pub borrow_rate: BorrowRateParams,
    pub ratios: Vec<TokenRatios>,
    pub min_reserve_usd: u64,
    pub limit_price_buffer_bps: u64,
    pub token22: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetCustodyTokenMultiplierParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetCustomOraclePriceParams {
    pub price: u64,
    pub expo: i32,
    pub conf: u64,
    pub ema: u64,
    pub publish_time: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetFeeShareParams {
    pub fee_share_bps: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetInternalCurrentPriceParams {
    pub use_current_time: u8,
    pub prices: Vec<InternalPrice>,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetInternalEmaPriceParams {
    pub prices: Vec<InternalEmaPrice>,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetInternalLazerPriceParams {
    pub message_data: Vec<u8>,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetLpTokenPriceParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetMarketConfigParams {
    pub max_payoff_bps: u64,
    pub permissions: MarketPermissions,
    pub correlation: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetPermissionsParams {
    pub permissions: Permissions,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetPerpetualsConfigParams {
    pub allow_ungated_trading: bool,
    pub trading_discount: [u64; 6],
    pub referral_rebate: [u64; 6],
    pub default_rebate: u64,
    pub voltage_multiplier: VoltageMultiplier,
    pub trade_limit: u8,
    pub trigger_order_limit: u8,
    pub rebate_limit_usd: u32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetPoolConfigParams {
    pub permissions: Permissions,
    pub oracle_authority: Pubkey,
    pub max_aum_usd: u64,
    pub staking_fee_share_bps: u64,
    pub vp_volume_factor: u8,
    pub staking_fee_boost_bps: [u64; 6],
    pub min_lp_price_usd: u64,
    pub max_lp_price_usd: u64,
    pub threshold_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetPositionPriceImpactParams {
    pub price_impact_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetProtocolFeeShareParams {
    pub fee_share_bps: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetTestTimeParams {
    pub time: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetTokenRewardParams {
    pub amount: u64,
    pub epoch_count: u32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetTokenStakeLevelParams {
    pub level: u8,
    pub rebate_rate: u64,
    pub max_rebate_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetTokenVaultConfigParams {
    pub token_permissions: TokenPermissions,
    pub withdraw_time_limit: i64,
    pub withdraw_instant_fee: u64,
    pub stake_level: [u64; 6],
    pub unlock_period: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SetWhitelistConfigParams {
    pub is_swap_fee_exempt: bool,
    pub is_deposit_fee_exempt: bool,
    pub is_withdrawal_fee_exempt: bool,
    pub pool_address: Pubkey,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAndAddCollateralParams {
    pub amount_in: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAndOpenParams {
    pub price_with_slippage: OraclePrice,
    pub amount_in: u64,
    pub size_amount: u64,
    pub privilege: Privilege,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapFeeInternalParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapParams {
    pub amount_in: u64,
    pub min_amount_out: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct TestInitParams {
    pub min_signatures: u8,
    pub permissions: Permissions,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct UnstakeInstantParams {
    pub unstake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct UnstakeRequestParams {
    pub unstake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct UnstakeTokenRequestParams {
    pub unstake_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawFeesParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawInstantFeesParams {

}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawSolFeesParams {
    pub amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawStakeParams {
    pub pending_activation: bool,
    pub deactivated: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawTokenParams {
    pub withdraw_request_id: u8,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawUnclaimedTokensParams {

}
