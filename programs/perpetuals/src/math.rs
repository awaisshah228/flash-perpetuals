//! Common math routines.
#![allow(dead_code)]

use {crate::error::PerpetualsError, anchor_lang::prelude::*, std::fmt::Display};

pub const BPS_DECIMALS: u8 = 4;
pub const BPS_POWER: u128 = 10u128.pow(BPS_DECIMALS as u32);
pub const PRICE_DECIMALS: u8 = 6;
pub const USD_DECIMALS: u8 = 6;
pub const LP_DECIMALS: u8 = 6;
pub const RATE_DECIMALS: u8 = 9;
pub const RATE_POWER: u128 = 10u128.pow(RATE_DECIMALS as u32);

pub fn checked_add<T>(arg1: T, arg2: T) -> Result<T>
where
    T: num_traits::PrimInt + Display,
{
    if let Some(res) = arg1.checked_add(&arg2) {
        Ok(res)
    } else {
        msg!("Error: Overflow in {} + {}", arg1, arg2);
        err!(PerpetualsError::MathOverflow)
    }
}

pub fn checked_sub<T>(arg1: T, arg2: T) -> Result<T>
where
    T: num_traits::PrimInt + Display,
{
    if let Some(res) = arg1.checked_sub(&arg2) {
        Ok(res)
    } else {
        msg!("Error: Overflow in {} - {}", arg1, arg2);
        err!(PerpetualsError::MathOverflow)
    }
}

pub fn checked_div<T>(arg1: T, arg2: T) -> Result<T>
where
    T: num_traits::PrimInt + Display,
{
    if let Some(res) = arg1.checked_div(&arg2) {
        Ok(res)
    } else {
        msg!("Error: Overflow in {} / {}", arg1, arg2);
        err!(PerpetualsError::MathOverflow)
    }
}

pub fn checked_float_div<T>(arg1: T, arg2: T) -> Result<T>
where
    T: num_traits::Float + Display,
{
    if arg2 == T::zero() {
        msg!("Error: Division by zero in {} / {}", arg1, arg2);
        return err!(PerpetualsError::MathOverflow);
    }
    let res = arg1 / arg2;
    if !res.is_finite() {
        msg!("Error: Overflow in {} / {}", arg1, arg2);
        err!(PerpetualsError::MathOverflow)
    } else {
        Ok(res)
    }
}

pub fn checked_ceil_div<T>(arg1: T, arg2: T) -> Result<T>
where
    T: num_traits::PrimInt + Display,
{
    if arg2 == T::zero() {
        msg!("Error: Division by zero in {} / {}", arg1, arg2);
        return err!(PerpetualsError::MathOverflow);
    }
    let res = arg1 / arg2;
    if arg1 % arg2 != T::zero() {
        checked_add(res, T::one())
    } else {
        Ok(res)
    }
}

pub fn checked_decimal_div(
    arg1: u128,
    arg1_decimals: u8,
    arg2: u128,
    arg2_decimals: u8,
    output_decimals: u8,
) -> Result<u128> {
    if arg2 == 0 {
        msg!("Error: Division by zero");
        return err!(PerpetualsError::MathOverflow);
    }
    if arg1 == 0 {
        return Ok(0);
    }
    let target_exponent = checked_add(arg1_decimals, output_decimals)?;
    if target_exponent >= arg2_decimals {
        let shift = 10u128
            .checked_pow((target_exponent - arg2_decimals) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal div shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        let numerator = arg1.checked_mul(shift).ok_or_else(|| {
            msg!("Error: Overflow in decimal div numerator");
            error!(PerpetualsError::MathOverflow)
        })?;
        checked_div(numerator, arg2)
    } else {
        let shift = 10u128
            .checked_pow((arg2_decimals - target_exponent) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal div shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        let denominator = arg2.checked_mul(shift).ok_or_else(|| {
            msg!("Error: Overflow in decimal div denominator");
            error!(PerpetualsError::MathOverflow)
        })?;
        checked_div(arg1, denominator)
    }
}

pub fn checked_decimal_ceil_div(
    arg1: u128,
    arg1_decimals: u8,
    arg2: u128,
    arg2_decimals: u8,
    output_decimals: u8,
) -> Result<u128> {
    if arg2 == 0 {
        msg!("Error: Division by zero");
        return err!(PerpetualsError::MathOverflow);
    }
    if arg1 == 0 {
        return Ok(0);
    }
    let target_exponent = checked_add(arg1_decimals, output_decimals)?;
    if target_exponent >= arg2_decimals {
        let shift = 10u128
            .checked_pow((target_exponent - arg2_decimals) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal ceil div shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        let numerator = arg1.checked_mul(shift).ok_or_else(|| {
            msg!("Error: Overflow in decimal ceil div numerator");
            error!(PerpetualsError::MathOverflow)
        })?;
        checked_ceil_div(numerator, arg2)
    } else {
        let shift = 10u128
            .checked_pow((arg2_decimals - target_exponent) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal ceil div shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        let denominator = arg2.checked_mul(shift).ok_or_else(|| {
            msg!("Error: Overflow in decimal ceil div denominator");
            error!(PerpetualsError::MathOverflow)
        })?;
        checked_ceil_div(arg1, denominator)
    }
}

pub fn checked_token_div(
    arg1: u64,
    arg2: u64,
    token_decimals: u8,
) -> Result<u64> {
    checked_as_u64(checked_decimal_div(
        arg1 as u128,
        0,
        arg2 as u128,
        0,
        token_decimals,
    )?)
}

pub fn checked_mul<T>(arg1: T, arg2: T) -> Result<T>
where
    T: num_traits::PrimInt + Display,
{
    if let Some(res) = arg1.checked_mul(&arg2) {
        Ok(res)
    } else {
        msg!("Error: Overflow in {} * {}", arg1, arg2);
        err!(PerpetualsError::MathOverflow)
    }
}

pub fn checked_float_mul<T>(arg1: T, arg2: T) -> Result<T>
where
    T: num_traits::Float + Display,
{
    let res = arg1 * arg2;
    if !res.is_finite() {
        msg!("Error: Overflow in {} * {}", arg1, arg2);
        err!(PerpetualsError::MathOverflow)
    } else {
        Ok(res)
    }
}

pub fn checked_decimal_mul(
    arg1: u128,
    arg1_decimals: u8,
    arg2: u128,
    arg2_decimals: u8,
    output_decimals: u8,
) -> Result<u128> {
    if arg1 == 0 || arg2 == 0 {
        return Ok(0);
    }
    let total_decimals = checked_add(arg1_decimals, arg2_decimals)?;
    let product = arg1.checked_mul(arg2).ok_or_else(|| {
        msg!("Error: Overflow in decimal mul");
        error!(PerpetualsError::MathOverflow)
    })?;
    if total_decimals >= output_decimals {
        let shift = 10u128
            .checked_pow((total_decimals - output_decimals) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal mul shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        checked_div(product, shift)
    } else {
        let shift = 10u128
            .checked_pow((output_decimals - total_decimals) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal mul shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        product.checked_mul(shift).ok_or_else(|| {
            msg!("Error: Overflow in decimal mul result");
            error!(PerpetualsError::MathOverflow)
        })
    }
}

pub fn checked_decimal_ceil_mul(
    arg1: u128,
    arg1_decimals: u8,
    arg2: u128,
    arg2_decimals: u8,
    output_decimals: u8,
) -> Result<u128> {
    if arg1 == 0 || arg2 == 0 {
        return Ok(0);
    }
    let total_decimals = checked_add(arg1_decimals, arg2_decimals)?;
    let product = arg1.checked_mul(arg2).ok_or_else(|| {
        msg!("Error: Overflow in decimal ceil mul");
        error!(PerpetualsError::MathOverflow)
    })?;
    if total_decimals >= output_decimals {
        let shift = 10u128
            .checked_pow((total_decimals - output_decimals) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal ceil mul shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        checked_ceil_div(product, shift)
    } else {
        let shift = 10u128
            .checked_pow((output_decimals - total_decimals) as u32)
            .ok_or_else(|| {
                msg!("Error: Overflow in decimal ceil mul shift");
                error!(PerpetualsError::MathOverflow)
            })?;
        product.checked_mul(shift).ok_or_else(|| {
            msg!("Error: Overflow in decimal ceil mul result");
            error!(PerpetualsError::MathOverflow)
        })
    }
}

pub fn checked_token_mul(
    arg1: u64,
    arg2: u64,
    token_decimals: u8,
) -> Result<u64> {
    checked_as_u64(checked_decimal_mul(
        arg1 as u128,
        token_decimals,
        arg2 as u128,
        token_decimals,
        token_decimals,
    )?)
}

pub fn checked_pow(arg: u128, exp: u32) -> Result<u128> {
    let res = arg.checked_pow(exp).ok_or_else(|| {
        msg!("Error: Overflow in {}^{}", arg, exp);
        error!(PerpetualsError::MathOverflow)
    })?;
    Ok(res)
}

pub fn checked_powf(base: f64, exp: f64) -> Result<f64> {
    let res = base.powf(exp);
    if res.is_finite() {
        Ok(res)
    } else {
        msg!("Error: Overflow in {}^{}", base, exp);
        err!(PerpetualsError::MathOverflow)
    }
}

pub fn checked_powi(base: f64, exp: i32) -> Result<f64> {
    let res = base.powi(exp);
    if res.is_finite() {
        Ok(res)
    } else {
        msg!("Error: Overflow in {}^{}", base, exp);
        err!(PerpetualsError::MathOverflow)
    }
}

pub fn checked_as_u64(arg: u128) -> Result<u64> {
    if arg > u64::MAX as u128 {
        msg!("Error: Overflow in cast {} to u64", arg);
        err!(PerpetualsError::MathOverflow)
    } else {
        Ok(arg as u64)
    }
}

pub fn checked_as_u128(arg: u64) -> Result<u128> {
    Ok(arg as u128)
}

/// Scales a value from one exponent to another.
/// For example: scale_to_exponent(1000, -3, -6) converts 1.000 to 0.001000 => 1000
/// Positive exponent means larger units, negative means smaller.
pub fn scale_to_exponent(
    amount: u64,
    current_exponent: i32,
    target_exponent: i32,
) -> Result<u64> {
    if current_exponent == target_exponent {
        return Ok(amount);
    }
    if current_exponent > target_exponent {
        let diff = (current_exponent - target_exponent) as u32;
        let multiplier = 10u64.checked_pow(diff).ok_or_else(|| {
            msg!("Error: Overflow in scale_to_exponent multiplier");
            error!(PerpetualsError::MathOverflow)
        })?;
        amount.checked_mul(multiplier).ok_or_else(|| {
            msg!("Error: Overflow in scale_to_exponent mul");
            error!(PerpetualsError::MathOverflow)
        })
    } else {
        let diff = (target_exponent - current_exponent) as u32;
        let divisor = 10u64.checked_pow(diff).ok_or_else(|| {
            msg!("Error: Overflow in scale_to_exponent divisor");
            error!(PerpetualsError::MathOverflow)
        })?;
        checked_div(amount, divisor)
    }
}

/// Converts a token amount to a UI display amount (f64).
/// E.g., 1_000_000 with 6 decimals => 1.0
pub fn to_ui_amount(amount: u64, decimals: u8) -> Result<f64> {
    let divisor = checked_powi(10.0, decimals as i32)?;
    checked_float_div(amount as f64, divisor)
}

/// Converts a UI display amount to a raw token amount.
/// E.g., 1.0 with 6 decimals => 1_000_000
pub fn to_token_amount(ui_amount: f64, decimals: u8) -> Result<u64> {
    let multiplier = checked_powi(10.0, decimals as i32)?;
    let res = checked_float_mul(ui_amount, multiplier)?;
    if res < 0.0 || res > u64::MAX as f64 {
        msg!("Error: Overflow in to_token_amount");
        err!(PerpetualsError::MathOverflow)
    } else {
        Ok(res as u64)
    }
}
