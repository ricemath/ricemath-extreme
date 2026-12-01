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
/// # Usage
///
/// Score supplied GEV parameters against a sample; use [`crate::gev_fit_mle`] to estimate parameters.
/// `data` contains at least one finite observation, in any order.
/// Data, finite `loc` and finite positive `scale` share one unit; finite `shape` is unitless.
/// Each observation must satisfy `1 + shape * z > 0`, where `z = (x - loc) / scale`.
/// Use block maxima with consistent block durations; this sums natural log densities, not probabilities.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonfinite data, nonfinite `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] for an observation outside the support, nonfinite standardized data, or a nonfinite sum.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_log_likelihood;
/// // Each Gumbel observation at the mode contributes exactly -1.
/// assert_eq!(gev_log_likelihood(&[0.0_f64, 0.0], 0.0, 1.0, 0.0).unwrap(), -2.0);
/// ```
///
/// # See also
///
/// [`crate::gev_ln_pdf`] evaluates one log density.
/// [`crate::gev_fit_mle`] estimates parameters from the sample.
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
/// # Usage
///
/// Score supplied GPD parameters against a sample; use [`crate::gpd_fit_mle`] to estimate parameters.
/// `data` contains at least one finite observation, in any order.
/// Data, finite `threshold` and finite positive `scale` share one unit; finite `shape` is unitless.
/// Each observation must satisfy `z >= 0` and `1 + shape * z > 0`, where `z = (x - threshold) / scale`.
/// Pass observations in original units, not excesses already shifted by the threshold.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonfinite data, nonfinite `threshold`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] for an observation outside the support, nonfinite standardized data, or a nonfinite sum.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_log_likelihood;
/// // Unit exponential: the log-likelihood is minus the sum of the observations.
/// assert_eq!(gpd_log_likelihood(&[0.0_f64, 1.0, 2.0], 0.0, 1.0, 0.0).unwrap(), -3.0);
/// ```
///
/// # See also
///
/// [`crate::gpd_ln_pdf`] evaluates one log density.
/// [`crate::gpd_fit_mle`] estimates parameters from the sample.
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
