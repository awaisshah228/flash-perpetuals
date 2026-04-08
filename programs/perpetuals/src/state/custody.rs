//! Custody state and logic for Flash Trade Perpetuals.

#[allow(unused_imports)]
use {
    crate::{
        error::PerpetualsError,
        math,
        state::types::{
            Assets, BorrowRateState, Fees, FeesMode, FeesStats, OraclePrice,
            Permissions, PositionStats, RatioFees, Side,
        },
        state::params::{BorrowRateParams, OracleParams, PricingParams},
    },
    anchor_lang::prelude::*,
};

impl super::Custody {
    pub const LEN: usize = 8 + // discriminator
        32 + // pool
        32 + // mint
        32 + // token_account
        1 +  // decimals
        1 +  // is_stable
        1 +  // depeg_adjustment
        1 +  // is_virtual
        1 +  // inverse_price
        std::mem::size_of::<OracleParams>() +
        std::mem::size_of::<PricingParams>() +
        std::mem::size_of::<Permissions>() +
        std::mem::size_of::<Fees>() +
        std::mem::size_of::<BorrowRateParams>() +
        8 +  // token_amount_multiplier
        std::mem::size_of::<Assets>() +
        std::mem::size_of::<FeesStats>() +
        std::mem::size_of::<BorrowRateState>() +
        1 +  // bump
        1 +  // token_account_bump
        1 +  // token22
        1 +  // uid
        8 +  // reserved_amount
        8 +  // min_reserve_usd
        8 +  // limit_price_buffer_bps
        32;  // padding

    /// Validates custody configuration parameters.
    pub fn validate(&self) -> Result<()> {
        // Borrow rate params validation
        require!(
            self.borrow_rate.optimal_utilization <= math::RATE_POWER as u64,
            PerpetualsError::InvalidCustodyConfig
        );

        // Fee validation
        self.validate_fees(&self.fees)?;

        Ok(())
    }

    fn validate_fees(&self, fees: &Fees) -> Result<()> {
        self.validate_ratio_fees(&fees.swap_in)?;
        self.validate_ratio_fees(&fees.swap_out)?;
        self.validate_ratio_fees(&fees.stable_swap_in)?;
        self.validate_ratio_fees(&fees.stable_swap_out)?;
        self.validate_ratio_fees(&fees.add_liquidity)?;
        self.validate_ratio_fees(&fees.remove_liquidity)?;

        require!(
            fees.open_position <= math::BPS_POWER as u64,
            PerpetualsError::InvalidCustodyConfig
        );
        require!(
            fees.close_position <= math::BPS_POWER as u64,
            PerpetualsError::InvalidCustodyConfig
        );

        Ok(())
    }

    fn validate_ratio_fees(&self, ratio_fees: &RatioFees) -> Result<()> {
        require!(
            ratio_fees.min_fee <= ratio_fees.target_fee
                && ratio_fees.target_fee <= ratio_fees.max_fee,
            PerpetualsError::InvalidCustodyConfig
        );
        require!(
            ratio_fees.max_fee <= math::BPS_POWER as u64,
            PerpetualsError::InvalidCustodyConfig
        );
        Ok(())
    }

    /// Locks funds in the custody's assets (increases locked amount).
    pub fn lock_funds(&mut self, amount: u64) -> Result<()> {
        self.assets.locked = math::checked_add(self.assets.locked, amount)?;
        Ok(())
    }

    /// Unlocks funds in the custody's assets (decreases locked amount).
    pub fn unlock_funds(&mut self, amount: u64) -> Result<()> {
        self.assets.locked = self.assets.locked.saturating_sub(amount);
        Ok(())
    }

    /// Calculates the interest (borrow fee) amount in USD for a given position.
    /// Uses the difference between current cumulative interest and the position's snapshot.
    pub fn get_interest_amount_usd(
        &self,
        position_size_usd: u64,
        cumulative_interest_snapshot: u128,
    ) -> Result<u64> {
        if position_size_usd == 0 {
            return Ok(0);
        }

        let cumulative_interest = self.get_cumulative_interest()?;
        if cumulative_interest <= cumulative_interest_snapshot {
            return Ok(0);
        }

        let diff = cumulative_interest
            .checked_sub(cumulative_interest_snapshot)
            .ok_or_else(|| error!(PerpetualsError::MathOverflow))?;

        math::checked_as_u64(math::checked_decimal_mul(
            position_size_usd as u128,
            0,
            diff,
            math::RATE_DECIMALS,
            math::USD_DECIMALS,
        )?)
    }

    /// Returns the current cumulative interest rate.
    pub fn get_cumulative_interest(&self) -> Result<u128> {
        Ok(self.borrow_rate_state.cumulative_lock_fee)
    }

    /// Updates the borrow rate based on current utilization.
    /// Uses a two-slope interest rate model:
    ///   - Below optimal utilization: base_rate + slope1 * (utilization / optimal)
    ///   - Above optimal utilization: base_rate + slope1 + slope2 * ((utilization - optimal) / (1 - optimal))
    pub fn update_borrow_rate(&mut self, cur_time: i64) -> Result<()> {
        let last_update = self.borrow_rate_state.last_update;
        if last_update == 0 || cur_time <= last_update {
            self.borrow_rate_state.last_update = cur_time;
            return Ok(());
        }

        let time_diff = (cur_time - last_update) as u64;

        // Calculate utilization: locked / owned
        let utilization = if self.assets.owned == 0 {
            0u128
        } else {
            math::checked_decimal_div(
                self.assets.locked as u128,
                0,
                self.assets.owned as u128,
                0,
                math::RATE_DECIMALS,
            )?
        };

        let optimal = self.borrow_rate.optimal_utilization as u128;
        let optimal_rate = optimal * math::RATE_POWER / math::BPS_POWER;

        let hourly_rate = if utilization <= optimal_rate {
            if optimal_rate == 0 {
                self.borrow_rate.base_rate as u128
            } else {
                let base = self.borrow_rate.base_rate as u128;
                let slope1_component = math::checked_decimal_mul(
                    self.borrow_rate.slope1 as u128,
                    math::RATE_DECIMALS,
                    utilization,
                    math::RATE_DECIMALS,
                    math::RATE_DECIMALS,
                )?;
                let slope1_adjusted = math::checked_decimal_div(
                    slope1_component,
                    math::RATE_DECIMALS,
                    optimal_rate,
                    math::RATE_DECIMALS,
                    math::RATE_DECIMALS,
                )?;
                base.checked_add(slope1_adjusted)
                    .ok_or_else(|| error!(PerpetualsError::MathOverflow))?
            }
        } else {
            let base = self.borrow_rate.base_rate as u128;
            let slope1 = self.borrow_rate.slope1 as u128;

            let excess = utilization
                .checked_sub(optimal_rate)
                .ok_or_else(|| error!(PerpetualsError::MathOverflow))?;
            let remaining = math::RATE_POWER
                .checked_sub(optimal_rate)
                .ok_or_else(|| error!(PerpetualsError::MathOverflow))?;

            let slope2_component = if remaining == 0 {
                0u128
            } else {
                let s2 = math::checked_decimal_mul(
                    self.borrow_rate.slope2 as u128,
                    math::RATE_DECIMALS,
                    excess,
                    math::RATE_DECIMALS,
                    math::RATE_DECIMALS,
                )?;
                math::checked_decimal_div(
                    s2,
                    math::RATE_DECIMALS,
                    remaining,
                    math::RATE_DECIMALS,
                    math::RATE_DECIMALS,
                )?
            };

            base.checked_add(slope1)
                .and_then(|v| v.checked_add(slope2_component))
                .ok_or_else(|| error!(PerpetualsError::MathOverflow))?
        };

        // Convert hourly rate to per-second and apply to time_diff
        // hourly_rate is in RATE_DECIMALS per hour (3600 seconds)
        let interest_increment = math::checked_decimal_mul(
            hourly_rate,
            math::RATE_DECIMALS,
            time_diff as u128,
            0,
            math::RATE_DECIMALS,
        )?;
        let interest_per_second = math::checked_decimal_div(
            interest_increment,
            math::RATE_DECIMALS,
            3600u128,
            0,
            math::RATE_DECIMALS,
        )?;

        self.borrow_rate_state.cumulative_lock_fee = self
            .borrow_rate_state
            .cumulative_lock_fee
            .checked_add(interest_per_second)
            .ok_or_else(|| error!(PerpetualsError::MathOverflow))?;

        self.borrow_rate_state.current_rate = math::checked_as_u64(hourly_rate)?;
        self.borrow_rate_state.last_update = cur_time;

        Ok(())
    }

    /// Returns the collective position stats for this custody.
    pub fn get_collective_position(&self, side: Side) -> PositionStats {
        // The collective position is tracked at the Market level in the new IDL.
        // This returns a default for backward compatibility.
        PositionStats::default()
    }

    /// Adds a position's contribution to the custody's tracked assets.
    pub fn add_position(
        &mut self,
        _side: &Side,
        collateral_amount: u64,
        locked_amount: u64,
    ) -> Result<()> {
        self.assets.collateral = math::checked_add(self.assets.collateral, collateral_amount)?;
        self.assets.locked = math::checked_add(self.assets.locked, locked_amount)?;
        Ok(())
    }

    /// Removes a position's contribution from the custody's tracked assets.
    pub fn remove_position(
        &mut self,
        _side: &Side,
        collateral_amount: u64,
        locked_amount: u64,
    ) -> Result<()> {
        self.assets.collateral = self.assets.collateral.saturating_sub(collateral_amount);
        self.assets.locked = self.assets.locked.saturating_sub(locked_amount);
        Ok(())
    }

    /// Adds collateral amount to the custody's tracked collateral.
    pub fn add_collateral(&mut self, collateral_amount: u64) -> Result<()> {
        self.assets.collateral = math::checked_add(self.assets.collateral, collateral_amount)?;
        Ok(())
    }

    /// Removes collateral amount from the custody's tracked collateral.
    pub fn remove_collateral(&mut self, collateral_amount: u64) -> Result<()> {
        self.assets.collateral = self.assets.collateral.saturating_sub(collateral_amount);
        Ok(())
    }
}

impl Fees {
    /// Returns the fee for a given ratio fee tier based on the mode and current/target ratios.
    pub fn get_fee(
        ratio_fees: &RatioFees,
        current_ratio: u64,
        target_ratio: u64,
        mode: &FeesMode,
    ) -> Result<u64> {
        match mode {
            FeesMode::Fixed => Ok(ratio_fees.target_fee),
            FeesMode::Linear => {
                if target_ratio == 0 {
                    return Ok(ratio_fees.max_fee);
                }

                // If current ratio equals target, use target fee
                if current_ratio == target_ratio {
                    return Ok(ratio_fees.target_fee);
                }

                // If current ratio is below target, fee decreases (min_fee toward)
                if current_ratio < target_ratio {
                    let ratio_diff = target_ratio.saturating_sub(current_ratio);
                    let fee_range = ratio_fees.target_fee.saturating_sub(ratio_fees.min_fee);
                    let adjustment = math::checked_as_u64(math::checked_decimal_mul(
                        fee_range as u128,
                        0,
                        ratio_diff as u128,
                        0,
                        0,
                    )?)?;
                    let adjusted = math::checked_div(adjustment, target_ratio)?;
                    Ok(ratio_fees.target_fee.saturating_sub(adjusted).max(ratio_fees.min_fee))
                } else {
                    // Above target, fee increases (toward max_fee)
                    let ratio_diff = current_ratio.saturating_sub(target_ratio);
                    let max_ratio_excess = math::BPS_POWER as u64 - target_ratio;
                    if max_ratio_excess == 0 {
                        return Ok(ratio_fees.max_fee);
                    }
                    let fee_range = ratio_fees.max_fee.saturating_sub(ratio_fees.target_fee);
                    let adjustment = math::checked_as_u64(math::checked_decimal_mul(
                        fee_range as u128,
                        0,
                        ratio_diff as u128,
                        0,
                        0,
                    )?)?;
                    let adjusted = math::checked_div(adjustment, max_ratio_excess)?;
                    Ok(ratio_fees.target_fee.saturating_add(adjusted).min(ratio_fees.max_fee))
                }
            }
        }
    }
}

impl BorrowRateParams {
    pub fn validate(&self) -> Result<()> {
        require!(
            self.optimal_utilization <= math::RATE_POWER as u64,
            PerpetualsError::InvalidCustodyConfig
        );
        Ok(())
    }
}

impl Assets {
    /// Returns available (unlocked) token amount.
    pub fn available(&self) -> u64 {
        self.owned.saturating_sub(self.locked)
    }
}
