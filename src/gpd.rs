//! The generalized Pareto distribution (GPD): density, log density, distribution function,
//! survival function and quantile.
//!
//! Row: `GPD-DISTRIBUTION`. Spec: `spec/gpd.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `gpd_pdf`, `gpd_ln_pdf`, `gpd_cdf`, `gpd_sf`,
//! `gpd_quantile`.
//!
//! With `z = (x - loc) / scale` and the shape `xi` of Coles (scipy's `genpareto` has
//! `c = xi`), the support is `z >= 0` and `1 + xi z > 0`, and
//!
//! ```text
//! L = ln(1 + xi z) / xi = z * log1p_ratio(xi z)      (L = z at xi = 0: the exponential case)
//! cdf = -exp_m1(-L)      sf = exp(-L)
//! pdf = exp(-(1 + xi) L) / scale
//! ln_pdf = -ln(scale) - (1 + xi) L
//! quantile(p) = loc + scale * w,  y = -ln_1p(-p),  w = y * exprel(xi y)
//! ```
//!
//! `log1p_ratio` and `exprel` (`src/special.rs`) hold the limit `xi -> 0` as their own
//! branch, so one formula covers every shape and keeps its accuracy at `xi = 1e-12`, where
//! the textbook forms `1 - (1 + xi z)^(-1/xi)` and `((1 - p)^(-xi) - 1) / xi` lose their
//! digits (design point C5 of `PLAN.md`).
//!
//! Below the threshold (`z < 0`): `pdf = 0`, `cdf = 0`, `sf = 1`. Above the upper end
//! (`xi z <= -1`, so `xi < 0`): `pdf = 0`, `cdf = 1`, `sf = 0`. `ln_pdf` gives
//! [`Error::NoValue`] on both sides. `quantile(1)` is the upper end `loc - scale / xi`
//! (`xi < 0`); an unbounded end gives [`Error::NoValue`]. At `z = 0` the density is
//! `1 / scale` and `cdf = 0`.

use crate::error::{Error, check_finite, check_params, check_probability, no_value, value};
use crate::float::Float;
use crate::special::{exprel, log1p_ratio};

/// Where `x` sits relative to the support, or `L` when it is inside.
enum Support<T> {
    /// `z < 0`: below the threshold.
    Below,
    /// `xi z <= -1`: at or above the upper end.
    Above,
    /// Inside the support, with `L` of the module doc.
    Inside(T),
}

/// Checks `x`, `loc`, `scale`, `shape` in this order, then classifies `x` (module doc).
fn checked<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<Support<T>, Error> {
    check_finite("x", x)?;
    check_params(loc, scale, shape)?;
    let z = (x - loc) / scale;
    if !z.is_finite() {
        return Err(no_value(
            "(x - loc) / scale is not a finite value of the type",
        ));
    }
    if z < T::ZERO {
        return Ok(Support::Below);
    }
    let u = shape * z;
    if u <= -T::ONE {
        return Ok(Support::Above);
    }
    Ok(Support::Inside(z * log1p_ratio(u)))
}

/// Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.
///
/// The GPD probability density at `x`.
///
/// # Usage
///
/// Evaluate the density of observations above a known threshold `loc`; use [`gpd_ln_pdf`] for log densities.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `z >= 0` and `1 + shape * z > 0`.
/// The density has inverse data units; it is not the probability of a single value.
/// The density is `1 / scale` at the threshold, zero below it and at/beyond a finite upper end.
/// `loc` is the threshold; pass observations in original units, not already shifted excesses.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_pdf;
/// // Exponential (shape 0) at the threshold: the density is exactly 1 / scale.
/// let d = gpd_pdf(0.0_f64, 0.0, 2.0, 0.0).unwrap();
/// assert!((d - 0.5).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// [`gpd_ln_pdf`] returns the natural log density.
/// [`gpd_cdf`] returns cumulative probability.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; result in 1/U. Provenance: `spec/gpd.yaml` (read status there).
///
///     use ricemath_extreme::gpd::gpd_pdf; assert!(gpd_pdf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_pdf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
///
/// # How it fits
///
/// Call [`crate::gpd_fit_pwm`] to estimate the curve first. Use [`crate::gpd_cdf`] for a probability or [`crate::gpd_ln_pdf`] for a log density.
/// The method is described by [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution).
pub fn gpd_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Inside(l) => value((-(T::ONE + shape) * l).exp() / scale),
        Support::Below | Support::Above => value(T::ZERO),
    }
}

/// Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
///
/// The natural logarithm of the GPD probability density at `x`.
///
/// # Usage
///
/// Evaluate log densities of observations above a known threshold `loc`; use [`gpd_pdf`] for densities.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `z >= 0` and `1 + shape * z > 0`.
/// The threshold is included; below it or at/beyond a finite upper end there is no finite log density.
/// Keep all observations and location/scale parameters in the same unit.
/// `loc` is the threshold; pass observations in original units, not already shifted excesses.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
/// Also returns [`Error::NoValue`] below the threshold or at/beyond a finite upper end.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_ln_pdf;
/// // Scale 1 at the threshold: the log density is exactly 0.
/// let v = gpd_ln_pdf(3.0_f64, 3.0, 1.0, 0.0).unwrap();
/// assert!(v.abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// [`gpd_pdf`] returns density.
/// [`crate::gpd_log_likelihood`] sums log densities over a sample.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; log density depends on the chosen U. Provenance: `spec/gpd.yaml` (read status there).
///
///     use ricemath_extreme::gpd::gpd_ln_pdf; assert!(gpd_ln_pdf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_ln_pdf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
///
/// # How it fits
///
/// Use [`crate::gpd_log_likelihood`] to sum these values over a sample. Use [`crate::gpd_pdf`] when you need the curve height.
/// The method is described by [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution).
pub fn gpd_ln_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Inside(l) => value(-scale.ln() - (T::ONE + shape) * l),
        Support::Below | Support::Above => {
            Err(no_value("x is outside the support: the density is 0"))
        }
    }
}

/// Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.
///
/// The GPD distribution function `P(X <= x) = -exp_m1(-L)`.
///
/// # Usage
///
/// Find the probability below a value for observations above a known threshold `loc`; use [`gpd_sf`] for the upper tail.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `z >= 0` and `1 + shape * z > 0`.
/// The result is a unitless probability; outside the support it is 0 or 1.
/// Use [`gpd_quantile`] when the input is a probability rather than a data value.
/// `loc` is the threshold; pass observations in original units, not already shifted excesses.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_cdf;
/// // At the threshold the distribution function is exactly 0.
/// let p = gpd_cdf(5.0_f64, 5.0, 2.0, 0.3).unwrap();
/// assert!(p.abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// [`gpd_sf`] computes the upper tail directly.
/// [`gpd_quantile`] inverts cumulative probability.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; result dimensionless. Provenance: `spec/gpd.yaml` (read status there).
///
///     use ricemath_extreme::gpd::gpd_cdf; assert!(gpd_cdf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_cdf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
///
/// # How it fits
///
/// Use [`crate::gpd_sf`] for the chance above a value. Use [`crate::gpd_quantile`] to reverse this calculation.
/// The method is described by [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function).
pub fn gpd_cdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Below => value(T::ZERO),
        Support::Above => value(T::ONE),
        Support::Inside(l) => value(-(-l).exp_m1()),
    }
}

/// Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.
///
/// The GPD survival function `P(X > x) = exp(-L)`.
///
/// # Usage
///
/// Find the exceedance probability for observations above a known threshold `loc`; prefer this to `1 - cdf` in the upper tail.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `z >= 0` and `1 + shape * z > 0`.
/// The result is a unitless probability; outside the support it is 0 or 1.
/// Use [`gpd_quantile`] when the input is a probability rather than a data value.
/// `loc` is the threshold; pass observations in original units, not already shifted excesses.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_sf;
/// // Exponential (shape 0) at the threshold: the survival is exactly 1.
/// let q = gpd_sf(0.0_f64, 0.0, 2.0, 0.0).unwrap();
/// assert!((q - 1.0).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// [`gpd_cdf`] computes the lower tail.
/// [`gpd_quantile`] maps cumulative probability to a value.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; result dimensionless. Provenance: `spec/gpd.yaml` (read status there).
///
///     use ricemath_extreme::gpd::gpd_sf; assert!(gpd_sf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_sf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
///
/// # How it fits
///
/// Use [`crate::gpd_cdf`] for the chance below a value. Call [`crate::gpd_return_level`] when you start with a return period.
/// The method is described by [survival function](https://en.wikipedia.org/wiki/Survival_function).
pub fn gpd_sf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Below => value(T::ONE),
        Support::Above => value(T::ZERO),
        Support::Inside(l) => value((-l).exp()),
    }
}

/// Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
///
/// The GPD quantile: the `x` with `cdf(x) = p`.
///
/// # Usage
///
/// Convert a cumulative probability to a value for observations above a known threshold `loc`; use [`gpd_cdf`] for the reverse.
/// `p` is a finite, unitless probability in `[0, 1]`, not a percentage.
/// `loc` and positive `scale` are finite and in the data unit; `shape` is finite and unitless.
/// `p = 0` returns the threshold; `p = 1` requires `shape < 0` for a finite upper end.
/// Pass the threshold as `loc`; do not subtract it from the returned value twice.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `p`, `loc`, `scale` or `shape`,
/// for `p` outside `[0, 1]`, or for `scale <= 0`.
/// [`Error::NoValue`] for an unbounded endpoint or a nonfinite computed result.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_quantile;
/// // Upper end of a bounded support (shape -1/2, scale 1): loc - scale / shape = 2.
/// let x = gpd_quantile(1.0_f64, 0.0, 1.0, -0.5).unwrap();
/// assert!((x - 2.0).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// [`gpd_cdf`] maps a value to a cumulative probability.
/// [`gpd_sf`] computes an exceedance probability.
/// [`crate::gpd_return_level`] uses a return period instead of a probability.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: p and shape dimensionless; loc, scale and result in U. Provenance: `spec/gpd.yaml` (read status there).
///
///     use ricemath_extreme::gpd::gpd_quantile; assert!(gpd_quantile::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_quantile::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
///
/// # How it fits
///
/// Use [`crate::gpd_cdf`] to turn the result back into a chance. Use [`crate::gpd_return_level`] when the input is a period.
/// The method is described by [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function).
pub fn gpd_quantile<T: Float>(p: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_probability("p", p)?;
    check_params(loc, scale, shape)?;
    if p == T::ONE {
        return if shape < T::ZERO {
            value(loc - scale / shape)
        } else {
            Err(no_value("the support has no upper end"))
        };
    }
    let y = -(-p).ln_1p();
    value(loc + scale * (y * exprel(shape * y)))
}
