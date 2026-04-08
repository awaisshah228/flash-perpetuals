//! Pool state and trading logic for Flash Trade Perpetuals.

#[allow(unused_imports)]
use {
    crate::{
        error::PerpetualsError,
        math,
        state::{
            accounts::Custody,
            types::{
                Fees, FeesMode, OraclePrice, Permissions,
                RatioFees, Side, StakeStats, TokenRatios,
            },
            params::PricingParams,
        },
    },
    anchor_lang::prelude::*,
};

impl super::Pool {
    pub const LEN: usize = 8 + // discriminator
        4 + 64 + // name (max string)
        std::mem::size_of::<Permissions>() +
        8 +  // inception_time
        32 + // lp_mint
        32 + // oracle_authority
        32 + // staked_lp_vault
        32 + // reward_custody
        4 + 32 * 20 + // custodies vec (max 20)
        4 + std::mem::size_of::<TokenRatios>() * 20 + // ratios vec
        4 + 32 * 40 + // markets vec (max 40)
        8 +  // max_aum_usd
        8 +  // buffer
        8 +  // raw_aum_usd
        8 +  // equity_usd
        std::mem::size_of::<StakeStats>() +
        8 +  // staking_fee_share_bps
        1 +  // bump
        1 +  // lp_mint_bump
        1 +  // staked_lp_vault_bump
        1 +  // vp_volume_factor
        1 +  // unique_custody_count
        3 +  // padding
        8 * 6 + // staking_fee_boost_bps
        32 + // compounding_mint
        32 + // compounding_lp_vault
        64 + // compounding_stats (approx)
        1 +  // compounding_mint_bump
        1 +  // compounding_lp_vault_bump
        8 +  // min_lp_price_usd
        8 +  // max_lp_price_usd
        8 +  // lp_price
        8 +  // compounding_lp_price
        8 +  // last_updated_timestamp
        8 +  // fees_obligation_usd
        8 +  // rebate_obligation_usd
        8;   // threshold_usd

    /// Validates the pool configuration.
    pub fn validate(&self) -> Result<()> {
        require!(
            !self.name.is_empty(),
            PerpetualsError::InvalidPoolConfig
        );
        require!(
            self.custodies.len() == self.ratios.len(),
            PerpetualsError::InvalidPoolConfig
        );
        // Validate ratios sum to BPS_POWER
        if !self.ratios.is_empty() {
            let target_sum: u64 = self.ratios.iter().map(|r| r.target).sum();
            require!(
                target_sum == math::BPS_POWER as u64,
                PerpetualsError::InvalidPoolConfig
            );
        }
        Ok(())
    }

    /// Returns the index of a custody in the pool's custody list.
    pub fn get_token_id(&self, custody_key: &Pubkey) -> Result<usize> {
        self.custodies
            .iter()
            .position(|c| c == custody_key)
            .ok_or_else(|| error!(PerpetualsError::UnsupportedToken))
    }

    /// Returns the entry price for a position, adjusted for spread.
    pub fn get_entry_price(
        &self,
        oracle_price: &OraclePrice,
        side: &Side,
        custody: &Custody,
    ) -> Result<OraclePrice> {
        let spread_bps = self.get_price_spread(custody, true)?;
        self.get_price(oracle_price, side, spread_bps, true)
    }

    /// Returns the entry fee in USD for opening a position.
    pub fn get_entry_fee(
        &self,
        size_usd: u64,
        custody: &Custody,
    ) -> Result<u64> {
        self.get_fee_amount(size_usd, custody.fees.open_position)
    }

    /// Returns the exit price for a position, adjusted for spread.
    pub fn get_exit_price(
        &self,
        oracle_price: &OraclePrice,
        side: &Side,
        custody: &Custody,
    ) -> Result<OraclePrice> {
        let spread_bps = self.get_price_spread(custody, false)?;
        self.get_price(oracle_price, side, spread_bps, false)
    }

    /// Returns the exit fee in USD for closing a position.
    pub fn get_exit_fee(
        &self,
        size_usd: u64,
        custody: &Custody,
    ) -> Result<u64> {
        self.get_fee_amount(size_usd, custody.fees.close_position)
    }

    /// Calculates the amount received when closing a position.
    pub fn get_close_amount(
        &self,
        exit_price: &OraclePrice,
        size_usd: u64,
        collateral_usd: u64,
        profit_usd: u64,
        loss_usd: u64,
        fee_usd: u64,
        collateral_custody: &Custody,
    ) -> Result<u64> {
        // net = collateral + profit - loss - fee
        let profit_component = math::checked_add(collateral_usd as u128, profit_usd as u128)?;
        let loss_component = math::checked_add(loss_usd as u128, fee_usd as u128)?;

        let net_usd = if profit_component > loss_component {
            math::checked_as_u64(profit_component - loss_component)?
        } else {
            0u64
        };

        // Convert USD to token amount using exit price
        exit_price.get_token_amount(net_usd, collateral_custody.decimals)
    }

    /// Returns the swap price between two custodies.
    pub fn get_swap_price(
        &self,
        token_in_price: &OraclePrice,
        token_out_price: &OraclePrice,
        custody_in: &Custody,
        custody_out: &Custody,
    ) -> Result<OraclePrice> {
        // swap_price = token_in_price / token_out_price
        // Apply spread on both sides
        let spread_in = self.get_price_spread(custody_in, true)?;
        let spread_out = self.get_price_spread(custody_out, false)?;

        let adjusted_in = self.apply_spread(token_in_price, spread_in, true)?;
        let adjusted_out = self.apply_spread(token_out_price, spread_out, false)?;

        adjusted_in.checked_div(&adjusted_out, -(math::PRICE_DECIMALS as i32))
    }

    /// Calculates output amount and fees for a swap.
    pub fn get_swap_amount(
        &self,
        token_in_price: &OraclePrice,
        token_out_price: &OraclePrice,
        amount_in: u64,
        custody_in: &Custody,
        custody_out: &Custody,
    ) -> Result<(u64, u64, u64)> {
        // Convert input to USD
        let amount_in_usd = token_in_price.get_asset_amount_usd(amount_in, custody_in.decimals)?;

        // Calculate fees
        let fee_in = self.get_swap_fees(amount_in_usd, custody_in, true)?;
        let fee_out = self.get_swap_fees(amount_in_usd, custody_out, false)?;

        let total_fees_usd = math::checked_add(fee_in, fee_out)?;
        let net_usd = amount_in_usd.saturating_sub(total_fees_usd);

        // Convert USD to output tokens
        let amount_out = token_out_price.get_token_amount(net_usd, custody_out.decimals)?;

        Ok((amount_out, fee_in, fee_out))
    }

    /// Calculates swap fees for one side of a swap.
    pub fn get_swap_fees(
        &self,
        amount_usd: u64,
        custody: &Custody,
        is_incoming: bool,
    ) -> Result<u64> {
        let (ratio_fees, stable_ratio_fees) = if is_incoming {
            (&custody.fees.swap_in, &custody.fees.stable_swap_in)
        } else {
            (&custody.fees.swap_out, &custody.fees.stable_swap_out)
        };

        let fees = if custody.is_stable {
            stable_ratio_fees
        } else {
            ratio_fees
        };

        self.get_fee_amount(amount_usd, fees.target_fee)
    }

    /// Calculates the fee for adding liquidity.
    pub fn get_add_liquidity_fee(
        &self,
        token_amount_usd: u64,
        custody: &Custody,
        current_ratio: u64,
        target_ratio: u64,
    ) -> Result<u64> {
        let fee_bps = Fees::get_fee(
            &custody.fees.add_liquidity,
            current_ratio,
            target_ratio,
            &custody.fees.mode,
        )?;
        self.get_fee_amount(token_amount_usd, fee_bps)
    }

    /// Calculates the fee for removing liquidity.
    pub fn get_remove_liquidity_fee(
        &self,
        token_amount_usd: u64,
        custody: &Custody,
        current_ratio: u64,
        target_ratio: u64,
    ) -> Result<u64> {
        let fee_bps = Fees::get_fee(
            &custody.fees.remove_liquidity,
            current_ratio,
            target_ratio,
            &custody.fees.mode,
        )?;
        self.get_fee_amount(token_amount_usd, fee_bps)
    }

    /// Calculates the liquidation fee.
    pub fn get_liquidation_fee(
        &self,
        size_usd: u64,
        custody: &Custody,
    ) -> Result<u64> {
        self.get_fee_amount(size_usd, custody.fees.close_position)
    }

    /// Checks if a token ratio is within the allowed min/max range after an operation.
    pub fn check_token_ratio(
        &self,
        token_id: usize,
        new_ratio: u64,
        action_increase: bool,
    ) -> Result<()> {
        if token_id >= self.ratios.len() {
            return err!(PerpetualsError::UnsupportedToken);
        }
        let target = &self.ratios[token_id];

        if action_increase {
            // Adding liquidity: ratio should not exceed max
            if new_ratio > target.max {
                return err!(PerpetualsError::TokenRatioOutOfRange);
            }
        } else {
            // Removing liquidity: ratio should not go below min
            if new_ratio < target.min {
                return err!(PerpetualsError::TokenRatioOutOfRange);
            }
        }

        Ok(())
    }

    /// Checks available (unlocked) amount in a custody.
    pub fn check_available_amount(
        &self,
        amount: u64,
        custody: &Custody,
    ) -> Result<()> {
        let available = custody.assets.owned.saturating_sub(custody.assets.locked);
        require!(
            amount <= available,
            PerpetualsError::CustodyAmountLimit
        );
        Ok(())
    }

    /// Returns the current leverage of a position.
    pub fn get_leverage(
        &self,
        size_usd: u64,
        collateral_usd: u64,
        unrealized_loss_usd: u64,
        borrow_fee_usd: u64,
    ) -> Result<u64> {
        let total_costs = math::checked_add(unrealized_loss_usd as u128, borrow_fee_usd as u128)?;
        let adjusted_collateral = if collateral_usd as u128 > total_costs {
            (collateral_usd as u128 - total_costs)
        } else {
            return Ok(u64::MAX); // Effectively infinite leverage
        };

        if adjusted_collateral == 0 {
            return Ok(u64::MAX);
        }

        math::checked_as_u64(math::checked_decimal_div(
            size_usd as u128,
            0,
            adjusted_collateral,
            0,
            math::BPS_DECIMALS,
        )?)
    }

    /// Checks if leverage is within the allowed range.
    pub fn check_leverage(
        &self,
        leverage_bps: u64,
        pricing: &PricingParams,
        is_initial: bool,
    ) -> Result<()> {
        let (min_leverage, max_leverage) = if is_initial {
            (
                pricing.min_init_leverage as u64,
                pricing.max_init_leverage as u64,
            )
        } else {
            (
                pricing.min_init_leverage as u64,
                pricing.max_leverage as u64,
            )
        };

        require!(
            leverage_bps >= min_leverage,
            PerpetualsError::MinLeverage
        );
        require!(
            leverage_bps <= max_leverage,
            PerpetualsError::MaxLeverage
        );

        Ok(())
    }

    /// Calculates the liquidation price for a position.
    pub fn get_liquidation_price(
        &self,
        size_usd: u64,
        collateral_usd: u64,
        entry_price: &OraclePrice,
        side: &Side,
        custody: &Custody,
        borrow_fee_usd: u64,
    ) -> Result<OraclePrice> {
        if size_usd == 0 {
            return Ok(OraclePrice::default());
        }

        let max_leverage = custody.pricing.max_leverage as u64;
        if max_leverage == 0 {
            return Ok(OraclePrice::default());
        }

        // Liquidation happens when leverage exceeds max_leverage.
        // For longs: liq_price = entry_price * (1 - (collateral_usd - fees) / size_usd + 1/max_leverage)
        // For shorts: liq_price = entry_price * (1 + (collateral_usd - fees) / size_usd - 1/max_leverage)

        let net_collateral_usd = collateral_usd.saturating_sub(borrow_fee_usd);

        let collateral_ratio = if size_usd > 0 {
            math::checked_decimal_div(
                net_collateral_usd as u128,
                math::USD_DECIMALS,
                size_usd as u128,
                math::USD_DECIMALS,
                math::PRICE_DECIMALS,
            )?
        } else {
            0u128
        };

        let inverse_max_leverage = math::checked_decimal_div(
            math::BPS_POWER,
            math::BPS_DECIMALS,
            max_leverage as u128,
            math::BPS_DECIMALS,
            math::PRICE_DECIMALS,
        )?;

        let price_decimals_power = 10u128.pow(math::PRICE_DECIMALS as u32);

        let liq_price = match side {
            Side::Long => {
                // liq_price = entry * (1 - collateral_ratio + 1/max_leverage)
                let factor = price_decimals_power
                    .checked_sub(collateral_ratio)
                    .unwrap_or(0)
                    .checked_add(inverse_max_leverage)
                    .unwrap_or(price_decimals_power);

                math::checked_as_u64(math::checked_decimal_mul(
                    entry_price.price as u128,
                    entry_price.exponent.unsigned_abs() as u8,
                    factor,
                    math::PRICE_DECIMALS,
                    entry_price.exponent.unsigned_abs() as u8,
                )?)?
            }
            Side::Short => {
                // liq_price = entry * (1 + collateral_ratio - 1/max_leverage)
                let factor = price_decimals_power
                    .checked_add(collateral_ratio)
                    .unwrap_or(price_decimals_power)
                    .checked_sub(inverse_max_leverage)
                    .unwrap_or(price_decimals_power);

                math::checked_as_u64(math::checked_decimal_mul(
                    entry_price.price as u128,
                    entry_price.exponent.unsigned_abs() as u8,
                    factor,
                    math::PRICE_DECIMALS,
                    entry_price.exponent.unsigned_abs() as u8,
                )?)?
            }
            Side::None => return Ok(OraclePrice::default()),
        };

        Ok(OraclePrice {
            price: liq_price,
            exponent: entry_price.exponent,
        })
    }

    /// Calculates PnL in USD for a position.
    /// Returns (profit_usd, loss_usd).
    pub fn get_pnl_usd(
        &self,
        entry_price: &OraclePrice,
        exit_price: &OraclePrice,
        side: &Side,
        size_usd: u64,
    ) -> Result<(u64, u64)> {
        if size_usd == 0 || entry_price.price == 0 {
            return Ok((0, 0));
        }

        let (norm_entry, norm_exit) = entry_price.normalize(exit_price)?;

        match side {
            Side::Long => {
                if norm_exit.price >= norm_entry.price {
                    let price_diff = norm_exit.price - norm_entry.price;
                    let profit = math::checked_as_u64(math::checked_decimal_mul(
                        size_usd as u128,
                        math::USD_DECIMALS,
                        price_diff as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    let profit_normalized = math::checked_as_u64(math::checked_decimal_div(
                        profit as u128,
                        math::USD_DECIMALS,
                        norm_entry.price as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    Ok((profit_normalized, 0))
                } else {
                    let price_diff = norm_entry.price - norm_exit.price;
                    let loss = math::checked_as_u64(math::checked_decimal_mul(
                        size_usd as u128,
                        math::USD_DECIMALS,
                        price_diff as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    let loss_normalized = math::checked_as_u64(math::checked_decimal_div(
                        loss as u128,
                        math::USD_DECIMALS,
                        norm_entry.price as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    Ok((0, loss_normalized))
                }
            }
            Side::Short => {
                if norm_entry.price >= norm_exit.price {
                    let price_diff = norm_entry.price - norm_exit.price;
                    let profit = math::checked_as_u64(math::checked_decimal_mul(
                        size_usd as u128,
                        math::USD_DECIMALS,
                        price_diff as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    let profit_normalized = math::checked_as_u64(math::checked_decimal_div(
                        profit as u128,
                        math::USD_DECIMALS,
                        norm_entry.price as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    Ok((profit_normalized, 0))
                } else {
                    let price_diff = norm_exit.price - norm_entry.price;
                    let loss = math::checked_as_u64(math::checked_decimal_mul(
                        size_usd as u128,
                        math::USD_DECIMALS,
                        price_diff as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    let loss_normalized = math::checked_as_u64(math::checked_decimal_div(
                        loss as u128,
                        math::USD_DECIMALS,
                        norm_entry.price as u128,
                        norm_entry.exponent.unsigned_abs() as u8,
                        math::USD_DECIMALS,
                    )?)?;
                    Ok((0, loss_normalized))
                }
            }
            Side::None => Ok((0, 0)),
        }
    }

    /// Calculates the total assets under management (AUM) in USD for the pool.
    pub fn get_assets_under_management_usd(
        &self,
        custodies: &[Custody],
        oracle_prices: &[OraclePrice],
    ) -> Result<u128> {
        let mut aum_usd: u128 = 0;

        for (i, custody) in custodies.iter().enumerate() {
            if i >= oracle_prices.len() {
                break;
            }
            let price = &oracle_prices[i];

            // AUM = owned tokens * price
            let token_value_usd = price.get_asset_value_usd(custody.assets.owned, custody.decimals)?;
            aum_usd = aum_usd
                .checked_add(token_value_usd)
                .ok_or_else(|| error!(PerpetualsError::MathOverflow))?;
        }

        Ok(aum_usd)
    }

    // --- Private helper methods ---

    /// Applies a price spread for entries (worse for trader) or exits (worse for trader).
    fn get_price(
        &self,
        oracle_price: &OraclePrice,
        side: &Side,
        spread_bps: u64,
        is_entry: bool,
    ) -> Result<OraclePrice> {
        self.apply_spread(oracle_price, spread_bps, self.should_increase_price(side, is_entry))
    }

    fn should_increase_price(&self, side: &Side, is_entry: bool) -> bool {
        match side {
            Side::Long => is_entry,   // Longs pay more on entry, get less on exit
            Side::Short => !is_entry, // Shorts pay less on entry, get more on exit
            Side::None => false,
        }
    }

    fn apply_spread(
        &self,
        oracle_price: &OraclePrice,
        spread_bps: u64,
        increase: bool,
    ) -> Result<OraclePrice> {
        if spread_bps == 0 {
            return Ok(oracle_price.clone());
        }

        let spread_amount = math::checked_as_u64(math::checked_decimal_mul(
            oracle_price.price as u128,
            0,
            spread_bps as u128,
            math::BPS_DECIMALS,
            0,
        )?)?;

        let adjusted_price = if increase {
            math::checked_add(oracle_price.price, spread_amount)?
        } else {
            oracle_price.price.saturating_sub(spread_amount)
        };

        Ok(OraclePrice {
            price: adjusted_price,
            exponent: oracle_price.exponent,
        })
    }

    fn get_price_spread(&self, custody: &Custody, is_entry: bool) -> Result<u64> {
        if is_entry {
            Ok(custody.pricing.trade_spread_max)
        } else {
            Ok(custody.pricing.trade_spread_min)
        }
    }

    /// Calculates fee amount from a USD amount and fee rate in BPS.
    fn get_fee_amount(&self, amount_usd: u64, fee_bps: u64) -> Result<u64> {
        if fee_bps == 0 || amount_usd == 0 {
            return Ok(0);
        }
        math::checked_as_u64(math::checked_decimal_mul(
            amount_usd as u128,
            0,
            fee_bps as u128,
            math::BPS_DECIMALS,
            0,
        )?)
    }

    /// Calculates the new ratio of a custody after adding/removing tokens.
    fn get_new_ratio(
        &self,
        token_id: usize,
        custody_value_usd: u64,
        total_pool_usd: u128,
    ) -> Result<u64> {
        if total_pool_usd == 0 {
            return Ok(0);
        }
        math::checked_as_u64(math::checked_decimal_div(
            custody_value_usd as u128,
            math::USD_DECIMALS,
            total_pool_usd,
            math::USD_DECIMALS,
            math::BPS_DECIMALS,
        )?)
    }

    /// Returns the current ratio of a custody in the pool.
    fn get_current_ratio(
        &self,
        custody_value_usd: u64,
        total_pool_usd: u128,
    ) -> Result<u64> {
        if total_pool_usd == 0 {
            return Ok(0);
        }
        math::checked_as_u64(math::checked_decimal_div(
            custody_value_usd as u128,
            math::USD_DECIMALS,
            total_pool_usd,
            math::USD_DECIMALS,
            math::BPS_DECIMALS,
        )?)
    }
}

