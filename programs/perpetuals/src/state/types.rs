use anchor_lang::prelude::*;
use super::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct Assets {
    pub collateral: u64,
    pub owned: u64,
    pub locked: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct BorrowRateState {
    pub current_rate: u64,
    pub cumulative_lock_fee: u128,
    pub last_update: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CompoundingStats {
    pub active_amount: u64,
    pub total_supply: u64,
    pub reward_snapshot: u128,
    pub fee_share_bps: u64,
    pub last_compound_time: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct Fees {
    pub mode: FeesMode,
    pub swap_in: RatioFees,
    pub swap_out: RatioFees,
    pub stable_swap_in: RatioFees,
    pub stable_swap_out: RatioFees,
    pub add_liquidity: RatioFees,
    pub remove_liquidity: RatioFees,
    pub open_position: u64,
    pub close_position: u64,
    pub volatility: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default, PartialEq, Eq)]
pub enum FeesMode {
    #[default]
    Fixed,
    Linear,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct FeesStats {
    pub accrued: u128,
    pub distributed: u128,
    pub paid: u128,
    pub reward_per_lp_staked: u64,
    pub protocol_fee: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InternalEmaPrice {
    pub ema_price: u64,
    pub publish_time: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct InternalPrice {
    pub price: u64,
    pub conf: u64,
    pub publish_time: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct LimitOrder {
    pub limit_price: OraclePrice,
    pub reserve_amount: u64,
    pub reserve_custody_uid: u8,
    pub receive_custody_uid: u8,
    pub size_amount: u64,
    pub stop_loss_price: OraclePrice,
    pub take_profit_price: OraclePrice,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct MarketPermissions {
    pub allow_open_position: bool,
    pub allow_close_position: bool,
    pub allow_collateral_withdrawal: bool,
    pub allow_size_change: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct OraclePrice {
    pub price: u64,
    pub exponent: i32,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default, PartialEq, Eq)]
pub enum OracleType {
    #[default]
    None,
    Custom,
    Pyth,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct Permissions {
    pub allow_swap: bool,
    pub allow_add_liquidity: bool,
    pub allow_remove_liquidity: bool,
    pub allow_open_position: bool,
    pub allow_close_position: bool,
    pub allow_collateral_withdrawal: bool,
    pub allow_size_change: bool,
    pub allow_liquidation: bool,
    pub allow_lp_staking: bool,
    pub allow_fee_distribution: bool,
    pub allow_ungated_trading: bool,
    pub allow_fee_discounts: bool,
    pub allow_referral_rebates: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PositionStats {
    pub open_positions: u64,
    pub update_time: i64,
    pub average_entry_price: OraclePrice,
    pub size_amount: u64,
    pub size_usd: u64,
    pub locked_amount: u64,
    pub locked_usd: u64,
    pub collateral_amount: u64,
    pub collateral_liability_usd: u64,
    pub unsettled_fee_usd: u64,
    pub cumulative_lock_fee_snapshot: u128,
    pub size_decimals: u8,
    pub locked_decimals: u8,
    pub collateral_decimals: u8,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default, PartialEq, Eq)]
pub enum Privilege {
    #[default]
    None,
    Stake,
    Referral,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RatioFees {
    pub min_fee: u64,
    pub target_fee: u64,
    pub max_fee: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    None,
    Long,
    Short,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct StakeStats {
    pub pending_activation: u64,
    pub active_amount: u64,
    pub pending_deactivation: u64,
    pub deactivated_amount: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct TokenPermissions {
    pub allow_deposits: bool,
    pub allow_withdrawal: bool,
    pub allow_reward_withdrawal: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct TokenRatios {
    pub target: u64,
    pub min: u64,
    pub max: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct TokenStakeStats {
    pub locked_amount: u64,
    pub active_amount: u64,
    pub withdrawable_amount: u64,
    pub buffer: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct TriggerOrder {
    pub trigger_price: OraclePrice,
    pub trigger_size: u64,
    pub receive_custody_uid: u8,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct TriggerQuote {
    pub exit_price: OraclePrice,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub exit_fee_usd: u64,
    pub receive_usd: u64,
    pub is_solvent: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct VoltageMultiplier {
    pub volume: u64,
    pub rewards: u64,
    pub rebates: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct WithdrawRequest {
    pub withdrawable_amount: u64,
    pub locked_amount: u64,
    pub time_remaining: i64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AddCollateralQuoteData {
    pub amount_in: u64,
    pub collateral_delta_usd: u64,
    pub existing_collateral_usd: u64,
    pub existing_leverage: u64,
    pub existing_liquidation_price: OraclePrice,
    pub new_collateral_usd: u64,
    pub new_leverage: u64,
    pub new_liquidation_price: OraclePrice,
    pub max_addable_usd: u64,
    pub swap_required: bool,
    pub swap_possible: bool,
    pub passes_min_collateral: bool,
    pub passes_leverage_check: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct AmountAndFee {
    pub amount: u64,
    pub fee: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ClosePositionQuoteData {
    pub receive_token_amount: u64,
    pub receive_token_amount_usd: u64,
    pub mark_price: OraclePrice,
    pub entry_price: OraclePrice,
    pub existing_liquidation_price: OraclePrice,
    pub new_liquidation_price: OraclePrice,
    pub existing_size: u64,
    pub new_size: u64,
    pub existing_collateral: u64,
    pub new_collateral: u64,
    pub existing_leverage: u64,
    pub new_leverage: u64,
    pub settled_pnl_usd: u64,
    pub is_profitable: bool,
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub fees: u64,
    pub fees_before_discount: u64,
    pub exit_fee_usd: u64,
    pub exit_fee_before_discount_usd: u64,
    pub lock_and_unsettled_fee_usd: u64,
    pub price_impact_usd: u64,
    pub is_solvent: bool,
    pub swap_required: bool,
    pub swap_possible: bool,
    pub is_partial_close: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct CompoundingTokenData {
    pub lp_price: u64,
    pub compounding_price: u64,
    pub ratios: Vec<u64>,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct NewPositionPricesAndFee {
    pub entry_price: OraclePrice,
    pub fee_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct OpenPositionQuoteData {
    pub amount_in: u64,
    pub swap_required: bool,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub size_amount: u64,
    pub size_usd: u64,
    pub entry_price: OraclePrice,
    pub liquidation_price: OraclePrice,
    pub entry_fee_usd: u64,
    pub entry_fee_before_discount_usd: u64,
    pub volatility_fee_usd: u64,
    pub total_fee_usd: u64,
    pub fee_rate: u64,
    pub leverage: u64,
    pub available_liquidity_usd: u64,
    pub borrow_fee_rate: u64,
    pub has_existing_position: bool,
    pub old_leverage: u64,
    pub old_entry_price: OraclePrice,
    pub old_liquidation_price: OraclePrice,
    pub final_leverage: u64,
    pub final_entry_price: OraclePrice,
    pub final_liquidation_price: OraclePrice,
    pub take_profit_quote: TriggerQuote,
    pub stop_loss_quote: TriggerQuote,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PositionData {
    pub entry_oracle_price: OraclePrice,
    pub size_amount: u64,
    pub size_usd: u64,
    pub collateral_amount: u64,
    pub collateral_usd: u64,
    pub pnl: PositionPnl,
    pub pnl_with_fee_usd: i64,
    pub pnl_percentage_with_fee: i64,
    pub pnl_without_fee_usd: i64,
    pub pnl_percentage_without_fee: i64,
    pub leverage: u64,
    pub liquidation_price: OraclePrice,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PositionPnl {
    pub profit_usd: u64,
    pub loss_usd: u64,
    pub exit_fee_usd: u64,
    pub borrow_fee_usd: u64,
    pub exit_fee_amount: u64,
    pub borrow_fee_amount: u64,
    pub price_impact_usd: u64,
    pub price_impact_set: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct PriceAndFee {
    pub price: OraclePrice,
    pub fee_usd: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct ProfitAndLoss {
    pub profit: u64,
    pub loss: u64,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct RemoveCollateralQuoteData {
    pub collateral_delta_usd: u64,
    pub receive_token_amount: u64,
    pub receive_token_amount_usd: u64,
    pub existing_collateral_usd: u64,
    pub existing_leverage: u64,
    pub existing_liquidation_price: OraclePrice,
    pub new_collateral_usd: u64,
    pub new_leverage: u64,
    pub new_liquidation_price: OraclePrice,
    pub max_withdrawable_usd: u64,
    pub swap_required: bool,
    pub swap_possible: bool,
    pub passes_min_collateral: bool,
    pub passes_leverage_check: bool,
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]
pub struct SwapAmountAndFees {
    pub amount_out: u64,
    pub fee_in: u64,
    pub fee_out: u64,
}
