//! The generalized extreme value (GEV) distribution: density, log density, distribution
//! function, survival function and quantile.
//!
//! Row: seed. Spec: `spec/gev.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile`.
//!
//! With `z = (x - loc) / scale` and the shape `xi` of Coles (scipy's `genextreme` has
//! `c = -xi`), the support is `1 + xi z > 0` and
//!
//! ```text
//! L = ln(1 + xi z) / xi = z * log1p_ratio(xi z)      (L = z at xi = 0: the Gumbel case)
//! t = exp(-L)
//! cdf = exp(-t)      sf = -exp_m1(-t)
//! pdf = exp(-(1 + xi) L - t) / scale
//! ln_pdf = -ln(scale) - (1 + xi) L - t
//! quantile(p) = loc + scale * w,  y = -ln(p),  w = -ln(y) * exprel(-xi ln y)
//! ```
//!
//! `log1p_ratio` and `exprel` (`src/special.rs`) hold the limit `xi -> 0` as their own
//! branch, so one formula covers every shape and keeps its accuracy at `xi = 1e-12`, where
//! the textbook form `((1 + xi z)^(-1/xi))` loses its digits (design point C5 of `PLAN.md`).
//!
//! Outside the support (`1 + xi z <= 0`): `pdf = 0`; `cdf = 0` and `sf = 1` below the lower
//! end (`xi > 0`), `cdf = 1` and `sf = 0` above the upper end (`xi < 0`); `ln_pdf` gives
//! [`Error::NoValue`]. `quantile(0)` is the lower end `loc - scale / xi` (`xi > 0`) and
//! `quantile(1)` the upper end (`xi < 0`); an infinite end gives [`Error::NoValue`].

use crate::error::{Error, check_finite, check_params, check_probability, no_value, value};
use crate::float::Float;
use crate::special::{exprel, log1p_ratio};

/// `L` of the module doc, or `None` outside the support. Inputs are checked.
fn log_term<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<Option<T>, Error> {
    let z = (x - loc) / scale;
    if !z.is_finite() {
        return Err(no_value(
            "(x - loc) / scale is not a finite value of the type",
        ));
    }
    let u = shape * z;
    if u <= -T::ONE {
        return Ok(None);
    }
    Ok(Some(z * log1p_ratio(u)))
}

/// Checks `x`, `loc`, `scale`, `shape` in this order, then gives `L` (module doc).
fn checked<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<Option<T>, Error> {
    check_finite("x", x)?;
    check_params(loc, scale, shape)?;
    log_term(x, loc, scale, shape)
}

/// Gives the height of the GEV curve at `x`: how tightly the probability of a block maximum is packed near `x`. Use it to draw the curve.
///
/// # Usage
///
/// Evaluate the density of block maxima; use [`gev_ln_pdf`] for log densities.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `1 + shape * z > 0`.
/// The density has inverse data units; it is not the probability of a single value.
/// At and beyond a finite support end the density is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_pdf;
/// // Gumbel (shape 0) at the mode: exp(-1).
/// let d = gev_pdf(0.0_f64, 0.0, 1.0, 0.0).unwrap();
/// assert!((d - 0.367_879_441_171_442_33).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// Call [`gev_cdf`] to turn the curve into probabilities, and [`gev_ln_pdf`] to add the scores of many values. [`gpd_pdf`](crate::gpd::gpd_pdf) is the matching curve for values above a threshold. The curve belongs to the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/gev.md#gev_pdf`
/// <!-- end references -->
/// # See also
///
/// [`gev_ln_pdf`] returns the natural log density.
/// [`gev_cdf`] returns cumulative probability.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; result in 1/U. Provenance: `spec/gev.yaml` (read status there).
///
///     use ricemath_extreme::gev::gev_pdf; assert!(gev_pdf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gev_pdf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
pub fn gev_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None => Ok(T::ZERO),
        Some(l) => {
            let t = (-l).exp();
            value((-(T::ONE + shape) * l - t).exp() / scale)
        }
    }
}

/// Gives the natural logarithm of the GEV density at `x`. Use it when you add the scores of many values: the logarithm stays finite far out in the tail, where the density rounds to 0.
///
/// # Usage
///
/// Evaluate log densities of block maxima; use [`gev_pdf`] for densities.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `1 + shape * z > 0`.
/// At and beyond a finite support end the log density has no finite value.
/// Keep all observations and location/scale parameters in the same unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
/// Also returns [`Error::NoValue`] outside the support, including a finite upper or lower end.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_ln_pdf;
/// // Gumbel at the mode: -1.
/// assert_eq!(gev_ln_pdf(0.0_f64, 0.0, 1.0, 0.0).unwrap(), -1.0);
/// ```
///
/// # How it fits
///
/// [`gev_log_likelihood`](crate::likelihood::gev_log_likelihood) adds these logarithms for a whole sample, and [`gev_fit_mle`](crate::gev_mle::gev_fit_mle) makes that sum as large as it can. The sum is the [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood) of the sample. For the density itself, call [`gev_pdf`].
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/gev.md#gev_ln_pdf`
/// <!-- end references -->
/// # See also
///
/// [`gev_pdf`] returns density.
/// [`crate::gev_log_likelihood`] sums log densities over a sample.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; log density depends on the chosen U. Provenance: `spec/gev.yaml` (read status there).
///
///     use ricemath_extreme::gev::gev_ln_pdf; assert!(gev_ln_pdf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gev_ln_pdf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
pub fn gev_ln_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None => Err(no_value("x is outside the support: the density is 0")),
        Some(l) => {
            let t = (-l).exp();
            value(-scale.ln() - (T::ONE + shape) * l - t)
        }
    }
}

/// Tells you the chance that a block maximum is at most `x`. Use it to find how likely a level is.
///
/// The GEV distribution function `P(X <= x) = exp(-t)`.
///
/// # Usage
///
/// Find the probability below a value for block maxima; use [`gev_sf`] for the upper tail.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `1 + shape * z > 0`.
/// The result is a unitless probability; outside the support it is 0 or 1.
/// Use [`gev_quantile`] when the input is a probability rather than a data value.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_cdf;
/// // Frechet type (shape 0.5) at x = loc: exp(-1).
/// let p = gev_cdf(3.0_f64, 3.0, 2.0, 0.5).unwrap();
/// assert!((p - 0.367_879_441_171_442_33).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// [`gev_sf`] gives the chance above `x`, and [`gev_quantile`] goes from a chance back to a level. To ask for a level by [return period](https://en.wikipedia.org/wiki/Return_period), call [`gev_return_level`](crate::return_level::gev_return_level). The function is the [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function) of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution).
///
/// # References
/// - No outside source: kind definition.
/// - Method: `docs/methods/gev.md#gev_cdf`
/// <!-- end references -->
/// # See also
///
/// [`gev_sf`] computes the upper tail directly.
/// [`gev_quantile`] inverts cumulative probability.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; result dimensionless. Provenance: `spec/gev.yaml` (read status there).
///
///     use ricemath_extreme::gev::gev_cdf; assert!(gev_cdf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gev_cdf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
pub fn gev_cdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None if shape > T::ZERO => Ok(T::ZERO),
        None => Ok(T::ONE),
        Some(l) => value((-(-l).exp()).exp()),
    }
}

/// Tells you the chance that a block maximum is above `x`. Use it to find how likely a flood or a gust is to pass a level; it stays exact for tiny chances.
///
/// The GEV survival function `P(X > x) = 1 - exp(-t)`, computed as `-exp_m1(-t)`.
///
/// # Usage
///
/// Find the exceedance probability for block maxima; prefer this to `1 - cdf` in the upper tail.
/// `x`, `loc` and positive `scale` are finite and share the data unit; `shape` is finite and unitless.
/// With `z = (x - loc) / scale`, the support is `1 + shape * z > 0`.
/// The result is a unitless probability; outside the support it is 0 or 1.
/// Use [`gev_quantile`] when the input is a probability rather than a data value.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `x`, `loc`, `scale` or `shape`, or `scale <= 0`.
/// [`Error::NoValue`] if standardizing `(x - loc) / scale` or computing the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_sf;
/// // Gumbel far in the upper tail: about exp(-40).
/// let q = gev_sf(40.0_f64, 0.0, 1.0, 0.0).unwrap();
/// assert!((q / 4.248_354_255_291_589e-18 - 1.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It is the upper tail of [`gev_cdf`]. A [return period](https://en.wikipedia.org/wiki/Return_period) of `T` blocks means a survival probability of `1 / T`, and [`gev_return_level`](crate::return_level::gev_return_level) finds the level for it. [`gpd_sf`](crate::gpd::gpd_sf) is the twin for values above a threshold. The function is the [survival function](https://en.wikipedia.org/wiki/Survival_function) of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution).
///
/// # References
/// - No outside source: kind definition.
/// - Method: `docs/methods/gev.md#gev_sf`
/// <!-- end references -->
/// # See also
///
/// [`gev_cdf`] computes the lower tail.
/// [`gev_quantile`] maps cumulative probability to a value.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: inputs x, loc, scale in U; result dimensionless. Provenance: `spec/gev.yaml` (read status there).
///
///     use ricemath_extreme::gev::gev_sf; assert!(gev_sf::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gev_sf::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
pub fn gev_sf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None if shape > T::ZERO => Ok(T::ONE),
        None => Ok(T::ZERO),
        Some(l) => value(-(-(-l).exp()).exp_m1()),
    }
}

/// Tells you which value a block maximum stays below with probability `p`. Use it to go from a chance back to a level.
///
/// The GEV quantile: the `x` with `cdf(x) = p`.
///
/// # Usage
///
/// Convert a cumulative probability to a value for block maxima; use [`gev_cdf`] for the reverse.
/// `p` is a finite, unitless probability in `[0, 1]`, not a percentage.
/// `loc` and positive `scale` are finite and in the data unit; `shape` is finite and unitless.
/// At `p = 0` a finite lower end requires `shape > 0`; at `p = 1` a finite upper end requires `shape < 0`.
/// Use the Coles shape convention (the opposite sign to scipy genextreme).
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
/// use ricemath_extreme::gev_quantile;
/// // Gumbel median: -ln(ln 2).
/// let m = gev_quantile(0.5_f64, 0.0, 1.0, 0.0).unwrap();
/// assert!((m - 0.366_512_920_581_664_35).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// It undoes [`gev_cdf`]. [`gev_return_level`](crate::return_level::gev_return_level) is this function at `p = 1 - 1 / period`, with better rounding. [`gpd_quantile`](crate::gpd::gpd_quantile) is the twin for values above a threshold. The function is the [quantile function](https://en.wikipedia.org/wiki/Quantile_function) of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/gev.md#gev_quantile`
/// <!-- end references -->
/// # See also
///
/// [`gev_cdf`] maps a value to a cumulative probability.
/// [`gev_sf`] computes an exceedance probability.
/// [`crate::gev_return_level`] uses a return period instead of a probability.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: p and shape dimensionless; loc, scale and result in U. Provenance: `spec/gev.yaml` (read status there).
///
///     use ricemath_extreme::gev::gev_quantile; assert!(gev_quantile::<f32>(0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gev_quantile::<f64>(0.5, 0.0, 1.0, 0.0).is_ok());
pub fn gev_quantile<T: Float>(p: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_probability("p", p)?;
    check_params(loc, scale, shape)?;
    let end = || value(loc - scale / shape);
    if p == T::ZERO {
        return if shape > T::ZERO {
            end()
        } else {
            Err(no_value("the support has no lower end"))
        };
    }
    if p == T::ONE {
        return if shape < T::ZERO {
            end()
        } else {
            Err(no_value("the support has no upper end"))
        };
    }
    let ly = (-p.ln()).ln();
    value(loc + scale * (-ly * exprel(-shape * ly)))
}

#[rustfmt::skip]
#[path = "generated/gev.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{gev_cdf, gev_ln_pdf, gev_pdf, gev_quantile, gev_sf};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn support_ends() {
        // shape 0.5: the support is x > loc - 2 scale = -2.
        assert_eq!(gev_pdf(-3.0_f64, 0.0, 1.0, 0.5).unwrap().to_bits(), 0);
        assert_eq!(gev_cdf(-3.0_f64, 0.0, 1.0, 0.5).unwrap().to_bits(), 0);
        assert_eq!(
            gev_sf(-3.0_f64, 0.0, 1.0, 0.5).unwrap().to_bits(),
            1.0_f64.to_bits()
        );
        assert!(matches!(
            gev_ln_pdf(-3.0_f64, 0.0, 1.0, 0.5),
            Err(Error::NoValue { .. })
        ));
        // shape -0.5: the support is x < 2.
        assert_eq!(
            gev_cdf(3.0_f32, 0.0, 1.0, -0.5).unwrap().to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(gev_sf(3.0_f32, 0.0, 1.0, -0.5).unwrap().to_bits(), 0);
        let lower = gev_quantile(0.0_f64, 0.0, 1.0, 0.5).unwrap();
        assert!(Float::abs(lower + 2.0) <= f64::EPSILON);
        let upper = gev_quantile(1.0_f64, 0.0, 1.0, -0.5).unwrap();
        assert!(Float::abs(upper - 2.0) <= f64::EPSILON);
        assert!(matches!(
            gev_quantile(1.0_f64, 0.0, 1.0, 0.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn a_tiny_shape_is_the_gumbel_limit() {
        let g = gev_cdf(2.0_f64, 0.0, 1.0, 0.0).unwrap();
        let near = gev_cdf(2.0_f64, 0.0, 1.0, 1e-300).unwrap();
        assert!(Float::abs(g - near) <= f64::EPSILON * g);
        let q = gev_quantile(0.9_f64, 0.0, 1.0, 0.0).unwrap();
        let qn = gev_quantile(0.9_f64, 0.0, 1.0, -1e-300).unwrap();
        assert!(Float::abs(q - qn) <= f64::EPSILON * q);
    }

    #[test]
    fn input_errors_in_argument_order() {
        assert!(matches!(
            gev_pdf(f64::NAN, f64::NAN, 0.0, 0.0),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            gev_cdf(0.0_f64, 0.0, -1.0, f64::NAN),
            Err(Error::InvalidInput { name: "scale", .. })
        ));
        assert!(matches!(
            gev_quantile(1.5_f32, 0.0, 1.0, 0.0),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
}
