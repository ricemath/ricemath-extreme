//! Return levels of the GEV distribution (block maxima) and of the GPD distribution
//! (exceedances over a threshold).
//!
//! Row `RETURN-LEVELS`; validation is in `tests/return_level.rs` and the public
//! contract is in `spec/return_level.yaml`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn gev_return_level<T: Float>(period: T, loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_return_level<T: Float>(period: T, rate: T, threshold: T, scale: T, shape: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `gev_return_level`: the level that a block maximum passes with the probability
//! `1 / period` (the quantile at `1 - 1 / period`, without the rounding of `1 - 1 / period`).
//! Inputs, in this order: `period` finite and greater than 1 (else `InvalidInput "period"`),
//! then `crate::error::check_params(loc, scale, shape)`. Method:
//!
//! ```text
//! y = -ln_1p(-1 / period),  ly = ln(y),  level = loc + scale * (-ly * exprel(-xi * ly))
//! ```
//!
//! `gpd_return_level`: the level that one of `period` observations passes on average, for a
//! GPD of the exceedances over `threshold` with the rate of exceedance `rate` (the
//! probability that one observation is above the threshold; Coles calls the level the
//! m-observation return level). Inputs, in this order: `period` finite and greater than 0,
//! `rate` finite with `0 < rate <= 1`, `threshold` finite, `scale` finite and greater than
//! 0, `shape` finite (`InvalidInput` with the argument name). Method:
//!
//! ```text
//! m = period * rate;  m < 1: NoValue (the level is below the threshold)
//! lm = ln(m),  level = threshold + scale * (lm * exprel(xi * lm))     (= (m^xi - 1) / xi)
//! ```
//!
//! `exprel` is `crate::special::exprel`; each result goes through `crate::error::value`. The
//! textbook form `(m^xi - 1) / xi` loses its digits at `shape = 1e-12`: the fixture rows
//! reject it.

use crate::error::{Error, check_finite, check_params, check_positive, invalid, no_value, value};
use crate::float::Float;
use crate::special::exprel;

/// The GEV return level exceeded with probability `1 / period` in each block.
///
/// With `y = -ln_1p(-1 / period)` and `ly = ln(y)`, the level is
/// `loc + scale * (-ly * exprel(-shape * ly))`, where `exprel(v) = exp_m1(v) / v`
/// and `exprel(0) = 1`. This form is continuous at shape zero and avoids rounding
/// the upper-tail probability to one.
///
/// `period` must be finite and greater than one; `loc` and `shape` must be finite,
/// and `scale` must be finite and positive. Inputs are checked in argument order.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the first invalid argument's name, or
/// [`Error::NoValue`] when the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_extreme::return_level::gev_return_level;
/// // At shape one, the level for period two is 1 / ln(2) - 1.
/// let level = gev_return_level(2.0_f64, 0.0, 1.0, 1.0).unwrap();
/// assert!((level - (1.0 / core::f64::consts::LN_2 - 1.0)).abs() < 1e-15);
/// ```
pub fn gev_return_level<T: Float>(period: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    if !period.is_finite() || period <= T::ONE {
        return Err(invalid("period", "must be finite and greater than 1"));
    }
    check_params(loc, scale, shape)?;
    let y = -(-T::ONE / period).ln_1p();
    let ly = y.ln();
    value(loc + scale * (-ly * exprel(-shape * ly)))
}

/// The GPD return level for `period` observations with exceedance probability `rate`.
///
/// With `m = period * rate` and `lm = ln(m)`, the level is
/// `threshold + scale * (lm * exprel(shape * lm))`, where
/// `exprel(v) = exp_m1(v) / v` and `exprel(0) = 1`. The form is continuous at
/// shape zero, and the level equals `threshold` when `m = 1`.
///
/// `period` must be finite and positive, `rate` finite in `(0, 1]`, `threshold`
/// and `shape` finite, and `scale` finite and positive. Inputs are checked in
/// argument order.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the first invalid argument's name.
/// Returns [`Error::NoValue`] if `period * rate < 1` (the level is below the
/// threshold), or if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_extreme::return_level::gpd_return_level;
/// // One expected exceedance gives exactly the threshold.
/// let level = gpd_return_level(4.0_f64, 0.25, 2.0, 1.5, 0.4).unwrap();
/// assert_eq!(level.to_bits(), 2.0_f64.to_bits());
/// ```
pub fn gpd_return_level<T: Float>(
    period: T,
    rate: T,
    threshold: T,
    scale: T,
    shape: T,
) -> Result<T, Error> {
    check_positive("period", period)?;
    if !rate.is_finite() || rate <= T::ZERO || rate > T::ONE {
        return Err(invalid(
            "rate",
            "must be finite, greater than 0 and at most 1",
        ));
    }
    check_finite("threshold", threshold)?;
    check_positive("scale", scale)?;
    check_finite("shape", shape)?;
    let m = period * rate;
    if m < T::ONE {
        return Err(no_value("the level is below the threshold"));
    }
    let lm = m.ln();
    value(threshold + scale * (lm * exprel(shape * lm)))
}
