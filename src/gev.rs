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

/// The GEV probability density at `x`.
///
/// `exp(-(1 + xi) L - t) / scale` with `L` and `t` of the module doc; 0 outside the support.
/// `x`, `loc` and `shape` are finite, `scale` is finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"`, `"loc"`, `"scale"` or `"shape"` for an input outside its
/// domain; [`Error::NoValue`] when the density is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_extreme::gev::gev_pdf;
/// // Gumbel (shape 0) at the mode: exp(-1).
/// let d = gev_pdf(0.0_f64, 0.0, 1.0, 0.0).unwrap();
/// assert!((d - 0.367_879_441_171_442_33).abs() < 1e-16);
/// ```
pub fn gev_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None => Ok(T::ZERO),
        Some(l) => {
            let t = (-l).exp();
            value((-(T::ONE + shape) * l - t).exp() / scale)
        }
    }
}

/// The natural logarithm of the GEV probability density at `x`.
///
/// `-ln(scale) - (1 + xi) L - t` with `L` and `t` of the module doc. Inputs as
/// [`gev_pdf`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`gev_pdf`]; [`Error::NoValue`] outside the support (the
/// density is 0) or when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_extreme::gev::gev_ln_pdf;
/// // Gumbel at the mode: -1.
/// assert_eq!(gev_ln_pdf(0.0_f64, 0.0, 1.0, 0.0).unwrap(), -1.0);
/// ```
pub fn gev_ln_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None => Err(no_value("x is outside the support: the density is 0")),
        Some(l) => {
            let t = (-l).exp();
            value(-scale.ln() - (T::ONE + shape) * l - t)
        }
    }
}

/// The GEV distribution function `P(X <= x) = exp(-t)`.
///
/// `t = exp(-L)` of the module doc; 0 below and 1 above the support. Inputs as [`gev_pdf`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`gev_pdf`].
///
/// # Example
///
/// ```
/// use ricemath_extreme::gev::gev_cdf;
/// // Frechet type (shape 0.5) at x = loc: exp(-1).
/// let p = gev_cdf(3.0_f64, 3.0, 2.0, 0.5).unwrap();
/// assert!((p - 0.367_879_441_171_442_33).abs() < 1e-16);
/// ```
pub fn gev_cdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None if shape > T::ZERO => Ok(T::ZERO),
        None => Ok(T::ONE),
        Some(l) => value((-(-l).exp()).exp()),
    }
}

/// The GEV survival function `P(X > x) = 1 - exp(-t)`, computed as `-exp_m1(-t)`.
///
/// It keeps its relative accuracy in the upper tail, where `1 - cdf` cancels. 1 below and 0
/// above the support. Inputs as [`gev_pdf`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`gev_pdf`].
///
/// # Example
///
/// ```
/// use ricemath_extreme::gev::gev_sf;
/// // Gumbel far in the upper tail: about exp(-40).
/// let q = gev_sf(40.0_f64, 0.0, 1.0, 0.0).unwrap();
/// assert!((q / 4.248_354_255_291_589e-18 - 1.0).abs() < 1e-14);
/// ```
pub fn gev_sf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    match checked(x, loc, scale, shape)? {
        None if shape > T::ZERO => Ok(T::ONE),
        None => Ok(T::ZERO),
        Some(l) => value(-(-(-l).exp()).exp_m1()),
    }
}

/// The GEV quantile: the `x` with `cdf(x) = p`.
///
/// `loc + scale * w` with `y = -ln(p)` and `w = -ln(y) * exprel(-xi ln y)` (module doc).
/// `p` is finite in `[0, 1]`; `p = 0` gives the lower end `loc - scale / xi` (`xi > 0`),
/// `p = 1` the upper end (`xi < 0`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"`, `"loc"`, `"scale"` or `"shape"` for an input outside its
/// domain; [`Error::NoValue`] for an infinite end of the support or a result above the
/// largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_extreme::gev::gev_quantile;
/// // Gumbel median: -ln(ln 2).
/// let m = gev_quantile(0.5_f64, 0.0, 1.0, 0.0).unwrap();
/// assert!((m - 0.366_512_920_581_664_35).abs() < 1e-16);
/// ```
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
