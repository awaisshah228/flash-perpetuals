//! Oracle module for Flash Trade Perpetuals.

use {
    crate::{
        error::PerpetualsError,
        math,
        state::types::{OraclePrice, OracleType},
        state::params::OracleParams,
    },
    anchor_lang::prelude::*,
};

impl OraclePrice {
    pub fn new(price: u64, exponent: i32) -> Self {
        Self { price, exponent }
    }

    pub fn new_from_oracle(
        oracle_account: &AccountInfo,
        oracle_params: &OracleParams,
        cur_time: i64,
        use_ema: bool,
    ) -> Result<Self> {
        match oracle_params.oracle_type {
            OracleType::None => Ok(OraclePrice {
                price: 0,
                exponent: 0,
            }),
            OracleType::Custom => {
                Self::get_custom_price(oracle_account, oracle_params, cur_time, use_ema)
            }
            OracleType::Pyth => {
                Self::get_pyth_price(oracle_account, oracle_params, cur_time, use_ema)
            }
        }
    }

    /// Returns the USD value of a given token amount at this oracle price.
    /// amount is in token units (with token_decimals).
    /// Returns value in USD with math::USD_DECIMALS precision.
    pub fn get_asset_amount_usd(&self, token_amount: u64, token_decimals: u8) -> Result<u64> {
        if token_amount == 0 || self.price == 0 {
            return Ok(0);
        }
        math::checked_as_u64(math::checked_decimal_mul(
            token_amount as u128,
            token_decimals,
            self.price as u128,
            self.exponent.unsigned_abs() as u8,
            math::USD_DECIMALS,
        )?)
    }

    /// Returns the token amount for a given USD value at this oracle price.
    /// usd_amount is in USD units with math::USD_DECIMALS precision.
    /// Returns amount in token units (with token_decimals).
    pub fn get_token_amount(&self, usd_amount: u64, token_decimals: u8) -> Result<u64> {
        if usd_amount == 0 || self.price == 0 {
            return Ok(0);
        }
        math::checked_as_u64(math::checked_decimal_div(
            usd_amount as u128,
            math::USD_DECIMALS,
            self.price as u128,
            self.exponent.unsigned_abs() as u8,
            token_decimals,
        )?)
    }

    /// Normalizes two OraclePrices to the same exponent (the larger/less-negative one).
    pub fn normalize(&self, other: &OraclePrice) -> Result<(OraclePrice, OraclePrice)> {
        let target_exp = self.exponent.max(other.exponent);
        let price_a = math::scale_to_exponent(self.price, self.exponent, target_exp)?;
        let price_b = math::scale_to_exponent(other.price, other.exponent, target_exp)?;
        Ok((
            OraclePrice {
                price: price_a,
                exponent: target_exp,
            },
            OraclePrice {
                price: price_b,
                exponent: target_exp,
            },
        ))
    }

    /// Divides this price by another (same exponent), returning result with output_exponent.
    pub fn checked_div(&self, other: &OraclePrice, output_exponent: i32) -> Result<OraclePrice> {
        if other.price == 0 {
            msg!("Error: OraclePrice division by zero");
            return err!(PerpetualsError::MathOverflow);
        }
        let (a, b) = self.normalize(other)?;
        let exp_unsigned = output_exponent.unsigned_abs() as u8;
        let result_price = math::checked_as_u64(math::checked_decimal_div(
            a.price as u128,
            0,
            b.price as u128,
            0,
            exp_unsigned,
        )?)?;
        Ok(OraclePrice {
            price: result_price,
            exponent: output_exponent,
        })
    }

    /// Multiplies this price by another, returning result with output_exponent.
    pub fn checked_mul(&self, other: &OraclePrice, output_exponent: i32) -> Result<OraclePrice> {
        let a_exp = self.exponent.unsigned_abs() as u8;
        let b_exp = other.exponent.unsigned_abs() as u8;
        let out_exp = output_exponent.unsigned_abs() as u8;
        let result_price = math::checked_as_u64(math::checked_decimal_mul(
            self.price as u128,
            a_exp,
            other.price as u128,
            b_exp,
            out_exp,
        )?)?;
        Ok(OraclePrice {
            price: result_price,
            exponent: output_exponent,
        })
    }

    /// Scales this price to a different exponent.
    pub fn scale_to_exponent(&self, target_exponent: i32) -> Result<OraclePrice> {
        Ok(OraclePrice {
            price: math::scale_to_exponent(self.price, self.exponent, target_exponent)?,
            exponent: target_exponent,
        })
    }

    /// Converts to f64 for display or logging.
    pub fn checked_as_f64(&self) -> Result<f64> {
        math::checked_float_div(
            self.price as f64,
            math::checked_powi(10.0, self.exponent.abs())?,
        )
    }

    /// Returns a test/custom price from a CustomOracle account (analogous to old TestOracle).
    pub fn get_custom_price(
        oracle_account: &AccountInfo,
        oracle_params: &OracleParams,
        cur_time: i64,
        use_ema: bool,
    ) -> Result<OraclePrice> {
        if oracle_account.data_is_empty() {
            return err!(PerpetualsError::InvalidOracleAccount);
        }

        let data = oracle_account.try_borrow_data()?;
        // Skip the 8-byte Anchor discriminator
        if data.len() < 8 + 8 + 4 + 8 + 8 + 8 {
            return err!(PerpetualsError::InvalidOracleAccount);
        }

        // Manually deserialize CustomOracle fields after discriminator
        let d = &data[8..];
        let price_bytes: [u8; 8] = d[0..8].try_into().unwrap();
        let expo_bytes: [u8; 4] = d[8..12].try_into().unwrap();
        let conf_bytes: [u8; 8] = d[12..20].try_into().unwrap();
        let ema_bytes: [u8; 8] = d[20..28].try_into().unwrap();
        let publish_time_bytes: [u8; 8] = d[28..36].try_into().unwrap();

        let oracle_price_val = u64::from_le_bytes(price_bytes);
        let oracle_expo = i32::from_le_bytes(expo_bytes);
        let _oracle_conf = u64::from_le_bytes(conf_bytes);
        let oracle_ema = u64::from_le_bytes(ema_bytes);
        let oracle_publish_time = i64::from_le_bytes(publish_time_bytes);

        struct CustomOracleData {
            price: u64,
            expo: i32,
            ema: u64,
            publish_time: i64,
        }
        let custom_oracle = CustomOracleData {
            price: oracle_price_val,
            expo: oracle_expo,
            ema: oracle_ema,
            publish_time: oracle_publish_time,
        };

        let price = if use_ema && custom_oracle.ema > 0 {
            custom_oracle.ema
        } else {
            custom_oracle.price
        };

        if price == 0 {
            return err!(PerpetualsError::InvalidOraclePrice);
        }

        // Check staleness
        if oracle_params.max_price_age_sec > 0 && custom_oracle.publish_time > 0 {
            let age = cur_time.saturating_sub(custom_oracle.publish_time);
            if age > oracle_params.max_price_age_sec as i64 {
                return err!(PerpetualsError::StaleOraclePrice);
            }
        }

        Ok(OraclePrice {
            price,
            exponent: custom_oracle.expo,
        })
    }

    /// Reads Pyth price from the oracle account.
    pub fn get_pyth_price(
        oracle_account: &AccountInfo,
        oracle_params: &OracleParams,
        cur_time: i64,
        use_ema: bool,
    ) -> Result<OraclePrice> {
        // Pyth price account layout (v2):
        //   Bytes 0..3: magic number
        //   Bytes 4..7: version
        //   ...
        //   The key fields we need:
        //     offset 208: agg.price (i64)
        //     offset 216: agg.conf  (u64)
        //     offset 224: agg.status (u32)
        //     offset 232: agg.publish_time (i64, at offset ~240 area)
        //     offset 112: ema_price (i64)
        //     offset 120: ema_conf (u64)
        //     offset 20: exponent (i32)
        //
        // We use a robust approach reading the raw bytes.

        let data = oracle_account.try_borrow_data()?;

        if data.len() < 260 {
            return err!(PerpetualsError::InvalidOracleAccount);
        }

        // Magic number check: 0xa1b2c3d4
        let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
        if magic != 0xa1b2c3d4 {
            return err!(PerpetualsError::InvalidOracleAccount);
        }

        let exponent = i32::from_le_bytes(data[20..24].try_into().unwrap());

        // For Pyth, status must be Trading (1)
        let agg_status = u32::from_le_bytes(data[224..228].try_into().unwrap());
        if agg_status != 1 {
            return err!(PerpetualsError::InvalidOracleState);
        }

        let (raw_price, conf) = if use_ema {
            let ema_price = i64::from_le_bytes(data[112..120].try_into().unwrap());
            let ema_conf = u64::from_le_bytes(data[120..128].try_into().unwrap());
            (ema_price, ema_conf)
        } else {
            let agg_price = i64::from_le_bytes(data[208..216].try_into().unwrap());
            let agg_conf = u64::from_le_bytes(data[216..224].try_into().unwrap());
            (agg_price, agg_conf)
        };

        if raw_price <= 0 {
            return err!(PerpetualsError::InvalidOraclePrice);
        }
        let price = raw_price as u64;

        // Check confidence
        if oracle_params.max_conf_bps > 0 && price > 0 {
            let conf_bps = math::checked_div(
                conf.checked_mul(math::BPS_POWER as u64).ok_or_else(|| {
                    error!(PerpetualsError::MathOverflow)
                })?,
                price,
            )?;
            if conf_bps > oracle_params.max_conf_bps {
                return err!(PerpetualsError::OracleConfidenceOutOfBounds);
            }
        }

        // Publish time for staleness check
        let publish_time = i64::from_le_bytes(data[232..240].try_into().unwrap());
        if oracle_params.max_price_age_sec > 0 && publish_time > 0 {
            let age = cur_time.saturating_sub(publish_time);
            if age > oracle_params.max_price_age_sec as i64 {
                return err!(PerpetualsError::StaleOraclePrice);
            }
        }

        // Pyth uses negative exponents (e.g. -8). We store as positive price with negative exponent.
        Ok(OraclePrice {
            price,
            exponent,
        })
    }

    /// Gets the USD value of an asset amount using this price (returns u128 for large values).
    pub fn get_asset_value_usd(&self, asset_amount: u64, asset_decimals: u8) -> Result<u128> {
        if asset_amount == 0 || self.price == 0 {
            return Ok(0);
        }
        math::checked_decimal_mul(
            asset_amount as u128,
            asset_decimals,
            self.price as u128,
            self.exponent.unsigned_abs() as u8,
            math::USD_DECIMALS,
        )
    }
}

impl PartialOrd for OraclePrice {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self.exponent == other.exponent {
            self.price.partial_cmp(&other.price)
        } else {
            // Normalize both to the same exponent before comparing
            let target_exp = self.exponent.max(other.exponent);
            let a = math::scale_to_exponent(self.price, self.exponent, target_exp).ok()?;
            let b = math::scale_to_exponent(other.price, other.exponent, target_exp).ok()?;
            a.partial_cmp(&b)
        }
    }
}
