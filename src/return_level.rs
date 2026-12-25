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
use crate::special::{exprel, log1p_ratio};

/// Gives the level that a block maximum passes once in a given number of blocks, on average. Use it for questions such as "how high is the 100-year flood?".
///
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
/// # Usage
///
/// Use this for a block-maximum level with a specified return period.
/// Use [`crate::gev_quantile`] when the input is a non-exceedance probability instead.
/// `period` is a finite number of blocks greater than 1, not a probability or elapsed time.
/// `loc` and positive `scale` use the data unit; the returned level uses that unit.
/// `loc` and dimensionless `shape` must be finite; shape zero is valid.
/// Convert years to blocks first when blocks are not annual.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `period` or `period <= 1`, non-finite `loc`
/// or `shape`, or non-finite or non-positive `scale`, naming the first invalid argument.
/// [`Error::NoValue`] when the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_return_level;
/// // At shape one, the level for period two is 1 / ln(2) - 1.
/// let level = gev_return_level(2.0_f64, 0.0, 1.0, 1.0).unwrap();
/// assert!((level - (1.0 / core::f64::consts::LN_2 - 1.0)).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Fit the curve first with [`gev_fit_pwm`](crate::pwm_fit::gev_fit_pwm) or [`gev_fit_mle`](crate::gev_mle::gev_fit_mle). [`gev_return_period`] does the reverse and finds the period for a level. [`gev_quantile`](crate::gev::gev_quantile) starts from a probability and not from a period. [`gev_return_level_variance`] gives the uncertainty of the result. For values above a threshold, call [`gpd_return_level`]. See [return period](https://en.wikipedia.org/wiki/Return_period).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gev_return_level`
/// <!-- end references -->
/// # See also
///
/// - [`crate::gev_quantile`]: level from a non-exceedance probability.
/// - [`gpd_return_level`]: level from an observation period and exceedance rate.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: location/threshold, scale and result in U; period, rate and shape dimensionless. Provenance: `spec/return_level.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gev_return_level; assert!(gev_return_level::<f32>(10.0, 0.0, 1.0, 0.0).is_ok()); assert!(gev_return_level::<f64>(10.0, 0.0, 1.0, 0.0).is_ok());
pub fn gev_return_level<T: Float>(period: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    if !period.is_finite() || period <= T::ONE {
        return Err(invalid("period", "must be finite and greater than 1"));
    }
    check_params(loc, scale, shape)?;
    let y = -(-T::ONE / period).ln_1p();
    let ly = y.ln();
    value(loc + scale * (-ly * exprel(-shape * ly)))
}

/// Gives the level that your data pass once in a given number of observations, on average. Use it for the return level when you work with values above a threshold.
///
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
/// # Usage
///
/// Use this for a level exceeded once per `period` observations on average.
/// Use [`crate::gpd_quantile`] for a probability conditional on exceeding the threshold.
/// `period` must be finite and positive; finite `rate` in `(0, 1]` is the exceedance probability.
/// `period * rate` must be at least 1; equality returns the threshold.
/// Finite `threshold` and positive finite `scale` use the data unit, as does the result.
/// `shape` is finite and dimensionless. Do not pass an exceedance count as `rate`.
/// Count observations, not blocks or years, in `period`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or non-positive `period` or `scale`, non-finite
/// `rate` or `rate` outside `(0, 1]`, or non-finite `threshold` or `shape`, naming the
/// first invalid argument. [`Error::NoValue`] if `period * rate < 1` (the level is below the
/// threshold), or if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_return_level;
/// // One expected exceedance gives exactly the threshold.
/// let level = gpd_return_level(4.0_f64, 0.25, 2.0, 1.5, 0.4).unwrap();
/// assert_eq!(level.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Fit the curve first with [`gpd_fit_pwm`](crate::pwm_fit::gpd_fit_pwm) or [`gpd_fit_mle`](crate::gpd_mle::gpd_fit_mle), and take `rate` from your data. [`gpd_return_period`] does the reverse. [`gpd_quantile`](crate::gpd::gpd_quantile) starts from a probability and not from a period. For block maxima, call [`gev_return_level`]. See [return period](https://en.wikipedia.org/wiki/Return_period).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gpd_return_level`
/// <!-- end references -->
/// # See also
///
/// - [`crate::gpd_quantile`]: level from a conditional non-exceedance probability.
/// - [`gev_return_level`]: level for block maxima.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: location/threshold, scale and result in U; period, rate and shape dimensionless. Provenance: `spec/return_level.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gpd_return_level; assert!(gpd_return_level::<f32>(10.0, 0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_return_level::<f64>(10.0, 0.5, 0.0, 1.0, 0.0).is_ok());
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

/// `h(u) = (1 - e^u + u e^u) / u^2`, with `h(0) = 1 / 2`; a series for `|u| < 0.5`.
fn delta_h<T: Float>(u: T) -> T {
    if u.abs() < T::HALF {
        // sum_k (k + 1) u^k / (k + 2)!, each term from the one before.
        let mut term = T::HALF;
        let mut sum = term;
        for k in 1..18_u32 {
            let kf = T::from_f64(f64::from(k));
            term = term * u * (kf + T::ONE) / (kf * (kf + T::TWO));
            sum = sum + term;
        }
        sum
    } else {
        (u * u.exp() - u.exp_m1()) / (u * u)
    }
}

fn gev_gradient_checked<T: Float>(period: T, scale: T, shape: T) -> Result<[T; 3], Error> {
    let ly = (-(-T::ONE / period).ln_1p()).ln();
    let u = -shape * ly;
    Ok([
        T::ONE,
        value(-ly * exprel(u))?,
        value(scale * ly * ly * delta_h(u))?,
    ])
}

/// Gives how much the GEV return level changes when you change `loc`, `scale` or `shape` a little. Use it to find which number matters most for the level.
///
/// The gradient of the GEV return level with respect to `(loc, scale, shape)`.
///
/// With `ly = ln(-ln_1p(-1 / period))` and `u = -shape * ly`, the gradient is
/// `[1, -ly * exprel(u), scale * ly^2 * h(u)]`, where
/// `h(u) = (1 - e^u + u e^u) / u^2` (a series for `|u| < 0.5`).
///
/// # Usage
///
/// Use this to see how the level of [`gev_return_level`] changes with each parameter.
/// The arguments have the same domains as those of that function.
///
/// # How it fits
///
/// It is the gradient of [`gev_return_level`]. [`gev_return_level_variance`] combines it with a covariance matrix by the [delta method](https://en.wikipedia.org/wiki/Delta_method).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gev_return_level_gradient`
/// <!-- end references -->
/// # See also
///
/// - [`gev_return_level_variance`]: delta-method variance from this gradient.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the first invalid argument's name (as for
/// `gev_return_level`), or [`Error::NoValue`] when a component is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::return_level::gev_return_level_gradient;
/// let g = gev_return_level_gradient(100.0_f64, 0.0, 1.0, 0.0).unwrap();
/// assert_eq!(g[0], 1.0);
/// ```
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: result in U per parameter unit, ordered (loc, scale, shape); period and shape dimensionless. Provenance: `spec/return_level_delta.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gev_return_level_gradient; assert!(gev_return_level_gradient::<f32>(10.0, 0.0, 1.0, 0.0).is_ok()); assert!(gev_return_level_gradient::<f64>(10.0, 0.0, 1.0, 0.0).is_ok());
pub fn gev_return_level_gradient<T: Float>(
    period: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<[T; 3], Error> {
    if !period.is_finite() || period <= T::ONE {
        return Err(invalid("period", "must be finite and greater than 1"));
    }
    check_params(loc, scale, shape)?;
    gev_gradient_checked(period, scale, shape)
}

/// Checks `cov` (finite, symmetric) and returns `g' cov g`.
fn quadratic_form<T: Float>(g: &[T; 3], cov: &[[T; 3]; 3]) -> Result<T, Error> {
    for (i, row) in cov.iter().enumerate() {
        for (j, &c) in row.iter().enumerate() {
            if !c.is_finite() || cov.get(j).and_then(|r| r.get(i)) != Some(&c) {
                return Err(invalid("cov", "must be finite and symmetric"));
            }
        }
    }
    let mut sum = T::ZERO;
    for (&gi, row) in g.iter().zip(cov) {
        for (&gj, &c) in g.iter().zip(row) {
            sum = sum + gi * c * gj;
        }
    }
    if sum < T::ZERO {
        return Err(no_value(
            "the covariance matrix is not positive semi-definite",
        ));
    }
    value(sum)
}

/// Gives the variance of the GEV return level that comes from the uncertainty of the fitted numbers. Use it to put an error bar on a return level.
///
/// The delta-method variance of the GEV return level, `g' cov g`.
///
/// `cov` is the covariance matrix of `(loc, scale, shape)`: finite and symmetric.
///
/// # Usage
///
/// Use this for the uncertainty of [`gev_return_level`] when you have a parameter covariance.
/// The result is a variance, in the square of the data unit, not a standard error.
///
/// # How it fits
///
/// It uses the gradient of [`gev_return_level_gradient`] and a covariance matrix, for example the inverse of [`gev_observed_information`](crate::likelihood::gev_observed_information). [`gev_return_level_interval`] turns the variance into an interval. This is the [delta method](https://en.wikipedia.org/wiki/Delta_method).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gev_return_level_variance`
/// <!-- end references -->
/// # See also
///
/// - [`gev_return_level_gradient`]: the gradient `g`.
/// - [`crate::likelihood::gev_observed_information`]: information, the inverse of a covariance.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the argument name (`"cov"` for a bad matrix), or
/// [`Error::NoValue`] when the result is negative or not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::return_level::gev_return_level_variance;
/// let cov = [[1.0_f64, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
/// assert_eq!(gev_return_level_variance(100.0_f64, 0.0, 1.0, 0.0, &cov).unwrap(), 1.0);
/// ```
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: result in U squared; covariance entry (i,j) in `unit_i unit_j`, ordered (loc, scale, shape). Provenance: `spec/return_level_delta.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gev_return_level_variance; assert!(gev_return_level_variance::<f32>(10.0, 0.0, 1.0, 0.0, &[[0.0; 3]; 3]).is_ok()); assert!(gev_return_level_variance::<f64>(10.0, 0.0, 1.0, 0.0, &[[0.0; 3]; 3]).is_ok());
pub fn gev_return_level_variance<T: Float>(
    period: T,
    loc: T,
    scale: T,
    shape: T,
    cov: &[[T; 3]; 3],
) -> Result<T, Error> {
    let g = gev_return_level_gradient(period, loc, scale, shape)?;
    quadratic_form(&g, cov)
}

/// Gives how much the GPD return level changes when you change `rate`, `scale` or `shape` a little. Use it to find which number matters most for the level.
///
/// The gradient of the GPD return level with respect to `(rate, scale, shape)`.
///
/// With `l = ln(period * rate)`, the gradient is
/// `[scale * exp(shape * l) / rate, l * exprel(shape * l), scale * l^2 * h(shape * l)]`.
///
/// # Usage
///
/// Use this to see how the level of [`gpd_return_level`] changes with rate, scale and shape.
/// The arguments have the same domains as those of that function; the threshold is held fixed.
///
/// # How it fits
///
/// It is the gradient of [`gpd_return_level`]. [`gpd_return_level_variance`] combines it with a covariance matrix by the [delta method](https://en.wikipedia.org/wiki/Delta_method).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gpd_return_level_gradient`
/// <!-- end references -->
/// # See also
///
/// - [`gpd_return_level_variance`]: delta-method variance from this gradient.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the first invalid argument's name, or
/// [`Error::NoValue`] if `period * rate < 1` or a component is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::return_level::gpd_return_level_gradient;
/// let g = gpd_return_level_gradient(100.0_f64, 0.5, 0.0, 2.0, 0.0).unwrap();
/// assert_eq!(g[0], 4.0);
/// ```
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: result in U per parameter unit, ordered (rate, scale, shape); period and shape dimensionless. Provenance: `spec/return_level_delta.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gpd_return_level_gradient; assert!(gpd_return_level_gradient::<f32>(10.0, 0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_return_level_gradient::<f64>(10.0, 0.5, 0.0, 1.0, 0.0).is_ok());
pub fn gpd_return_level_gradient<T: Float>(
    period: T,
    rate: T,
    threshold: T,
    scale: T,
    shape: T,
) -> Result<[T; 3], Error> {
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
    let l = m.ln();
    let u = shape * l;
    Ok([
        value(scale * u.exp() / rate)?,
        value(l * exprel(u))?,
        value(scale * l * l * delta_h(u))?,
    ])
}

/// Gives the variance of the GPD return level that comes from the uncertainty of the fitted numbers. Use it to put an error bar on a return level.
///
/// The delta-method variance of the GPD return level, `g' cov g`.
///
/// `cov` is the covariance matrix of `(rate, scale, shape)`: finite and symmetric.
///
/// # Usage
///
/// Use this for the uncertainty of [`gpd_return_level`] when you have a covariance matrix.
/// The result is a variance, in the square of the data unit, not a standard error.
///
/// # How it fits
///
/// It uses the gradient of [`gpd_return_level_gradient`] and a covariance matrix of `(rate, scale, shape)`. [`gpd_return_level_interval`] turns the variance into an interval. This is the [delta method](https://en.wikipedia.org/wiki/Delta_method).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gpd_return_level_variance`
/// <!-- end references -->
/// # See also
///
/// - [`gpd_return_level_gradient`]: the gradient `g`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the argument name (`"cov"` for a bad matrix), or
/// [`Error::NoValue`] when the result is negative or not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::return_level::gpd_return_level_variance;
/// let cov = [[0.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]];
/// assert_eq!(gpd_return_level_variance(100.0_f64, 0.5, 0.0, 2.0, 0.0, &cov).unwrap().is_finite(), true);
/// ```
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: result in U squared; covariance in product units of (rate, scale, shape). Provenance: `spec/return_level_delta.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gpd_return_level_variance; assert!(gpd_return_level_variance::<f32>(10.0, 0.5, 0.0, 1.0, 0.0, &[[0.0; 3]; 3]).is_ok()); assert!(gpd_return_level_variance::<f64>(10.0, 0.5, 0.0, 1.0, 0.0, &[[0.0; 3]; 3]).is_ok());
pub fn gpd_return_level_variance<T: Float>(
    period: T,
    rate: T,
    threshold: T,
    scale: T,
    shape: T,
    cov: &[[T; 3]; 3],
) -> Result<T, Error> {
    let g = gpd_return_level_gradient(period, rate, threshold, scale, shape)?;
    quadratic_form(&g, cov)
}

/// Gives how many blocks pass, on average, between two block maxima above a level. Use it to ask "how often is this level passed?".
///
/// The return period in blocks of a GEV level, `1 / P(X > level)`.
///
/// # Usage
/// Use to invert [`gev_return_level`]; shape follows the positive heavy-tail convention.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs or nonpositive scale, in
/// argument order. At or above an upper end, or on overflow, returns [`Error::NoValue`].
/// At or below a lower end the period is one block.
/// # Examples
/// ```
/// use ricemath_extreme::return_level::gev_return_period;
/// assert_eq!(gev_return_period(-2.0_f64, 0.0, 1.0, 1.0).unwrap(), 1.0);
/// ```
/// # How it fits
///
/// It is the inverse of [`gev_return_level`]. It equals `1` divided by the result of [`gev_sf`](crate::gev::gev_sf). [`gpd_return_period`] is the twin for values above a threshold. See [return period](https://en.wikipedia.org/wiki/Return_period).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gev_return_period`
/// <!-- end references -->
/// # See also
/// [`crate::gev_sf`] computes the survival probability directly with `exp_m1`.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: level, loc, scale in U; result counts blocks; shape dimensionless. Provenance: `spec/return_period.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gev_return_period; assert!(gev_return_period::<f32>(1.0, 0.0, 1.0, 0.0).is_ok()); assert!(gev_return_period::<f64>(1.0, 0.0, 1.0, 0.0).is_ok());
pub fn gev_return_period<T: Float>(level: T, loc: T, scale: T, shape: T) -> Result<T, Error> {
    check_finite("level", level)?;
    check_params(loc, scale, shape)?;
    value(T::ONE / crate::gev::gev_sf(level, loc, scale, shape)?)
}

/// Gives how many observations pass, on average, between two values above a level. Use it to ask "how often is this level passed?".
///
/// The return period in observations of a GPD level, `exp(L) / rate`.
///
/// # Usage
/// `rate` is the exceedance probability in `(0, 1]`; threshold is fixed.
/// `L = z log1p(shape z) / (shape z)`, with `z = (level - threshold) / scale`.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, a bad rate, nonpositive
/// scale or a level below threshold. At or above the upper end, or on overflow,
/// returns [`Error::NoValue`]. Checks follow argument order.
/// # Examples
/// ```
/// use ricemath_extreme::return_level::gpd_return_period;
/// assert_eq!(gpd_return_period(0.0_f64, 0.5, 0.0, 1.0, 0.0).unwrap(), 2.0);
/// ```
/// # How it fits
///
/// It is the inverse of [`gpd_return_level`]. [`gev_return_period`] is the twin for block maxima. See [return period](https://en.wikipedia.org/wiki/Return_period).
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gpd_return_period`
/// <!-- end references -->
/// # See also
/// [`gpd_return_level`] inverts this function.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: level, threshold, scale in U; result counts observations; rate and shape dimensionless. Provenance: `spec/return_period.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gpd_return_period; assert!(gpd_return_period::<f32>(1.0, 0.5, 0.0, 1.0, 0.0).is_ok()); assert!(gpd_return_period::<f64>(1.0, 0.5, 0.0, 1.0, 0.0).is_ok());
pub fn gpd_return_period<T: Float>(
    level: T,
    rate: T,
    threshold: T,
    scale: T,
    shape: T,
) -> Result<T, Error> {
    check_finite("level", level)?;
    if threshold.is_finite() && level < threshold {
        return Err(invalid("level", "must be at least the threshold"));
    }
    if !rate.is_finite() || rate <= T::ZERO || rate > T::ONE {
        return Err(invalid(
            "rate",
            "must be finite, greater than 0 and at most 1",
        ));
    }
    check_finite("threshold", threshold)?;
    check_positive("scale", scale)?;
    check_finite("shape", shape)?;
    let z = value((level - threshold) / scale)?;
    let u = shape * z;
    if u <= -T::ONE {
        return Err(no_value("level is at or above the upper end"));
    }
    value((z * log1p_ratio(u)).exp() / rate)
}

/// Gives a range around a GEV return level that reflects the uncertainty of the fit. Use it to report a return level with its error.
///
/// The GEV normal-approximation return-level interval, `level +/- z sqrt(variance)`.
///
/// # Usage
/// Supply the covariance of `(loc, scale, shape)` and a positive normal critical value `z`.
/// This delta-method interval can extend beyond the fitted distribution's support.
/// # Errors
/// Propagates [`gev_return_level_variance`] errors. Invalid `z` gives
/// [`Error::InvalidInput`]; nonfinite bounds give [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_extreme::return_level::gev_return_level_interval;
/// let c = [[0.0_f64; 3]; 3];
/// let [lo, hi] = gev_return_level_interval(10.0, 0.0, 1.0, 0.0, &c, 1.96).unwrap();
/// assert_eq!(lo, hi);
/// ```
/// # How it fits
///
/// It takes the variance of [`gev_return_level_variance`] and adds and subtracts `z` standard deviations ([confidence interval](https://en.wikipedia.org/wiki/Confidence_interval)). The result is only approximate. [`gpd_return_level_interval`] is the twin for values above a threshold.
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gev_return_level_interval`
/// <!-- end references -->
/// # See also
/// [`gev_return_level`] gives the midpoint.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: bounds in U; covariance in product units of (loc, scale, shape); z dimensionless. Provenance: `spec/return_level_delta.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gev_return_level_interval; assert!(gev_return_level_interval::<f32>(10.0, 0.0, 1.0, 0.0, &[[0.0; 3]; 3], 1.96).is_ok()); assert!(gev_return_level_interval::<f64>(10.0, 0.0, 1.0, 0.0, &[[0.0; 3]; 3], 1.96).is_ok());
pub fn gev_return_level_interval<T: Float>(
    period: T,
    loc: T,
    scale: T,
    shape: T,
    cov: &[[T; 3]; 3],
    z: T,
) -> Result<[T; 2], Error> {
    let variance = gev_return_level_variance(period, loc, scale, shape, cov)?;
    check_positive("z", z)?;
    let level = gev_return_level(period, loc, scale, shape)?;
    let width = z * variance.sqrt();
    Ok([value(level - width)?, value(level + width)?])
}

/// Gives a range around a GPD return level that reflects the uncertainty of the fit. Use it to report a return level with its error.
///
/// The GPD normal-approximation return-level interval, `level +/- z sqrt(variance)`.
///
/// # Usage
/// Supply the covariance of `(rate, scale, shape)` with threshold fixed, and finite `z > 0`.
/// Bounds are in the data unit and can extend below the threshold or beyond the support.
/// # Errors
/// Propagates [`gpd_return_level_variance`] errors. Invalid `z` gives
/// [`Error::InvalidInput`]; nonfinite bounds give [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_extreme::return_level::gpd_return_level_interval;
/// let c = [[0.0_f64; 3]; 3];
/// let [lo, hi] = gpd_return_level_interval(10.0, 0.5, 0.0, 1.0, 0.0, &c, 1.96).unwrap();
/// assert_eq!(lo, hi);
/// ```
/// # How it fits
///
/// It takes the variance of [`gpd_return_level_variance`] and adds and subtracts `z` standard deviations ([confidence interval](https://en.wikipedia.org/wiki/Confidence_interval)). The result is only approximate. [`gev_return_level_interval`] is the twin for block maxima.
///
/// # References
/// - `coles2001`: formula, locator missing, read none
/// - Method: `docs/methods/return_level.md#gpd_return_level_interval`
/// <!-- end references -->
/// # See also
/// [`gpd_return_level`] gives the midpoint.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: bounds in U; covariance in product units of (rate, scale, shape); z dimensionless. Provenance: `spec/return_level_delta.yaml` (read status there).
///
///     use ricemath_extreme::return_level::gpd_return_level_interval; assert!(gpd_return_level_interval::<f32>(10.0, 0.5, 0.0, 1.0, 0.0, &[[0.0; 3]; 3], 1.96).is_ok()); assert!(gpd_return_level_interval::<f64>(10.0, 0.5, 0.0, 1.0, 0.0, &[[0.0; 3]; 3], 1.96).is_ok());
pub fn gpd_return_level_interval<T: Float>(
    period: T,
    rate: T,
    threshold: T,
    scale: T,
    shape: T,
    cov: &[[T; 3]; 3],
    z: T,
) -> Result<[T; 2], Error> {
    let variance = gpd_return_level_variance(period, rate, threshold, scale, shape, cov)?;
    check_positive("z", z)?;
    let level = gpd_return_level(period, rate, threshold, scale, shape)?;
    let width = z * variance.sqrt();
    Ok([value(level - width)?, value(level + width)?])
}

#[cfg(test)]
mod mutation_tests {
    use super::delta_h;

    #[test]
    fn negative_half_uses_closed_form() {
        // At -1/2, exact mathematics reduces h to 4 - 6 / sqrt(e).
        let expected = 4.0 - 6.0 * libm::exp(-0.5);
        assert_eq!(delta_h(-0.5_f64).to_bits(), expected.to_bits());
    }
}
