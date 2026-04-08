//! Market state for Flash Trade Perpetuals.

use {
    crate::error::PerpetualsError,
    anchor_lang::prelude::*,
};

impl super::Market {
    pub const LEN: usize = 8 + // discriminator
        32 + // pool
        32 + // target_custody
        32 + // collateral_custody
        1 +  // side (enum)
        1 +  // correlation
        8 +  // max_payoff_bps
        4 +  // permissions (MarketPermissions: 4 bools)
        8 +  // degen_exposure_usd
        std::mem::size_of::<super::PositionStats>() + // collective_position
        1 +  // target_custody_uid
        7 +  // padding
        1 +  // collateral_custody_uid
        7 +  // padding2
        1;   // bump

    /// Validates the market configuration.
    pub fn validate(&self) -> Result<()> {
        require!(
            self.pool != Pubkey::default(),
            PerpetualsError::InvalidMarketState
        );
        require!(
            self.target_custody != Pubkey::default(),
            PerpetualsError::InvalidMarketState
        );
        require!(
            self.collateral_custody != Pubkey::default(),
            PerpetualsError::InvalidMarketState
        );
        require!(
            self.side != super::Side::None,
            PerpetualsError::InvalidMarketState
        );
        require!(
            self.max_payoff_bps > 0,
            PerpetualsError::InvalidMarketState
        );
        Ok(())
    }
}
