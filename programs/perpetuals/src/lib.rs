//! Flash Trade Perpetuals - Generated from IDL v15.2.0

#![allow(clippy::result_large_err)]
#![allow(unused_variables)]

pub mod error;
pub mod instructions;
pub mod math;
pub mod state;

use anchor_lang::prelude::*;
use instructions::*;
use state::*;

declare_id!("BWhy44PUFvQ5HjzMGTiW4Esm6eJFT9fpuFhsgSHYZG65");

#[program]
pub mod perpetuals {
    use super::*;

    pub fn add_collateral<'info>(
        ctx: Context<'_, '_, '_, 'info, AddCollateral<'info>>, params: AddCollateralParams,
    ) -> Result<()> {
        instructions::add_collateral(ctx, params)
    }

    pub fn add_compounding_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, AddCompoundingLiquidity<'info>>, params: AddCompoundingLiquidityParams,
    ) -> Result<()> {
        instructions::add_compounding_liquidity(ctx, params)
    }

    pub fn add_custody<'info>(
        ctx: Context<'_, '_, '_, 'info, AddCustody<'info>>, params: AddCustodyParams,
    ) -> Result<u8> {
        instructions::add_custody(ctx, params)
    }

    pub fn add_custody_token22_account<'info>(
        ctx: Context<'_, '_, '_, 'info, AddCustodyToken22Account<'info>>, params: AddCustodyToken22AccountParams,
    ) -> Result<u8> {
        instructions::add_custody_token22_account(ctx, params)
    }

    pub fn add_internal_oracle<'info>(
        ctx: Context<'_, '_, '_, 'info, AddInternalOracle<'info>>, params: AddInternalOracleParams,
    ) -> Result<u8> {
        instructions::add_internal_oracle(ctx, params)
    }

    pub fn add_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, AddLiquidity<'info>>, params: AddLiquidityParams,
    ) -> Result<u64> {
        instructions::add_liquidity(ctx, params)
    }

    pub fn add_liquidity_and_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, AddLiquidityAndStake<'info>>, params: AddLiquidityAndStakeParams,
    ) -> Result<u64> {
        instructions::add_liquidity_and_stake(ctx, params)
    }

    pub fn add_market<'info>(
        ctx: Context<'_, '_, '_, 'info, AddMarket<'info>>, params: AddMarketParams,
    ) -> Result<u8> {
        instructions::add_market(ctx, params)
    }

    pub fn add_pool<'info>(
        ctx: Context<'_, '_, '_, 'info, AddPool<'info>>, params: AddPoolParams,
    ) -> Result<u8> {
        instructions::add_pool(ctx, params)
    }

    pub fn cancel_all_trigger_orders<'info>(
        ctx: Context<'_, '_, '_, 'info, CancelAllTriggerOrders<'info>>,
    ) -> Result<()> {
        instructions::cancel_all_trigger_orders(ctx)
    }

    pub fn cancel_limit_order<'info>(
        ctx: Context<'_, '_, '_, 'info, CancelLimitOrder<'info>>, params: CancelLimitOrderParams,
    ) -> Result<()> {
        instructions::cancel_limit_order(ctx, params)
    }

    pub fn cancel_trigger_order<'info>(
        ctx: Context<'_, '_, '_, 'info, CancelTriggerOrder<'info>>, params: CancelTriggerOrderParams,
    ) -> Result<()> {
        instructions::cancel_trigger_order(ctx, params)
    }

    pub fn cancel_unstake_token_request<'info>(
        ctx: Context<'_, '_, '_, 'info, CancelUnstakeTokenRequest<'info>>, params: CancelUnstakeTokenRequestParams,
    ) -> Result<()> {
        instructions::cancel_unstake_token_request(ctx, params)
    }

    pub fn close_and_swap<'info>(
        ctx: Context<'_, '_, '_, 'info, CloseAndSwap<'info>>, params: CloseAndSwapParams,
    ) -> Result<()> {
        instructions::close_and_swap(ctx, params)
    }

    pub fn close_position<'info>(
        ctx: Context<'_, '_, '_, 'info, ClosePosition<'info>>, params: ClosePositionParams,
    ) -> Result<u64> {
        instructions::close_position(ctx, params)
    }

    pub fn collect_rebate<'info>(
        ctx: Context<'_, '_, '_, 'info, CollectRebate<'info>>,
    ) -> Result<()> {
        instructions::collect_rebate(ctx)
    }

    pub fn collect_revenue<'info>(
        ctx: Context<'_, '_, '_, 'info, CollectRevenue<'info>>, params: CollectRevenueParams,
    ) -> Result<()> {
        instructions::collect_revenue(ctx, params)
    }

    pub fn collect_stake_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, CollectStakeFees<'info>>, params: CollectStakeRewardParams,
    ) -> Result<u64> {
        instructions::collect_stake_fees(ctx, params)
    }

    pub fn collect_token_reward<'info>(
        ctx: Context<'_, '_, '_, 'info, CollectTokenReward<'info>>, params: CollectTokenRewardParams,
    ) -> Result<()> {
        instructions::collect_token_reward(ctx, params)
    }

    pub fn compound_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, CompoundFees<'info>>, params: CompoundFeesParams,
    ) -> Result<u64> {
        instructions::compound_fees(ctx, params)
    }

    pub fn create_referral<'info>(
        ctx: Context<'_, '_, '_, 'info, CreateReferral<'info>>, params: CreateReferralParams,
    ) -> Result<()> {
        instructions::create_referral(ctx, params)
    }

    pub fn create_whitelist<'info>(
        ctx: Context<'_, '_, '_, 'info, CreateWhitelist<'info>>, params: CreateWhitelistParams,
    ) -> Result<u8> {
        instructions::create_whitelist(ctx, params)
    }

    pub fn decrease_size<'info>(
        ctx: Context<'_, '_, '_, 'info, DecreaseSize<'info>>, params: DecreaseSizeParams,
    ) -> Result<()> {
        instructions::decrease_size(ctx, params)
    }

    pub fn deposit_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, DepositStake<'info>>, params: DepositStakeParams,
    ) -> Result<()> {
        instructions::deposit_stake(ctx, params)
    }

    pub fn deposit_token_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, DepositTokenStake<'info>>, params: DepositTokenStakeParams,
    ) -> Result<()> {
        instructions::deposit_token_stake(ctx, params)
    }

    pub fn distribute_token_reward<'info>(
        ctx: Context<'_, '_, '_, 'info, DistributeTokenReward<'info>>, params: DistributeTokenRewardParams,
    ) -> Result<u8> {
        instructions::distribute_token_reward(ctx, params)
    }

    pub fn edit_limit_order<'info>(
        ctx: Context<'_, '_, '_, 'info, EditLimitOrder<'info>>, params: EditLimitOrderParams,
    ) -> Result<()> {
        instructions::edit_limit_order(ctx, params)
    }

    pub fn edit_trigger_order<'info>(
        ctx: Context<'_, '_, '_, 'info, EditTriggerOrder<'info>>, params: EditTriggerOrderParams,
    ) -> Result<()> {
        instructions::edit_trigger_order(ctx, params)
    }

    pub fn execute_limit_order<'info>(
        ctx: Context<'_, '_, '_, 'info, ExecuteLimitOrder<'info>>, params: ExecuteLimitOrderParams,
    ) -> Result<()> {
        instructions::execute_limit_order(ctx, params)
    }

    pub fn execute_limit_with_swap<'info>(
        ctx: Context<'_, '_, '_, 'info, ExecuteLimitWithSwap<'info>>, params: ExecuteLimitWithSwapParams,
    ) -> Result<()> {
        instructions::execute_limit_with_swap(ctx, params)
    }

    pub fn execute_trigger_order<'info>(
        ctx: Context<'_, '_, '_, 'info, ExecuteTriggerOrder<'info>>, params: ExecuteTriggerOrderParams,
    ) -> Result<()> {
        instructions::execute_trigger_order(ctx, params)
    }

    pub fn execute_trigger_with_swap<'info>(
        ctx: Context<'_, '_, '_, 'info, ExecuteTriggerWithSwap<'info>>, params: ExecuteTriggerWithSwapParams,
    ) -> Result<()> {
        instructions::execute_trigger_with_swap(ctx, params)
    }

    pub fn force_settle_order<'info>(
        ctx: Context<'_, '_, '_, 'info, ForceSettleOrder<'info>>, params: ForceSettleOrderParams,
    ) -> Result<u8> {
        instructions::force_settle_order(ctx, params)
    }

    pub fn force_settle_position<'info>(
        ctx: Context<'_, '_, '_, 'info, ForceSettlePosition<'info>>, params: ForceSettlePositionParams,
    ) -> Result<u8> {
        instructions::force_settle_position(ctx, params)
    }

    pub fn get_add_collateral_quote<'info>(
        ctx: Context<'_, '_, '_, 'info, GetAddCollateralQuote<'info>>, params: GetAddCollateralQuoteParams,
    ) -> Result<AddCollateralQuoteData> {
        instructions::get_add_collateral_quote(ctx, params)
    }

    pub fn get_add_compounding_liquidity_amount_and_fee<'info>(
        ctx: Context<'_, '_, '_, 'info, GetAddCompoundingLiquidityAmountAndFee<'info>>, params: GetAddCompoundingLiquidityAmountAndFeeParams,
    ) -> Result<AmountAndFee> {
        instructions::get_add_compounding_liquidity_amount_and_fee(ctx, params)
    }

    pub fn get_add_liquidity_amount_and_fee<'info>(
        ctx: Context<'_, '_, '_, 'info, GetAddLiquidityAmountAndFee<'info>>, params: GetAddLiquidityAmountAndFeeParams,
    ) -> Result<AmountAndFee> {
        instructions::get_add_liquidity_amount_and_fee(ctx, params)
    }

    pub fn get_assets_under_management<'info>(
        ctx: Context<'_, '_, '_, 'info, GetAssetsUnderManagement<'info>>, params: GetAssetsUnderManagementParams,
    ) -> Result<()> {
        instructions::get_assets_under_management(ctx, params)
    }

    pub fn get_close_position_quote<'info>(
        ctx: Context<'_, '_, '_, 'info, GetClosePositionQuote<'info>>, params: GetClosePositionQuoteParams,
    ) -> Result<ClosePositionQuoteData> {
        instructions::get_close_position_quote(ctx, params)
    }

    pub fn get_compounding_token_data<'info>(
        ctx: Context<'_, '_, '_, 'info, GetCompoundingTokenData<'info>>, params: GetCompoundingTokenDataParams,
    ) -> Result<CompoundingTokenData> {
        instructions::get_compounding_token_data(ctx, params)
    }

    pub fn get_compounding_token_price<'info>(
        ctx: Context<'_, '_, '_, 'info, GetCompoundingTokenPrice<'info>>, params: GetCompoundingTokenPriceParams,
    ) -> Result<u64> {
        instructions::get_compounding_token_price(ctx, params)
    }

    pub fn get_entry_price_and_fee<'info>(
        ctx: Context<'_, '_, '_, 'info, GetEntryPriceAndFee<'info>>, params: GetEntryPriceAndFeeParams,
    ) -> Result<NewPositionPricesAndFee> {
        instructions::get_entry_price_and_fee(ctx, params)
    }

    pub fn get_exit_price_and_fee<'info>(
        ctx: Context<'_, '_, '_, 'info, GetExitPriceAndFee<'info>>, params: GetExitPriceAndFeeParams,
    ) -> Result<PriceAndFee> {
        instructions::get_exit_price_and_fee(ctx, params)
    }

    pub fn get_liquidation_price<'info>(
        ctx: Context<'_, '_, '_, 'info, GetLiquidationPrice<'info>>, params: GetLiquidationPriceParams,
    ) -> Result<OraclePrice> {
        instructions::get_liquidation_price(ctx, params)
    }

    pub fn get_liquidation_state<'info>(
        ctx: Context<'_, '_, '_, 'info, GetLiquidationState<'info>>, params: GetLiquidationStateParams,
    ) -> Result<u8> {
        instructions::get_liquidation_state(ctx, params)
    }

    pub fn get_lp_token_price<'info>(
        ctx: Context<'_, '_, '_, 'info, GetLpTokenPrice<'info>>, params: GetLpTokenPriceParams,
    ) -> Result<u64> {
        instructions::get_lp_token_price(ctx, params)
    }

    pub fn get_open_position_quote<'info>(
        ctx: Context<'_, '_, '_, 'info, GetOpenPositionQuote<'info>>, params: GetOpenPositionQuoteParams,
    ) -> Result<OpenPositionQuoteData> {
        instructions::get_open_position_quote(ctx, params)
    }

    pub fn get_oracle_price<'info>(
        ctx: Context<'_, '_, '_, 'info, GetOraclePrice<'info>>, params: GetOraclePriceParams,
    ) -> Result<()> {
        instructions::get_oracle_price(ctx, params)
    }

    pub fn get_pnl<'info>(
        ctx: Context<'_, '_, '_, 'info, GetPnl<'info>>, params: GetPnlParams,
    ) -> Result<ProfitAndLoss> {
        instructions::get_pnl(ctx, params)
    }

    pub fn get_position_data<'info>(
        ctx: Context<'_, '_, '_, 'info, GetPositionData<'info>>, params: GetPositionDataParams,
    ) -> Result<PositionData> {
        instructions::get_position_data(ctx, params)
    }

    pub fn get_remove_collateral_quote<'info>(
        ctx: Context<'_, '_, '_, 'info, GetRemoveCollateralQuote<'info>>, params: GetRemoveCollateralQuoteParams,
    ) -> Result<RemoveCollateralQuoteData> {
        instructions::get_remove_collateral_quote(ctx, params)
    }

    pub fn get_remove_compounding_liquidity_amount_and_fee<'info>(
        ctx: Context<'_, '_, '_, 'info, GetRemoveCompoundingLiquidityAmountAndFee<'info>>, params: GetRemoveCompoundingLiquidityAmountAndFeeParams,
    ) -> Result<AmountAndFee> {
        instructions::get_remove_compounding_liquidity_amount_and_fee(ctx, params)
    }

    pub fn get_remove_liquidity_amount_and_fee<'info>(
        ctx: Context<'_, '_, '_, 'info, GetRemoveLiquidityAmountAndFee<'info>>, params: GetRemoveLiquidityAmountAndFeeParams,
    ) -> Result<AmountAndFee> {
        instructions::get_remove_liquidity_amount_and_fee(ctx, params)
    }

    pub fn get_swap_amount_and_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, GetSwapAmountAndFees<'info>>, params: GetSwapAmountAndFeesParams,
    ) -> Result<SwapAmountAndFees> {
        instructions::get_swap_amount_and_fees(ctx, params)
    }

    pub fn increase_size<'info>(
        ctx: Context<'_, '_, '_, 'info, IncreaseSize<'info>>, params: IncreaseSizeParams,
    ) -> Result<()> {
        instructions::increase_size(ctx, params)
    }

    pub fn init<'info>(
        ctx: Context<'_, '_, '_, 'info, Init<'info>>, params: InitParams,
    ) -> Result<()> {
        instructions::init(ctx, params)
    }

    pub fn init_compounding<'info>(
        ctx: Context<'_, '_, '_, 'info, InitCompounding<'info>>, params: InitCompoundingParams,
    ) -> Result<u8> {
        instructions::init_compounding(ctx, params)
    }

    pub fn init_rebate_vault<'info>(
        ctx: Context<'_, '_, '_, 'info, InitRebateVault<'info>>, params: InitRebateVaultParams,
    ) -> Result<u8> {
        instructions::init_rebate_vault(ctx, params)
    }

    pub fn init_revenue_token_account<'info>(
        ctx: Context<'_, '_, '_, 'info, InitRevenueTokenAccount<'info>>, params: InitRevenueTokenAccountParams,
    ) -> Result<u8> {
        instructions::init_revenue_token_account(ctx, params)
    }

    pub fn init_staking<'info>(
        ctx: Context<'_, '_, '_, 'info, InitStaking<'info>>, params: InitStakingParams,
    ) -> Result<u8> {
        instructions::init_staking(ctx, params)
    }

    pub fn init_token_vault<'info>(
        ctx: Context<'_, '_, '_, 'info, InitTokenVault<'info>>, params: InitTokenVaultParams,
    ) -> Result<u8> {
        instructions::init_token_vault(ctx, params)
    }

    pub fn liquidate<'info>(
        ctx: Context<'_, '_, '_, 'info, Liquidate<'info>>, params: LiquidateParams,
    ) -> Result<()> {
        instructions::liquidate(ctx, params)
    }

    pub fn migrate_flp<'info>(
        ctx: Context<'_, '_, '_, 'info, MigrateFlp<'info>>, params: MigrateFlpParams,
    ) -> Result<()> {
        instructions::migrate_flp(ctx, params)
    }

    pub fn migrate_market_order<'info>(
        ctx: Context<'_, '_, '_, 'info, MigrateMarketOrder<'info>>, params: MigrateMarketOrderParams,
    ) -> Result<u8> {
        instructions::migrate_market_order(ctx, params)
    }

    pub fn migrate_market_position<'info>(
        ctx: Context<'_, '_, '_, 'info, MigrateMarketPosition<'info>>, params: MigrateMarketPositionParams,
    ) -> Result<u8> {
        instructions::migrate_market_position(ctx, params)
    }

    pub fn migrate_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, MigrateStake<'info>>, params: MigrateStakeParams,
    ) -> Result<()> {
        instructions::migrate_stake(ctx, params)
    }

    pub fn move_protocol_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, MoveProtocolFees<'info>>,
    ) -> Result<()> {
        instructions::move_protocol_fees(ctx)
    }

    pub fn open_position<'info>(
        ctx: Context<'_, '_, '_, 'info, OpenPosition<'info>>, params: OpenPositionParams,
    ) -> Result<()> {
        instructions::open_position(ctx, params)
    }

    pub fn place_limit_order<'info>(
        ctx: Context<'_, '_, '_, 'info, PlaceLimitOrder<'info>>, params: PlaceLimitOrderParams,
    ) -> Result<()> {
        instructions::place_limit_order(ctx, params)
    }

    pub fn place_trigger_order<'info>(
        ctx: Context<'_, '_, '_, 'info, PlaceTriggerOrder<'info>>, params: PlaceTriggerOrderParams,
    ) -> Result<()> {
        instructions::place_trigger_order(ctx, params)
    }

    pub fn refresh_orders_status<'info>(
        ctx: Context<'_, '_, '_, 'info, RefreshOrdersStatus<'info>>, params: RefreshOrdersStatusParams,
    ) -> Result<u8> {
        instructions::refresh_orders_status(ctx, params)
    }

    pub fn refresh_positions_status<'info>(
        ctx: Context<'_, '_, '_, 'info, RefreshPositionsStatus<'info>>, params: RefreshPositionsStatusParams,
    ) -> Result<u8> {
        instructions::refresh_positions_status(ctx, params)
    }

    pub fn refresh_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, RefreshStake<'info>>, params: RefreshStakeParams,
    ) -> Result<()> {
        instructions::refresh_stake(ctx, params)
    }

    pub fn refresh_token_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, RefreshTokenStake<'info>>, params: RefreshTokenStakeParams,
    ) -> Result<()> {
        instructions::refresh_token_stake(ctx, params)
    }

    pub fn reimburse<'info>(
        ctx: Context<'_, '_, '_, 'info, Reimburse<'info>>, params: ReimburseParams,
    ) -> Result<u8> {
        instructions::reimburse(ctx, params)
    }

    pub fn remove_collateral<'info>(
        ctx: Context<'_, '_, '_, 'info, RemoveCollateral<'info>>, params: RemoveCollateralParams,
    ) -> Result<u64> {
        instructions::remove_collateral(ctx, params)
    }

    pub fn remove_collateral_and_swap<'info>(
        ctx: Context<'_, '_, '_, 'info, RemoveCollateralAndSwap<'info>>, params: RemoveCollateralAndSwapParams,
    ) -> Result<()> {
        instructions::remove_collateral_and_swap(ctx, params)
    }

    pub fn remove_compounding_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, RemoveCompoundingLiquidity<'info>>, params: RemoveCompoundingLiquidityParams,
    ) -> Result<()> {
        instructions::remove_compounding_liquidity(ctx, params)
    }

    pub fn remove_custody<'info>(
        ctx: Context<'_, '_, '_, 'info, RemoveCustody<'info>>, params: RemoveCustodyParams,
    ) -> Result<u8> {
        instructions::remove_custody(ctx, params)
    }

    pub fn remove_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, RemoveLiquidity<'info>>, params: RemoveLiquidityParams,
    ) -> Result<()> {
        instructions::remove_liquidity(ctx, params)
    }

    pub fn remove_market<'info>(
        ctx: Context<'_, '_, '_, 'info, RemoveMarket<'info>>, params: RemoveMarketParams,
    ) -> Result<u8> {
        instructions::remove_market(ctx, params)
    }

    pub fn remove_pool<'info>(
        ctx: Context<'_, '_, '_, 'info, RemovePool<'info>>, params: RemovePoolParams,
    ) -> Result<u8> {
        instructions::remove_pool(ctx, params)
    }

    pub fn rename_flp<'info>(
        ctx: Context<'_, '_, '_, 'info, RenameFlp<'info>>, params: RenameFlpParams,
    ) -> Result<u8> {
        instructions::rename_flp(ctx, params)
    }

    pub fn resize_internal_oracle<'info>(
        ctx: Context<'_, '_, '_, 'info, ResizeInternalOracle<'info>>, params: ResizeInternalOracleParams,
    ) -> Result<u8> {
        instructions::resize_internal_oracle(ctx, params)
    }

    pub fn resize_token_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, ResizeTokenStake<'info>>, params: ResizeTokenStakeParams,
    ) -> Result<u8> {
        instructions::resize_token_stake(ctx, params)
    }

    pub fn set_admin_signers<'info>(
        ctx: Context<'_, '_, '_, 'info, SetAdminSigners<'info>>, params: SetAdminSignersParams,
    ) -> Result<u8> {
        instructions::set_admin_signers(ctx, params)
    }

    pub fn set_custody_config<'info>(
        ctx: Context<'_, '_, '_, 'info, SetCustodyConfig<'info>>, params: SetCustodyConfigParams,
    ) -> Result<u8> {
        instructions::set_custody_config(ctx, params)
    }

    pub fn set_custody_token_multiplier<'info>(
        ctx: Context<'_, '_, '_, 'info, SetCustodyTokenMultiplier<'info>>, params: SetCustodyTokenMultiplierParams,
    ) -> Result<u8> {
        instructions::set_custody_token_multiplier(ctx, params)
    }

    pub fn set_custom_oracle_price<'info>(
        ctx: Context<'_, '_, '_, 'info, SetCustomOraclePrice<'info>>, params: SetCustomOraclePriceParams,
    ) -> Result<u8> {
        instructions::set_custom_oracle_price(ctx, params)
    }

    pub fn set_fee_share<'info>(
        ctx: Context<'_, '_, '_, 'info, SetFeeShare<'info>>, params: SetFeeShareParams,
    ) -> Result<u8> {
        instructions::set_fee_share(ctx, params)
    }

    pub fn set_internal_current_price<'info>(
        ctx: Context<'_, '_, '_, 'info, SetInternalCurrentPrice<'info>>, params: SetInternalCurrentPriceParams,
    ) -> Result<u8> {
        instructions::set_internal_current_price(ctx, params)
    }

    pub fn set_internal_ema_price<'info>(
        ctx: Context<'_, '_, '_, 'info, SetInternalEmaPrice<'info>>, params: SetInternalEmaPriceParams,
    ) -> Result<u8> {
        instructions::set_internal_ema_price(ctx, params)
    }

    pub fn set_internal_lazer_price<'info>(
        ctx: Context<'_, '_, '_, 'info, SetInternalLazerPrice<'info>>, params: SetInternalLazerPriceParams,
    ) -> Result<u8> {
        instructions::set_internal_lazer_price(ctx, params)
    }

    pub fn set_lp_token_price<'info>(
        ctx: Context<'_, '_, '_, 'info, SetLpTokenPrice<'info>>, params: SetLpTokenPriceParams,
    ) -> Result<()> {
        instructions::set_lp_token_price(ctx, params)
    }

    pub fn set_market_config<'info>(
        ctx: Context<'_, '_, '_, 'info, SetMarketConfig<'info>>, params: SetMarketConfigParams,
    ) -> Result<u8> {
        instructions::set_market_config(ctx, params)
    }

    pub fn set_permissions<'info>(
        ctx: Context<'_, '_, '_, 'info, SetPermissions<'info>>, params: SetPermissionsParams,
    ) -> Result<u8> {
        instructions::set_permissions(ctx, params)
    }

    pub fn set_perpetuals_config<'info>(
        ctx: Context<'_, '_, '_, 'info, SetPerpetualsConfig<'info>>, params: SetPerpetualsConfigParams,
    ) -> Result<u8> {
        instructions::set_perpetuals_config(ctx, params)
    }

    pub fn set_pool_config<'info>(
        ctx: Context<'_, '_, '_, 'info, SetPoolConfig<'info>>, params: SetPoolConfigParams,
    ) -> Result<u8> {
        instructions::set_pool_config(ctx, params)
    }

    pub fn set_position_price_impact<'info>(
        ctx: Context<'_, '_, '_, 'info, SetPositionPriceImpact<'info>>, params: SetPositionPriceImpactParams,
    ) -> Result<()> {
        instructions::set_position_price_impact(ctx, params)
    }

    pub fn set_protocol_fee_share<'info>(
        ctx: Context<'_, '_, '_, 'info, SetProtocolFeeShare<'info>>, params: SetProtocolFeeShareParams,
    ) -> Result<u8> {
        instructions::set_protocol_fee_share(ctx, params)
    }

    pub fn set_test_time<'info>(
        ctx: Context<'_, '_, '_, 'info, SetTestTime<'info>>, params: SetTestTimeParams,
    ) -> Result<u8> {
        instructions::set_test_time(ctx, params)
    }

    pub fn set_token_reward<'info>(
        ctx: Context<'_, '_, '_, 'info, SetTokenReward<'info>>, params: SetTokenRewardParams,
    ) -> Result<u8> {
        instructions::set_token_reward(ctx, params)
    }

    pub fn set_token_stake_level<'info>(
        ctx: Context<'_, '_, '_, 'info, SetTokenStakeLevel<'info>>, params: SetTokenStakeLevelParams,
    ) -> Result<u8> {
        instructions::set_token_stake_level(ctx, params)
    }

    pub fn set_token_vault_config<'info>(
        ctx: Context<'_, '_, '_, 'info, SetTokenVaultConfig<'info>>, params: SetTokenVaultConfigParams,
    ) -> Result<u8> {
        instructions::set_token_vault_config(ctx, params)
    }

    pub fn set_whitelist_config<'info>(
        ctx: Context<'_, '_, '_, 'info, SetWhitelistConfig<'info>>, params: SetWhitelistConfigParams,
    ) -> Result<u8> {
        instructions::set_whitelist_config(ctx, params)
    }

    pub fn settle_rebates<'info>(
        ctx: Context<'_, '_, '_, 'info, SettleRebates<'info>>,
    ) -> Result<()> {
        instructions::settle_rebates(ctx)
    }

    pub fn swap<'info>(
        ctx: Context<'_, '_, '_, 'info, Swap<'info>>, params: SwapParams,
    ) -> Result<u64> {
        instructions::swap(ctx, params)
    }

    pub fn swap_and_add_collateral<'info>(
        ctx: Context<'_, '_, '_, 'info, SwapAndAddCollateral<'info>>, params: SwapAndAddCollateralParams,
    ) -> Result<()> {
        instructions::swap_and_add_collateral(ctx, params)
    }

    pub fn swap_and_open<'info>(
        ctx: Context<'_, '_, '_, 'info, SwapAndOpen<'info>>, params: SwapAndOpenParams,
    ) -> Result<()> {
        instructions::swap_and_open(ctx, params)
    }

    pub fn swap_fee_internal<'info>(
        ctx: Context<'_, '_, '_, 'info, SwapFeeInternal<'info>>, params: SwapFeeInternalParams,
    ) -> Result<()> {
        instructions::swap_fee_internal(ctx, params)
    }

    pub fn test_init<'info>(
        ctx: Context<'_, '_, '_, 'info, TestInit<'info>>, params: TestInitParams,
    ) -> Result<()> {
        instructions::test_init(ctx, params)
    }

    pub fn unstake_instant<'info>(
        ctx: Context<'_, '_, '_, 'info, UnstakeInstant<'info>>, params: UnstakeInstantParams,
    ) -> Result<()> {
        instructions::unstake_instant(ctx, params)
    }

    pub fn unstake_request<'info>(
        ctx: Context<'_, '_, '_, 'info, UnstakeRequest<'info>>, params: UnstakeRequestParams,
    ) -> Result<()> {
        instructions::unstake_request(ctx, params)
    }

    pub fn unstake_token_request<'info>(
        ctx: Context<'_, '_, '_, 'info, UnstakeTokenRequest<'info>>, params: UnstakeTokenRequestParams,
    ) -> Result<()> {
        instructions::unstake_token_request(ctx, params)
    }

    pub fn withdraw_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, WithdrawFees<'info>>, params: WithdrawFeesParams,
    ) -> Result<u8> {
        instructions::withdraw_fees(ctx, params)
    }

    pub fn withdraw_instant_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, WithdrawInstantFees<'info>>, params: WithdrawInstantFeesParams,
    ) -> Result<u8> {
        instructions::withdraw_instant_fees(ctx, params)
    }

    pub fn withdraw_sol_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, WithdrawSolFees<'info>>, params: WithdrawSolFeesParams,
    ) -> Result<u8> {
        instructions::withdraw_sol_fees(ctx, params)
    }

    pub fn withdraw_stake<'info>(
        ctx: Context<'_, '_, '_, 'info, WithdrawStake<'info>>, params: WithdrawStakeParams,
    ) -> Result<()> {
        instructions::withdraw_stake(ctx, params)
    }

    pub fn withdraw_token<'info>(
        ctx: Context<'_, '_, '_, 'info, WithdrawToken<'info>>, params: WithdrawTokenParams,
    ) -> Result<()> {
        instructions::withdraw_token(ctx, params)
    }

    pub fn withdraw_unclaimed_tokens<'info>(
        ctx: Context<'_, '_, '_, 'info, WithdrawUnclaimedTokens<'info>>, params: WithdrawUnclaimedTokensParams,
    ) -> Result<u8> {
        instructions::withdraw_unclaimed_tokens(ctx, params)
    }

}
