//! Position state for Flash Trade Perpetuals.

use {
    crate::{error::PerpetualsError, math},
    anchor_lang::prelude::*,
};

impl super::Position {
    pub const LEN: usize = 8 + // discriminator
        32 + // owner
        32 + // market
        32 + // delegate
        8 +  // open_time
        8 +  // update_time
        (8 + 4) + // entry_price (OraclePrice)
        8 +  // size_amount
        8 +  // size_usd
        8 +  // locked_amount
        8 +  // locked_usd
        8 +  // price_impact_usd
        8 +  // collateral_usd
        8 +  // unsettled_value_usd
        8 +  // unsettled_fees_usd
        16 + // cumulative_lock_fee_snapshot
        8 +  // degen_size_usd
        (8 + 4) + // reference_price (OraclePrice)
        1 +  // is_active
        2 +  // buffer
        1 +  // price_impact_set
        1 +  // size_decimals
        1 +  // locked_decimals
        1 +  // collateral_decimals
        1 +  // bump
        8;   // padding

    /// Computes the initial leverage of the position (size_usd / collateral_usd).
    /// Returns leverage in BPS_POWER units (i.e., 10000 = 1x).
    pub fn get_initial_leverage(&self) -> Result<u64> {
        if self.collateral_usd == 0 {
            return Ok(0);
        }
        math::checked_as_u64(math::checked_decimal_div(
            self.size_usd as u128,
            0,
            self.collateral_usd as u128,
            0,
            math::BPS_DECIMALS,
        )?)
    }
}
