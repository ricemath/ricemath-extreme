//! The log-likelihood of a sample under a GEV or a GPD distribution.
//!
//! Row `LOG-LIKELIHOOD`. Spec: `spec/likelihood.yaml`; tests: `tests/likelihood.rs`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn gev_log_likelihood<T: Float>(data: &[T], loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_log_likelihood<T: Float>(data: &[T], threshold: T, scale: T, shape: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`variant` is the sample; `a1 .. a3` are the parameters).
//!
//! Inputs, in this order: `crate::error::check_data(data, 1)` (any order of the data), then
//! the parameters: GEV `crate::error::check_params(loc, scale, shape)`; GPD `threshold`
//! finite (`InvalidInput "threshold"`), `scale` finite and greater than 0, `shape` finite.
//!
//! Method: the sum over the data of the log density, with `L_i` of `src/gev.rs` (GEV) or of
//! the GPD (`z_i = (x_i - threshold) / scale`, `L_i = z_i log1p_ratio(xi z_i)`):
//!
//! ```text
//! GEV: sum_i ( -ln(scale) - (1 + xi) L_i - exp(-L_i) )
//! GPD: sum_i ( -ln(scale) - (1 + xi) L_i )
//! ```
//!
//! An observation outside the support (GEV `1 + xi z_i <= 0`; GPD `z_i < 0` or
//! `1 + xi z_i <= 0`) gives `NoValue` (the likelihood is 0). Sum in the order of the data;
//! the result goes through `crate::error::value`. The bound of each row is
//! `256 eps scale`, and the scale holds the sum of the magnitudes of the terms (PLAN.md C9).

use crate::error::{
    Error, check_data, check_finite, check_params, check_positive, no_value, value,
};
use crate::float::Float;
use crate::special::log1p_ratio;

/// The GEV log-likelihood of a nonempty sample in any order.
///
/// Sums `-ln(scale) - (1 + shape) L - exp(-L)` in data order, where
/// `z = (x - loc) / scale` and `L = z * log1p_ratio(shape * z)` (equal to `z` at shape 0).
/// Every observation, `loc` and `shape` must be finite; `scale` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"data"`, `"loc"`, `"scale"` or `"shape"` for an
/// invalid input, checked in that order. [`Error::NoValue`] means an observation is outside
/// the open support `1 + shape * z > 0`, or the computation has no finite result.
///
/// # Example
///
/// ```
/// use ricemath_extreme::likelihood::gev_log_likelihood;
/// // Each Gumbel observation at the mode contributes exactly -1.
/// assert_eq!(gev_log_likelihood(&[0.0_f64, 0.0], 0.0, 1.0, 0.0).unwrap(), -2.0);
/// ```
pub fn gev_log_likelihood<T: Float>(data: &[T], loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_data(data, 1)?;
    check_params(loc, scale, shape)?;
    let log_scale = scale.ln();
    let mut sum = T::ZERO;
    for &x in data {
        let z = (x - loc) / scale;
        if !z.is_finite() {
            return Err(no_value("(x - loc) / scale is not finite"));
        }
        let u = shape * z;
        if u <= -T::ONE {
            return Err(no_value("an observation is outside the GEV support"));
        }
        let l = z * log1p_ratio(u);
        sum = sum + (-log_scale - (T::ONE + shape) * l - (-l).exp());
    }
    value(sum)
}

/// The GPD log-likelihood of a nonempty sample in any order, with a known threshold.
///
/// Sums `-ln(scale) - (1 + shape) L` in data order, where
/// `z = (x - threshold) / scale` and `L = z * log1p_ratio(shape * z)` (equal to `z` at shape 0).
/// Every observation, `threshold` and `shape` must be finite; `scale` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"data"`, `"threshold"`, `"scale"` or `"shape"` for
/// an invalid input, checked in that order. [`Error::NoValue`] means an observation is below
/// the threshold, violates `1 + shape * z > 0`, or the computation has no finite result.
///
/// # Example
///
/// ```
/// use ricemath_extreme::likelihood::gpd_log_likelihood;
/// // Unit exponential: the log-likelihood is minus the sum of the observations.
/// assert_eq!(gpd_log_likelihood(&[0.0_f64, 1.0, 2.0], 0.0, 1.0, 0.0).unwrap(), -3.0);
/// ```
pub fn gpd_log_likelihood<T: Float>(
    data: &[T],
    threshold: T,
    scale: T,
    shape: T,
) -> Result<T, Error> {
    check_data(data, 1)?;
    check_finite("threshold", threshold)?;
    check_positive("scale", scale)?;
    check_finite("shape", shape)?;
    let log_scale = scale.ln();
    let mut sum = T::ZERO;
    for &x in data {
        let z = (x - threshold) / scale;
        if !z.is_finite() {
            return Err(no_value("(x - threshold) / scale is not finite"));
        }
        let u = shape * z;
        if z < T::ZERO || u <= -T::ONE {
            return Err(no_value("an observation is outside the GPD support"));
        }
        let l = z * log1p_ratio(u);
        sum = sum + (-log_scale - (T::ONE + shape) * l);
    }
    value(sum)
}
