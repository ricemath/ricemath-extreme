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
    Error, check_data, check_finite, check_params, check_positive, invalid, no_value, value,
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
/// # Evaluation
/// Arithmetic uses the caller type (`f32` or `f64`); libm uses the matching width.
/// Method coefficients supplied as f64 are rounded to the caller type before use.
/// Units: data and location/threshold and scale in U; log likelihood depends on U.
/// Provenance: definitions in `spec/likelihood.yaml`; source text read status is recorded there.
/// ```
/// use ricemath_extreme::likelihood::gev_log_likelihood;
/// assert!(gev_log_likelihood::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
/// assert!(gev_log_likelihood::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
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
/// # Evaluation
/// Arithmetic uses the caller type (`f32` or `f64`); libm uses the matching width.
/// Method coefficients supplied as f64 are rounded to the caller type before use.
/// Units: data and location/threshold and scale in U; log likelihood depends on U.
/// Provenance: definitions in `spec/likelihood.yaml`; source text read status is recorded there.
/// ```
/// use ricemath_extreme::likelihood::gpd_log_likelihood;
/// assert!(gpd_log_likelihood::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
/// assert!(gpd_log_likelihood::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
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

/// The r-largest order statistics log-likelihood of blocks of `r` values, each descending.
///
/// # Usage
///
/// Score GEV parameters against the `r` largest values of each block; `data` holds the blocks one
/// after the other, each in descending order. With `r = 1` the value equals [`gev_log_likelihood`].
/// Data, `loc` and `scale` share one unit; `shape` is unitless.
/// Each value must satisfy `1 + shape * z > 0`, where `z = (x - loc) / scale`.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `r` when `r` is 0 or the length of `data` is not a nonzero
/// multiple of `r`; named `data` for a nonfinite value or a block not in descending order; named
/// `loc`, `scale` or `shape` for a bad parameter. [`Error::NoValue`] for a value outside the
/// support or a nonfinite sum.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::likelihood::gev_r_largest_log_likelihood;
/// // One Gumbel block with the values 1 and 0: -(1 + 0) - exp(-0) = -2.
/// let v = gev_r_largest_log_likelihood(&[1.0_f64, 0.0], 2, 0.0, 1.0, 0.0).unwrap();
/// assert_eq!(v, -2.0);
/// ```
///
/// # See also
///
/// [`gev_log_likelihood`] is the case `r = 1`.
/// [`point_process_log_likelihood`] is the model for exceedances.
/// # Evaluation
/// Arithmetic uses the caller type (`f32` or `f64`); libm uses the matching width.
/// Method coefficients supplied as f64 are rounded to the caller type before use.
/// Units: data, loc and scale in U; r counts values; log likelihood depends on U.
/// Provenance: definitions in `spec/rlargest_pp.yaml`; source text read status is recorded there.
/// ```
/// use ricemath_extreme::likelihood::gev_r_largest_log_likelihood;
/// assert!(gev_r_largest_log_likelihood::<f32>(&[1.0, 0.0], 2, 0.0, 1.0, 0.0).is_ok());
/// assert!(gev_r_largest_log_likelihood::<f64>(&[1.0, 0.0], 2, 0.0, 1.0, 0.0).is_ok());
/// ```
pub fn gev_r_largest_log_likelihood<T: Float>(
    data: &[T],
    r: usize,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error> {
    if r == 0 || data.is_empty() || data.len() % r != 0 {
        return Err(invalid(
            "r",
            "must be at least 1 and divide a nonzero length",
        ));
    }
    check_data(data, 1)?;
    for block in data.chunks(r) {
        if !block.windows(2).all(|w| matches!(w, [a, b] if a >= b)) {
            return Err(invalid("data", "each block must be in descending order"));
        }
    }
    check_params(loc, scale, shape)?;
    let log_scale = scale.ln();
    let mut sum = T::ZERO;
    for block in data.chunks(r) {
        let mut term = T::ZERO;
        let mut last = T::ZERO;
        for &x in block {
            let z = (x - loc) / scale;
            if !z.is_finite() {
                return Err(no_value("(x - loc) / scale is not finite"));
            }
            let u = shape * z;
            if u <= -T::ONE {
                return Err(no_value("a value is outside the GEV support"));
            }
            last = z * log1p_ratio(u);
            term = term + (-log_scale - (T::ONE + shape) * last);
        }
        sum = sum + (term - (-last).exp());
    }
    value(sum)
}

/// The point process log-likelihood of exceedances of a threshold over `blocks` blocks.
///
/// # Usage
///
/// Score GEV parameters against the values above `threshold` seen in `blocks` blocks
/// (for example years). `data` holds only the exceedances, in any order; it may be empty.
/// Data, `threshold`, `loc` and `scale` share one unit; `shape` is unitless.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `data` for a nonfinite value or a value not above `threshold`;
/// named `threshold`, `blocks` (finite, above 0), `loc`, `scale` or `shape` for a bad parameter.
/// [`Error::NoValue`] when the threshold or a value is outside the support, or the sum is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::likelihood::point_process_log_likelihood;
/// // No exceedance, Gumbel, threshold 0: minus blocks times exp(0) = -2.
/// let v = point_process_log_likelihood::<f64>(&[], 0.0, 2.0, 0.0, 1.0, 0.0).unwrap();
/// assert_eq!(v, -2.0);
/// ```
///
/// # See also
///
/// [`gev_r_largest_log_likelihood`] is the model for the largest values of each block.
/// [`gpd_log_likelihood`] ignores the rate of exceedances.
/// # Evaluation
/// Arithmetic uses the caller type (`f32` or `f64`); libm uses the matching width.
/// Method coefficients supplied as f64 are rounded to the caller type before use.
/// Units: data, threshold, loc, scale in U; exposure counts blocks; log likelihood depends on U.
/// Provenance: definitions in `spec/rlargest_pp.yaml`; source text read status is recorded there.
/// ```
/// use ricemath_extreme::likelihood::point_process_log_likelihood;
/// assert!(point_process_log_likelihood::<f32>(&[], 0.0, 2.0, 0.0, 1.0, 0.0).is_ok());
/// assert!(point_process_log_likelihood::<f64>(&[], 0.0, 2.0, 0.0, 1.0, 0.0).is_ok());
/// ```
pub fn point_process_log_likelihood<T: Float>(
    data: &[T],
    threshold: T,
    blocks: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error> {
    check_data(data, 0)?;
    check_finite("threshold", threshold)?;
    if !data.iter().all(|&x| x > threshold) {
        return Err(invalid("data", "each value must be above the threshold"));
    }
    check_positive("blocks", blocks)?;
    check_params(loc, scale, shape)?;
    let log_scale = scale.ln();
    let level = |x: T| -> Result<T, Error> {
        let z = (x - loc) / scale;
        if !z.is_finite() {
            return Err(no_value("(x - loc) / scale is not finite"));
        }
        let u = shape * z;
        if u <= -T::ONE {
            return Err(no_value("a value is outside the GEV support"));
        }
        Ok(z * log1p_ratio(u))
    };
    let mut sum = -blocks * (-level(threshold)?).exp();
    for &x in data {
        sum = sum + (-log_scale - (T::ONE + shape) * level(x)?);
    }
    value(sum)
}

/// First two derivatives of `ln(1 + u) / u`, including the removable limit.
fn ratio_derivatives<T: Float>(u: T, r: T) -> (T, T) {
    if u.abs() < T::HALF {
        // At |u| < 1/2, 80 terms leave less than 2^-70 in either derivative.
        let (mut first, mut second) = (T::ZERO, T::ZERO);
        let mut k = T::from_f64(80.0);
        for n in (1..=80).rev() {
            let sign = if n % 2 == 0 { T::ONE } else { -T::ONE };
            first = first * u + sign * k / (k + T::ONE);
            if n >= 2 {
                second = second * u + sign * k * (k - T::ONE) / (k + T::ONE);
            }
            k = k - T::ONE;
        }
        (first, second)
    } else {
        let inv = T::ONE / (T::ONE + u);
        let first = (inv - r) / u;
        (first, (-inv * inv - T::TWO * first) / u)
    }
}

/// Analytic derivatives in `(loc, scale, shape)`, summed in observation order.
fn derivatives<T: Float>(
    data: &[T],
    loc: T,
    scale: T,
    shape: T,
    gev: bool,
) -> Result<([T; 3], [[T; 3]; 3]), Error> {
    check_data(data, 1)?;
    check_finite(if gev { "loc" } else { "threshold" }, loc)?;
    check_positive("scale", scale)?;
    check_finite("shape", shape)?;
    let q = T::ONE / scale;
    let (mut score, mut info) = ([T::ZERO; 3], [[T::ZERO; 3]; 3]);
    for &x in data {
        let z = (x - loc) / scale;
        let u = shape * z;
        if !z.is_finite() || !u.is_finite() || u <= -T::ONE || (!gev && z < T::ZERO) {
            return Err(no_value(
                "an observation is outside the support or not finite",
            ));
        }
        let inv = T::ONE / (T::ONE + u);
        let r = log1p_ratio(u);
        let (rp, rpp) = ratio_derivatives(u, r);
        let l = z * r;
        let e = if gev { (-l).exp() } else { T::ZERO };
        let a = e - T::ONE - shape;
        let dl = [-q * inv, -z * q * inv, z * z * rp];
        let inv2 = inv * inv;
        let ms = q * q * inv2;
        let mx = q * z * inv2;
        let sx = q * z * 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 5638 bytes)
