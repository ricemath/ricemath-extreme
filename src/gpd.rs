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

/// The GPD probability density at `x`.
///
/// `exp(-(1 + xi) L) / scale` with `L` of the module doc; 0 outside the support. At
/// `x = loc` the density is `1 / scale`. `x`, `loc` and `shape` are finite, `scale` is
/// finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"`, `"loc"`, `"scale"` or `"shape"` for an input outside its
/// domain; [`Error::NoValue`] when `(x - loc) / scale` is not finite or the density is above
/// the largest value of the type.
///
/// # Example
///
/// ```
/// // Exponential (shape 0) at the threshold: the density is exactly 1 / scale.
/// let d = ricemath_extreme::gpd::gpd_pdf(0.0_f64, 0.0, 2.0, 0.0).unwrap();
/// assert!((d - 0.5).abs() <= f64::EPSILON);
/// ```
pub fn gpd_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Inside(l) => value((-(T::ONE + shape) * l).exp() / scale),
        Support::Below | Support::Above => value(T::ZERO),
    }
}

/// The natural logarithm of the GPD probability density at `x`.
///
/// `-ln(scale) - (1 + xi) L` with `L` of the module doc. Inputs as [`gpd_pdf`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`gpd_pdf`]; [`Error::NoValue`] outside the support (the
/// density is 0), when `(x - loc) / scale` is not finite, or when the result is not finite.
///
/// # Example
///
/// ```
/// // Scale 1 at the threshold: the log density is exactly 0.
/// let v = ricemath_extreme::gpd::gpd_ln_pdf(3.0_f64, 3.0, 1.0, 0.0).unwrap();
/// assert!(v.abs() <= f64::EPSILON);
/// ```
pub fn gpd_ln_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Inside(l) => value(-scale.ln() - (T::ONE + shape) * l),
        Support::Below | Support::Above => {
            Err(no_value("x is outside the support: the density is 0"))
        }
    }
}

/// The GPD distribution function `P(X <= x) = -exp_m1(-L)`.
///
/// `L` is the module doc; 0 below the threshold and 1 above the upper end. At `x = loc` the
/// value is 0. Inputs as [`gpd_pdf`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`gpd_pdf`]; [`Error::NoValue`] when `(x - loc) / scale` is not
/// finite.
///
/// # Example
///
/// ```
/// // At the threshold the distribution function is exactly 0.
/// let p = ricemath_extreme::gpd::gpd_cdf(5.0_f64, 5.0, 2.0, 0.3).unwrap();
/// assert!(p.abs() <= f64::EPSILON);
/// ```
pub fn gpd_cdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Below => value(T::ZERO),
        Support::Above => value(T::ONE),
        Support::Inside(l) => value(-(-l).exp_m1()),
    }
}

/// The GPD survival function `P(X > x) = exp(-L)`.
///
/// `L` is the module doc. It keeps its relative accuracy in the upper tail, where `1 - cdf`
/// cancels. 1 below the threshold and 0 above the upper end. Inputs as [`gpd_pdf`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`gpd_pdf`]; [`Error::NoValue`] when `(x - loc) / scale` is not
/// finite.
///
/// # Example
///
/// ```
/// // Exponential (shape 0) at the threshold: the survival is exactly 1.
/// let q = ricemath_extreme::gpd::gpd_sf(0.0_f64, 0.0, 2.0, 0.0).unwrap();
/// assert!((q - 1.0).abs() <= f64::EPSILON);
/// ```
pub fn gpd_sf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        Support::Below => value(T::ONE),
        Support::Above => value(T::ZERO),
        Support::Inside(l) => value((-l).exp()),
    }
}

/// The GPD quantile: the `x` with `cdf(x) = p`.
///
/// `loc + scale * w` with `y = -ln_1p(-p)` and `w = y * exprel(xi y)` (module doc). `p` is
/// finite in `[0, 1]`. `p = 0` is the threshold `loc`. `p = 1` is the upper end
/// `loc - scale / xi` when `xi < 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"`, `"loc"`, `"scale"` or `"shape"` for an input outside its
/// domain; [`Error::NoValue`] when `p = 1` and the support has no upper end (`xi >= 0`), or
/// when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// // Upper end of a bounded support (shape -1/2, scale 1): loc - scale / shape = 2.
/// let x = ricemath_extreme::gpd::gpd_quantile(1.0_f64, 0.0, 1.0, -0.5).unwrap();
/// assert!((x - 2.0).abs() <= f64::EPSILON);
/// ```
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
