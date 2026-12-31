//! The L-moments `l1`, `l2`, `l3` and the L-skewness `t3` of the GEV and GPD
//! distributions.
//!
//! Row: `DISTRIBUTION-L-MOMENTS`. Spec: `spec/lmoments.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions `gev_l_moments`
//! and `gpd_l_moments`, one row for each field.
//!
//! With the shape `xi` of Coles and `a(c) = ln(c) * exprel(xi * ln(c))`
//! (`= (c^xi - 1) / xi`, and `ln(c)` at `xi = 0`; `exprel` is
//! `crate::special::exprel`):
//!
//! ```text
//! GEV: l1 = loc + scale * gamma_mean_term(xi)     (the mean)
//!      l2 = scale * exp(ln_gamma_1p(-xi)) * a(2)
//!      t3 = 2 a(3) / a(2) - 3,  l3 = t3 * l2
//! GPD: l1 = loc + scale / (1 - xi)
//!      l2 = scale / ((1 - xi) (2 - xi))
//!      t3 = (1 + xi) / (3 - xi),  l3 = t3 * l2
//! ```
//!
//! `gamma_mean_term` is `crate::moments::gamma_mean_term` and `ln_gamma_1p` is
//! `crate::special::ln_gamma_1p`. At `xi = 0` the GEV values are the Gumbel
//! values (`l2 = scale ln 2`, `t3 = 2 ln 3 / ln 2 - 3`). The textbook form
//! `(1 - 2^-k) Gamma(1 + k) / k` (Hosking's `k = -xi`) loses its digits at
//! `|xi| = 1e-8`; `a(c)` does not. `shape >= 1` has no finite mean. Each field
//! goes through `crate::error::value`.

use crate::error::{Error, check_params, no_value, value};
use crate::float::Float;
use crate::moments::gamma_mean_term;
use crate::special::{exprel, ln_gamma_1p};
use crate::types::LMoments;

/// `a(c) = ln(c) * exprel(xi * ln(c))` for `c > 1`: `(c^xi - 1) / xi`, and `ln(c)` at 0.
fn a_term<T: Float>(xi: T, c: T) -> T {
    let ln_c = c.ln();
    ln_c * exprel(xi * ln_c)
}

/// The GEV L-kurtosis numerator divided by `a(2)`, expanded for `|shape| <= 1`.
///
/// Expand each `a(c)` before subtracting, so the small numerator is never
/// formed from three full exponential terms. With `|shape ln(4)| <= ln(4)`,
/// the omitted terms after degree 23 contribute less than 3e-21 to the ratio.
fn gev_l_kurtosis_series<T: Float>(shape: T) -> T {
    let ln2 = T::TWO.ln();
    let ln3 = T::from_f64(3.0).ln();
    let ln4 = T::TWO * ln2;
    let first_coefficient = T::from_f64(6.0 * libm::log(2.0) - 10.0 * libm::log(1.5));
    let mut numerator = first_coefficient;
    let mut shape_power = T::ONE;
    let mut factorial = T::ONE;
    let mut ln2_power = ln2;
    let mut ln3_power = ln3;
    let mut ln4_power = ln4;
    let mut n = T::TWO;
    for _ in 2..=24 {
        shape_power = shape_power * shape;
        factorial = factorial * n;
        ln2_power = ln2_power * ln2;
        ln3_power = ln3_power * ln3;
        ln4_power = ln4_power * ln4;
        let coefficient = T::from_f64(5.0) * ln4_power - T::from_f64(10.0) * ln3_power
            + T::from_f64(6.0) * ln2_power;
        numerator = numerator + shape_power * coefficient / factorial;
        n = n + T::ONE;
    }
    numerator / a_term(shape, T::TWO)
}

/// Builds [`LMoments`] after checking that each field is a finite value.
fn moments_of<T: Float>(l1: T, l2: T, t3: T) -> Result<LMoments<T>, Error> {
    let l2 = value(l2)?;
    let t3 = value(t3)?;
    Ok(LMoments {
        l1: value(l1)?,
        l2,
        l3: value(t3 * l2)?,
        t3,
    })
}

/// Gives the L-moments of a GEV curve: the centre, the spread and the lopsidedness. Use it to compare a curve with the L-moments of your data.
///
/// The L-moments `l1`, `l2`, `l3` and the L-skewness `t3` of the GEV distribution.
///
/// # Usage
///
/// Compute population L-moments from GEV parameters; use [`crate::sample_l_moments`] for sorted observations.
/// `loc` is finite and `scale` is finite and positive, both in the data unit.
/// `shape` is finite and unitless; finite L-moments require `shape < 1`.
/// The returned `l1`, `l2` and `l3` have the data unit; `t3` is unitless.
/// Do not confuse `l2` with variance or `t3` with ordinary skewness; shape zero is supported.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] for `shape >= 1` (infinite mean) or any nonfinite computed field.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_l_moments;
/// // Gumbel: l2 = ln 2, within 8 eps.
/// let m = gev_l_moments(0.0_f64, 1.0, 0.0).unwrap();
/// let ln2 = core::f64::consts::LN_2;
/// assert!((m.l2 - ln2).abs() <= 8.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`sample_l_moments`](crate::sample::sample_l_moments) gives the same four numbers for your data, and [`gev_fit_pwm`](crate::pwm_fit::gev_fit_pwm) finds the curve whose [L-moments](https://en.wikipedia.org/wiki/L-moment) match them. [`gev_mean`](crate::moments::gev_mean) gives only the mean, which is `l1`. [`gev_l_kurtosis`] adds the fourth number. [`gpd_l_moments`] is the twin for values above a threshold.
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/lmoments.md#gev_l_moments`
/// <!-- end references -->
/// # See also
///
/// [`crate::gev_mean`] returns only the mean, equal to l1.
/// [`crate::sample_l_moments`] estimates L-moments from sorted data.
/// [`crate::gev_fit_pwm`] fits parameters using sample L-moments.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: loc, scale, l1, l2, l3 in U; shape and t3 dimensionless. Provenance: `spec/lmoments.yaml` (read status there).
///
///     use ricemath_extreme::lmoments::gev_l_moments; assert!(gev_l_moments::<f32>(0.0, 1.0, 0.0).is_ok()); assert!(gev_l_moments::<f64>(0.0, 1.0, 0.0).is_ok());
pub fn gev_l_moments<T: Float>(loc: T, scale: T, shape: T) -> Result<LMoments<T>, Error> {
    check_params(loc, scale, shape)?;
    if shape >= T::ONE {
        return Err(no_value("the L-moments are infinite for shape >= 1"));
    }
    let three = T::from_f64(3.0);
    let a2 = a_term(shape, T::TWO);
    let a3 = a_term(shape, three);
    let l1 = loc + scale * gamma_mean_term(shape);
    let l2 = scale * ln_gamma_1p(-shape).exp() * a2;
    let t3 = T::TWO * a3 / a2 - three;
    moments_of(l1, l2, t3)
}

/// Gives the L-moments of a GPD curve: the centre, the spread and the lopsidedness. Use it to compare a curve with the L-moments of your data.
///
/// The L-moments `l1`, `l2`, `l3` and the L-skewness `t3` of the GPD distribution.
///
/// # Usage
///
/// Compute population L-moments from GPD parameters; use [`crate::sample_l_moments`] for sorted observations.
/// `loc` is finite and `scale` is finite and positive, both in the data unit.
/// `shape` is finite and unitless; finite L-moments require `shape < 1`.
/// The returned `l1`, `l2` and `l3` have the data unit; `t3` is unitless.
/// Do not confuse `l2` with variance or `t3` with ordinary skewness; shape zero is supported.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] for `shape >= 1` (infinite mean) or any nonfinite computed field.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_l_moments;
/// // Shape -1, location 0, scale 6: l1 = 3, l2 = 1, t3 = 0, l3 = 0.
/// let m = gpd_l_moments(0.0_f64, 6.0, -1.0).unwrap();
/// assert_eq!(m.l1.to_bits(), 3.0_f64.to_bits());
/// assert_eq!(m.l2.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(m.t3.to_bits(), 0.0_f64.to_bits());
/// assert_eq!(m.l3.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`sample_l_moments`](crate::sample::sample_l_moments) gives the same four numbers for your data, and [`gpd_fit_pwm`](crate::pwm_fit::gpd_fit_pwm) finds the curve whose [L-moments](https://en.wikipedia.org/wiki/L-moment) match them. [`gpd_mean`](crate::moments::gpd_mean) gives only the mean, which is `l1`. [`gpd_l_kurtosis`] adds the fourth number. [`gev_l_moments`] is the twin for block maxima.
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/lmoments.md#gpd_l_moments`
/// <!-- end references -->
/// # See also
///
/// [`crate::gpd_mean`] returns only the mean, equal to l1.
/// [`crate::sample_l_moments`] estimates L-moments from sorted data.
/// [`crate::gpd_fit_pwm`] fits parameters using sample L-moments.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: loc, scale, l1, l2, l3 in U; shape and t3 dimensionless. Provenance: `spec/lmoments.yaml` (read status there).
///
///     use ricemath_extreme::lmoments::gpd_l_moments; assert!(gpd_l_moments::<f32>(0.0, 1.0, 0.0).is_ok()); assert!(gpd_l_moments::<f64>(0.0, 1.0, 0.0).is_ok());
pub fn gpd_l_moments<T: Float>(loc: T, scale: T, shape: T) -> Result<LMoments<T>, Error> {
    check_params(loc, scale, shape)?;
    if shape >= T::ONE {
        return Err(no_value("the L-moments are infinite for shape >= 1"));
    }
    let three = T::from_f64(3.0);
    let l1 = loc + scale / (T::ONE - shape);
    let l2 = scale / ((T::ONE - shape) * (T::TWO - shape));
    let t3 = (T::ONE + shape) / (three - shape);
    moments_of(l1, l2, t3)
}

/// Gives the L-kurtosis `t4` of a GEV curve: a number for how heavy its tails are. Use it with the L-skewness to check a fit.
///
/// Returns the L-kurtosis `t4` of the GEV distribution.
///
/// # Usage
///
/// Compute the population L-kurtosis of the GEV distribution.
/// `shape` is finite and uses the Coles convention. Values require `shape < 1`.
/// The result is dimensionless and remains continuous at shape zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite shape and [`Error::NoValue`] when shape is at least one.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::lmoments::gev_l_kurtosis;
/// assert!((gev_l_kurtosis(0.0_f64).unwrap() - (16.0 - 10.0 * 3.0_f64.log2())).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`gev_l_moments`] gives `l1`, `l2`, `l3` and `t3`. Together with `t4` they describe the curve well. [`gpd_l_kurtosis`] is the twin for values above a threshold. See [kurtosis](https://en.wikipedia.org/wiki/Kurtosis) and [L-moments](https://en.wikipedia.org/wiki/L-moment).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/lmoments.md#gev_l_kurtosis`
/// <!-- end references -->
/// # See also
///
/// [`gev_l_moments`] returns the first three L-moments and L-skewness.
/// The GPD counterpart is [`gpd_l_kurtosis`].
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: shape and result dimensionless. Provenance: `spec/l_kurtosis.yaml` (read status there).
///
///     use ricemath_extreme::lmoments::gev_l_kurtosis; assert!(gev_l_kurtosis::<f32>(0.0).is_ok()); assert!(gev_l_kurtosis::<f64>(0.0).is_ok());
pub fn gev_l_kurtosis<T: Float>(shape: T) -> Result<T, Error> {
    crate::error::check_finite("shape", shape)?;
    if shape >= T::ONE {
        return Err(no_value("the L-kurtosis is undefined for shape >= 1"));
    }
    if shape.abs() <= T::ONE {
        return value(gev_l_kurtosis_series(shape));
    }
    let a2 = a_term(shape, T::TWO);
    let a3 = a_term(shape, T::from_f64(3.0));
    let a4 = a_term(shape, T::from_f64(4.0));
    value((T::from_f64(5.0) * a4 - T::from_f64(10.0) * a3 + T::from_f64(6.0) * a2) / a2)
}

/// Gives the L-kurtosis `t4` of a GPD curve: a number for how heavy its tail is. Use it with the L-skewness to check a fit.
///
/// Returns the L-kurtosis `t4` of the GPD distribution.
///
/// # Usage
///
/// Compute the population L-kurtosis of the GPD distribution.
/// `shape` is finite and uses the Coles convention. Values require `shape < 1`.
/// The result is dimensionless and remains continuous at shape zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite shape and [`Error::NoValue`] when shape is at least one.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::lmoments::gpd_l_kurtosis;
/// assert!((gpd_l_kurtosis(0.0_f64).unwrap() - 1.0 / 6.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`gpd_l_moments`] gives `l1`, `l2`, `l3` and `t3`. Together with `t4` they describe the curve well. [`gev_l_kurtosis`] is the twin for block maxima. See [kurtosis](https://en.wikipedia.org/wiki/Kurtosis) and [L-moments](https://en.wikipedia.org/wiki/L-moment).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/lmoments.md#gpd_l_kurtosis`
/// <!-- end references -->
/// # See also
///
/// [`gpd_l_moments`] returns the first three L-moments and L-skewness.
/// The GEV counterpart is [`gev_l_kurtosis`].
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: shape and result dimensionless. Provenance: `spec/l_kurtosis.yaml` (read status there).
///
///     use ricemath_extreme::lmoments::gpd_l_kurtosis; assert!(gpd_l_kurtosis::<f32>(0.0).is_ok()); assert!(gpd_l_kurtosis::<f64>(0.0).is_ok());
pub fn gpd_l_kurtosis<T: Float>(shape: T) -> Result<T, Error> {
    crate::error::check_finite("shape", shape)?;
    if shape >= T::ONE {
        return Err(no_value("the L-kurtosis is undefined for shape >= 1"));
    }
    let two = T::TWO;
    let three = T::from_f64(3.0);
    let four = T::from_f64(4.0);
    value((T::ONE + shape) * (two + shape) / ((three - shape) * (four - shape)))
}

#[rustfmt::skip]
#[path = "generated/lmoments.rs"]
mod forms;
pub use forms::*;
