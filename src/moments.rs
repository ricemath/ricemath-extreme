//! The mean and the variance of the GEV and GPD distributions.
//!
//! Row: seed. Spec: `spec/moments.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance`.
//!
//! With `g_k = Gamma(1 - k xi)` and the shape `xi` of Coles:
//!
//! ```text
//! GEV mean     = loc + scale (g_1 - 1) / xi                (xi < 1;   xi = 0: loc + scale EULER)
//! GEV variance = scale^2 (g_2 - g_1^2) / xi^2              (xi < 1/2; xi = 0: scale^2 pi^2 / 6)
//! GPD mean     = loc + scale / (1 - xi)                     (xi < 1)
//! GPD variance = (scale / (1 - xi))^2 / (1 - 2 xi)          (xi < 1/2)
//! ```
//!
//! Method of the GEV moments (design point C5 of `PLAN.md`), with `l = ln Gamma(1 - xi)`:
//!
//! ```text
//! |xi| <= 1/4:  r = ln_gamma_1p_ratio(-xi)          (ln Gamma(1 + x) / x, zeta series)
//!               (g_1 - 1) / xi = -r exprel(-xi r)
//!               D / xi^2 = gamma_variance_ratio(xi)  (D = ln g_2 - 2 l, series of one sign)
//!               variance = scale^2 exp(2 l) (D / xi^2) exprel(D)
//! |xi| > 1/4:   (g_1 - 1) / xi = exp_m1(l) / xi,  l = lgamma(1 - xi)
//!               D = lgamma(1 - 2 xi) - 2 l,  variance = scale^2 exp(2 l) exp_m1(D) / xi^2
//! ```
//!
//! The textbook forms `(Gamma(1 - xi) - 1) / xi` and `Gamma(1 - 2 xi) - Gamma(1 - xi)^2`
//! cancel for a small `xi`: at `xi = 1e-8` they keep about half of the digits of `f64`.

use crate::error::{Error, check_params, no_value, value};
use crate::float::Float;
use crate::special::{SERIES_LIMIT, exprel, gamma_variance_ratio, ln_gamma_1p, ln_gamma_1p_ratio};

/// `(Gamma(1 - xi) - 1) / xi` (`EULER` at 0), for `xi < 1`. The L-moment and PWM fit rows
/// call it too.
pub(crate) fn gamma_mean_term<T: Float>(xi: T) -> T {
    if xi.abs() <= T::from_f64(SERIES_LIMIT) {
        let r = ln_gamma_1p_ratio(-xi);
        -r * exprel(-xi * r)
    } else {
        ln_gamma_1p(-xi).exp_m1() / xi
    }
}

/// Gives the average value of a GEV curve. Use it to see where the block maxima sit on average.
///
/// `loc + scale (Gamma(1 - xi) - 1) / xi`, and `loc + scale EULER` at `xi = 0` (module
/// doc). `loc` and `shape` are finite, `scale` is finite and greater than 0.
///
/// # Usage
///
/// Use this for the expected block maximum; use [`gev_variance`] for its spread.
/// `loc` and positive `scale` use the data unit; the result has that unit.
/// All inputs must be finite. The dimensionless `shape` must be below 1 for a finite mean.
/// Shape zero is valid. Do not confuse a mean with a return level.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `loc` or `shape`, or non-finite or non-positive `scale`;
/// [`Error::NoValue`] for `shape >= 1` (the mean is infinite) or a result above the largest
/// value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_mean;
/// // Gumbel: the Euler constant.
/// let m = gev_mean(0.0_f64, 1.0, 0.0).unwrap();
/// assert!((m - 0.577_215_664_901_532_9).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// [`gev_variance`] gives the spread around the mean. The mean equals `l1` of [`gev_l_moments`](crate::lmoments::gev_l_moments). [`gev_return_level`](crate::return_level::gev_return_level) gives the level for a chosen return period. [`gpd_mean`] is the twin for values above a threshold. See [expected value](https://en.wikipedia.org/wiki/Expected_value).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/moments.md#gev_mean`
/// <!-- end references -->
/// # See also
///
/// - [`gev_variance`]: spread of block maxima.
/// - [`gpd_mean`]: mean for threshold exceedances.
/// - [`crate::gev_return_level`]: level for a chosen return period.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: loc, scale and result in U; shape dimensionless. Provenance: `spec/moments.yaml` (read status there).
///
///     use ricemath_extreme::moments::gev_mean; assert!(gev_mean::<f32>(0.0, 1.0, 0.0).is_ok()); assert!(gev_mean::<f64>(0.0, 1.0, 0.0).is_ok());
pub fn gev_mean<T: Float>(loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_params(loc, scale, shape)?;
    if shape >= T::ONE {
        return Err(no_value("the mean is infinite for shape >= 1"));
    }
    value(loc + scale * gamma_mean_term(shape))
}

/// Gives how much a GEV curve spreads around its mean. Use it to see how much block maxima differ from year to year.
///
/// `scale^2 (Gamma(1 - 2 xi) - Gamma(1 - xi)^2) / xi^2`, and `scale^2 pi^2 / 6` at
/// `xi = 0` (module doc). Inputs as [`gev_mean`].
///
/// # Usage
///
/// Use this for the spread of block maxima; use [`gev_mean`] for their expected value.
/// `loc` and positive `scale` use the data unit; the result uses the squared data unit.
/// All inputs must be finite. The dimensionless `shape` must be below 1/2.
/// The variance is independent of `loc`, but `loc` must still be finite.
/// Do not interpret the variance as a standard deviation.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `loc` or `shape`, or non-finite or non-positive `scale`.
/// [`Error::NoValue`] for `shape >= 1/2` (the variance is infinite) or a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_variance;
/// // Gumbel: pi^2 / 6.
/// let v = gev_variance(0.0_f64, 1.0, 0.0).unwrap();
/// assert!((v - 1.644_934_066_848_226_4).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use it with [`gev_mean`]. [`gpd_variance`] is the twin for values above a threshold. See [variance](https://en.wikipedia.org/wiki/Variance).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/moments.md#gev_variance`
/// <!-- end references -->
/// # See also
///
/// - [`gev_mean`]: expected block maximum.
/// - [`gpd_variance`]: variance for threshold exceedances.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: loc and scale in U; result in U squared; shape dimensionless. Provenance: `spec/moments.yaml` (read status there).
///
///     use ricemath_extreme::moments::gev_variance; assert!(gev_variance::<f32>(0.0, 1.0, 0.0).is_ok()); assert!(gev_variance::<f64>(0.0, 1.0, 0.0).is_ok());
pub fn gev_variance<T: Float>(loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_params(loc, scale, shape)?;
    if shape >= T::HALF {
        return Err(no_value("the variance is infinite for shape >= 1/2"));
    }
    let l = ln_gamma_1p(-shape);
    let ratio = if shape.abs() <= T::from_f64(SERIES_LIMIT) {
        let d2 = gamma_variance_ratio(shape);
        d2 * exprel(d2 * shape * shape)
    } else {
        let d = ln_gamma_1p(-(shape + shape)) - (l + l);
        d.exp_m1() / (shape * shape)
    };
    value(scale * scale * (l + l).exp() * ratio)
}

/// Gives the average value of a GPD curve, threshold included. Use it to see the typical size of values above the threshold.
///
/// The mean of the GPD distribution: `loc + scale / (1 - xi)`.
///
/// Inputs as [`gev_mean`]; `loc` is the threshold.
///
/// # Usage
///
/// Use this for the expected observation above a known threshold.
/// Use [`crate::gpd_mean_excess`] for the excess alone, without the threshold.
/// `loc` is the threshold; it and positive `scale` use the data unit, as does the result.
/// All inputs must be finite. The dimensionless `shape` must be below 1.
/// Do not add the threshold again to the returned mean.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `loc` or `shape`, or non-finite or non-positive `scale`.
/// [`Error::NoValue`] for `shape >= 1` (the mean is infinite) or a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_mean;
/// assert_eq!(gpd_mean(10.0_f64, 2.0, 0.5).unwrap(), 14.0);
/// ```
///
/// # How it fits
///
/// [`gpd_variance`] gives the spread above the threshold. [`gpd_mean_excess`](crate::threshold::gpd_mean_excess) gives the average excess above any level. [`gev_mean`] is the twin for block maxima. See [expected value](https://en.wikipedia.org/wiki/Expected_value).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/moments.md#gpd_mean`
/// <!-- end references -->
/// # See also
///
/// - [`gpd_variance`]: spread above the threshold.
/// - [`crate::gpd_mean_excess`]: mean excess above a specified level.
/// - [`gev_mean`]: mean for block maxima.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: loc, scale and result in U; shape dimensionless. Provenance: `spec/moments.yaml` (read status there).
///
///     use ricemath_extreme::moments::gpd_mean; assert!(gpd_mean::<f32>(0.0, 1.0, 0.0).is_ok()); assert!(gpd_mean::<f64>(0.0, 1.0, 0.0).is_ok());
pub fn gpd_mean<T: Float>(loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_params(loc, scale, shape)?;
    if shape >= T::ONE {
        return Err(no_value("the mean is infinite for shape >= 1"));
    }
    value(loc + scale / (T::ONE - shape))
}

/// Gives how much a GPD curve spreads around its mean. Use it to see how much the excesses differ from each other.
///
/// The variance of the GPD distribution: `(scale / (1 - xi))^2 / (1 - 2 xi)`.
///
/// Inputs as [`gev_mean`].
///
/// # Usage
///
/// Use this for the spread of observations above a threshold; use [`gpd_mean`] for their mean.
/// `loc` is the threshold; it and positive `scale` use the data unit.
/// The result uses the squared data unit and is independent of `loc`.
/// All inputs must be finite. The dimensionless `shape` must be below 1/2.
/// A finite mean does not guarantee a finite variance; do not treat variance as standard deviation.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `loc` or `shape`, or non-finite or non-positive `scale`.
/// [`Error::NoValue`] for `shape >= 1/2` (the variance is infinite) or a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_variance;
/// // Exponential (shape 0): scale^2.
/// assert_eq!(gpd_variance(0.0_f64, 3.0, 0.0).unwrap(), 9.0);
/// ```
///
/// # How it fits
///
/// Use it with [`gpd_mean`]. [`gev_variance`] is the twin for block maxima. See [variance](https://en.wikipedia.org/wiki/Variance).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/moments.md#gpd_variance`
/// <!-- end references -->
/// # See also
///
/// - [`gpd_mean`]: expected observation above the threshold.
/// - [`gev_variance`]: variance for block maxima.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: loc and scale in U; result in U squared; shape dimensionless. Provenance: `spec/moments.yaml` (read status there).
///
///     use ricemath_extreme::moments::gpd_variance; assert!(gpd_variance::<f32>(0.0, 1.0, 0.0).is_ok()); assert!(gpd_variance::<f64>(0.0, 1.0, 0.0).is_ok());
pub fn gpd_variance<T: Float>(loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_params(loc, scale, shape)?;
    if shape >= T::HALF {
        return Err(no_value("the variance is infinite for shape >= 1/2"));
    }
    let s = scale / (T::ONE - shape);
    value(s * s / (T::ONE - (shape + shape)))
}

#[rustfmt::skip]
#[path = "generated/moments.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{gev_mean, gev_variance, gpd_mean, gpd_variance};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn the_two_methods_meet_at_the_switch() {
        let below = gev_mean(0.0_f64, 1.0, 0.25).unwrap();
        let above = gev_mean(0.0_f64, 1.0, 0.250_000_000_000_001).unwrap();
        assert!(Float::abs(below - above) <= 1e-13, "{below} {above}");
        let below = gev_variance(0.0_f64, 1.0, -0.25).unwrap();
        let above = gev_variance(0.0_f64, 1.0, -0.250_000_000_000_001).unwrap();
        assert!(
            Float::abs(below - above) <= 1e-13 * below,
            "{below} {above}"
        );
    }

    #[test]
    fn infinite_moments() {
        assert!(matches!(
            gev_mean(0.0_f64, 1.0, 1.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gev_variance(0.0_f32, 1.0, 0.5),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gpd_mean(0.0_f64, 1.0, 2.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gpd_variance(0.0_f64, 1.0, f64::NAN),
            Err(Error::InvalidInput { name: "shape", .. })
        ));
    }
}
