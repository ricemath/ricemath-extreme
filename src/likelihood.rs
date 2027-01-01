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

/// Scores how well a GEV curve fits your block maxima. Use it to compare two curves: a higher score is a better fit.
///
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
/// # How it fits
///
/// It adds the values of [`gev_ln_pdf`](crate::gev::gev_ln_pdf) over the sample, and the result is the [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood). [`gev_fit_mle`](crate::gev_mle::gev_fit_mle) finds the curve with the best score. For values above a threshold, call [`gpd_log_likelihood`].
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#gev_log_likelihood`
/// <!-- end references -->
/// # See also
///
/// [`crate::gev_ln_pdf`] evaluates one log density.
/// [`crate::gev_fit_mle`] estimates parameters from the sample.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data and location/threshold and scale in U; log likelihood depends on U. Provenance: `spec/likelihood.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::gev_log_likelihood; assert!(gev_log_likelihood::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok()); assert!(gev_log_likelihood::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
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

/// Scores how well a GPD curve fits your values above a threshold. Use it to compare two curves: a higher score is a better fit.
///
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
/// # How it fits
///
/// It adds the values of [`gpd_ln_pdf`](crate::gpd::gpd_ln_pdf) over the sample, and the result is the [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood). [`gpd_fit_mle`](crate::gpd_mle::gpd_fit_mle) finds the curve with the best score. For block maxima, call [`gev_log_likelihood`].
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#gpd_log_likelihood`
/// <!-- end references -->
/// # See also
///
/// [`crate::gpd_ln_pdf`] evaluates one log density.
/// [`crate::gpd_fit_mle`] estimates parameters from the sample.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data and location/threshold and scale in U; log likelihood depends on U. Provenance: `spec/likelihood.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::gpd_log_likelihood; assert!(gpd_log_likelihood::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok()); assert!(gpd_log_likelihood::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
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

/// Scores how well a GEV curve fits the `r` largest values of each block, not only the largest. Use it when you keep several top values per year and want to use all of them.
///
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
/// # How it fits
///
/// For `r = 1` it is the same as [`gev_log_likelihood`]. [`point_process_log_likelihood`] is the model for all values above a threshold. This is the [order statistics](https://en.wikipedia.org/wiki/Order_statistic) form of the [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#gev_r_largest_log_likelihood`
/// <!-- end references -->
/// # See also
///
/// [`gev_log_likelihood`] is the case `r = 1`.
/// [`point_process_log_likelihood`] is the model for exceedances.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, loc and scale in U; r counts values; log likelihood depends on U. Provenance: `spec/rlargest_pp.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::gev_r_largest_log_likelihood; assert!(gev_r_largest_log_likelihood::<f32>(&[1.0, 0.0], 2, 0.0, 1.0, 0.0).is_ok()); assert!(gev_r_largest_log_likelihood::<f64>(&[1.0, 0.0], 2, 0.0, 1.0, 0.0).is_ok());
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

/// Scores how well a GEV curve fits all values above a threshold, with their number and their size. Use it when you have a threshold and want one curve for the number of exceedances and for their size.
///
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
/// # How it fits
///
/// [`gev_r_largest_log_likelihood`] is the model for the largest values of each block. [`gpd_log_likelihood`] scores the sizes only and ignores how often the threshold is passed. The model is a [Poisson point process](https://en.wikipedia.org/wiki/Poisson_point_process).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#point_process_log_likelihood`
/// <!-- end references -->
/// # See also
///
/// [`gev_r_largest_log_likelihood`] is the model for the largest values of each block.
/// [`gpd_log_likelihood`] ignores the rate of exceedances.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, threshold, loc, scale in U; blocks counts exposure in blocks; log likelihood depends on U. Provenance: `spec/rlargest_pp.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::point_process_log_likelihood; assert!(point_process_log_likelihood::<f32>(&[], 0.0, 2.0, 0.0, 1.0, 0.0).is_ok()); assert!(point_process_log_likelihood::<f64>(&[], 0.0, 2.0, 0.0, 1.0, 0.0).is_ok());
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
        let sx = q * z * z * inv2;
        let ddl = [
            [-shape * ms, ms, mx],
            [ms, q * q * z * (T::TWO + u) * inv2, sx],
            [mx, sx, z * z * z * rpp],
        ];
        for (i, ((g, row), (&li, second))) in score
            .iter_mut()
            .zip(&mut info)
            .zip(dl.iter().zip(ddl))
            .enumerate()
        {
            *g =
                *g + (a * li - if i == 1 { q } else { T::ZERO } - if i == 2 { l } else { T::ZERO });
            for (j, ((h, lij), &lj)) in row.iter_mut().zip(second).zip(&dl).enumerate() {
                let cross =
                    (if i == 2 { lj } else { T::ZERO }) + (if j == 2 { li } else { T::ZERO });
                let term = if !gev && ((i == 1 && j == 2) || (i == 2 && j == 1)) {
                    // This cross derivative vanishes exactly at z=1.
                    q * z * (z - T::ONE) * inv2
                } else {
                    -(a * lij - e * (li * lj) - cross
                        + if i == 1 && j == 1 { q * q } else { T::ZERO })
                };
                *h = *h + term;
            }
        }
    }
    Ok((score, info))
}

/// Check every requested result component for overflow.
fn finite_vector<T: Float, const N: usize>(v: [T; N]) -> Result<[T; N], Error> {
    for &x in &v {
        value(x)?;
    }
    Ok(v)
}

/// Gives the slope of the GEV log-likelihood in `loc`, `scale` and `shape`. Use it to see how far a fit is from the best point, where the slope is 0.
///
/// Score of the GEV log-likelihood in `(loc, scale, shape)` coordinates.
///
/// # Usage
/// Use this for the gradient of [`gev_log_likelihood`] at supplied parameters.
/// `data` holds at least one finite value; `scale` is positive; the result order is `(loc, scale, shape)`.
///
/// # How it fits
///
/// It is the first derivative of [`gev_log_likelihood`]. [`gev_observed_information`] gives the second derivatives. The slope is the [score](https://en.wikipedia.org/wiki/Score_(statistics)) of the sample.
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#gev_score`
/// <!-- end references -->
/// # See also
/// [`gev_observed_information`] gives the second derivatives.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming data, loc, scale or shape in signature order.
/// Returns [`Error::NoValue`] outside the open support or for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_extreme::likelihood::gev_score;
/// assert_eq!(gev_score(&[0.0_f64], 0.0, 1.0, 0.0).unwrap(), [0.0, -1.0, 0.0]);
/// ```
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: score components in inverse parameter units; order (loc, scale, shape); data and scale in U. Provenance: `spec/likelihood_info.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::gev_score; assert!(gev_score::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok()); assert!(gev_score::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
pub fn gev_score<T: Float>(data: &[T], loc: T, scale: T, shape: T) -> Result<[T; 3], Error> {
    finite_vector(derivatives(data, loc, scale, shape, true)?.0)
}

/// Gives the curvature of the GEV log-likelihood in `loc`, `scale` and `shape`. Use it to find how well your data pin down the three numbers.
///
/// Negative Hessian of the GEV log-likelihood in `(loc, scale, shape)` coordinates.
///
/// # Usage
/// Use this for the curvature of [`gev_log_likelihood`] at supplied parameters.
/// The matrix is the information, not a covariance matrix; invert it before you use it as one.
///
/// # How it fits
///
/// It is the negative of the second derivatives of [`gev_log_likelihood`]. Invert it to get a covariance matrix, and pass that to [`gev_return_level_variance`](crate::return_level::gev_return_level_variance). [`gev_score`] gives the first derivatives. The matrix is the [observed information](https://en.wikipedia.org/wiki/Observed_information).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#gev_observed_information`
/// <!-- end references -->
/// # See also
/// [`gev_score`] gives the first derivatives.
/// [`crate::return_level::gev_return_level_variance`] takes a covariance matrix in the same order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming data, loc, scale or shape in signature order.
/// Returns [`Error::NoValue`] outside the open support or for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_extreme::likelihood::gev_observed_information;
/// let info = gev_observed_information(&[0.0_f64], 0.0, 1.0, 0.0).unwrap();
/// assert_eq!(info[0][0], 1.0);
/// ```
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: information entries in inverse parameter product units; order (loc, scale, shape); data and scale in U. Provenance: `spec/likelihood_info.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::gev_observed_information; assert!(gev_observed_information::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok()); assert!(gev_observed_information::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
pub fn gev_observed_information<T: Float>(
    data: &[T],
    loc: T,
    scale: T,
    shape: T,
) -> Result<[[T; 3]; 3], Error> {
    let info = derivatives(data, loc, scale, shape, true)?.1;
    for row in info {
        finite_vector(row)?;
    }
    Ok(info)
}

/// Gives the slope of the GPD log-likelihood in `scale` and `shape` at a fixed threshold. Use it to see how far a fit is from the best point, where the slope is 0.
///
/// Score of the GPD log-likelihood in `(scale, shape)` at a fixed threshold.
///
/// # Usage
/// Use this for the gradient of [`gpd_log_likelihood`] at supplied parameters.
/// Pass observations in original units; the result order is `(scale, shape)`.
///
/// # How it fits
///
/// It is the first derivative of [`gpd_log_likelihood`]. [`gpd_observed_information`] gives the second derivatives. The slope is the [score](https://en.wikipedia.org/wiki/Score_(statistics)) of the sample.
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#gpd_score`
/// <!-- end references -->
/// # See also
/// [`gpd_observed_information`] gives the second derivatives.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming data, threshold, scale or shape in signature order.
/// Returns [`Error::NoValue`] outside the support or for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_extreme::likelihood::gpd_score;
/// assert_eq!(gpd_score(&[0.0_f64], 0.0, 1.0, 0.0).unwrap(), [-1.0, 0.0]);
/// ```
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: score components in inverse parameter units; order (scale, shape); data and scale in U. Provenance: `spec/likelihood_info.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::gpd_score; assert!(gpd_score::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok()); assert!(gpd_score::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
pub fn gpd_score<T: Float>(data: &[T], threshold: T, scale: T, shape: T) -> Result<[T; 2], Error> {
    let [_, s, x] = derivatives(data, threshold, scale, shape, false)?.0;
    finite_vector([s, x])
}

/// Gives the curvature of the GPD log-likelihood in `scale` and `shape` at a fixed threshold. Use it to find how well your data pin down the two numbers.
///
/// Negative Hessian of the GPD log-likelihood in `(scale, shape)` at a fixed threshold.
///
/// # Usage
/// Use this for the curvature of [`gpd_log_likelihood`] at supplied parameters.
/// The matrix is the information, not a covariance matrix, and has no entry for the exceedance rate.
///
/// # How it fits
///
/// It is the negative of the second derivatives of [`gpd_log_likelihood`]. Invert it to get a covariance matrix. [`gpd_score`] gives the first derivatives. The matrix is the [observed information](https://en.wikipedia.org/wiki/Observed_information).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/likelihood.md#gpd_observed_information`
/// <!-- end references -->
/// # See also
/// [`gpd_score`] gives the first derivatives.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming data, threshold, scale or shape in signature order.
/// Returns [`Error::NoValue`] outside the support or for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_extreme::likelihood::gpd_observed_information;
/// let info = gpd_observed_information(&[0.0_f64], 0.0, 1.0, 0.0).unwrap();
/// assert_eq!(info[0][0], -1.0);
/// ```
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: information entries in inverse parameter product units; order (scale, shape); data and scale in U. Provenance: `spec/likelihood_info.yaml` (read status there).
///
///     use ricemath_extreme::likelihood::gpd_observed_information; assert!(gpd_observed_information::<f32>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok()); assert!(gpd_observed_information::<f64>(&[0.0, 1.0, 2.0], 0.0, 1.0, 0.0).is_ok());
pub fn gpd_observed_information<T: Float>(
    data: &[T],
    threshold: T,
    scale: T,
    shape: T,
) -> Result<[[T; 2]; 2], Error> {
    let [_, [_, ss, sx], [_, xs, xx]] = derivatives(data, threshold, scale, shape, false)?.1;
    Ok([finite_vector([ss, sx])?, finite_vector([xs, xx])?])
}

#[rustfmt::skip]
#[path = "generated/likelihood.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::ratio_derivatives;

    #[test]
    fn half_boundary_first_derivative() {
        // At 1/2 the derivative reduces to 4/3 - 4 ln(3/2).
        let expected = 4.0 / 3.0 - 4.0 * libm::log(1.5);
        let (first, _) = ratio_derivatives(0.5_f64, 2.0 * libm::log(1.5));
        assert_eq!(first.to_bits(), expected.to_bits());
    }
}


use crate::uncertain::{Measured, Uncertain, UncertainError};

/// Propagate independent observations and shared parameters through a likelihood sum.
fn likelihood_uncertainty<const N: usize>(
    data: &[Measured<f64>],
    params: [Measured<f64>; N],
    names: [&'static str; N],
    work: &mut [f64],
    plain: impl Fn(&[f64], &[f64; N]) -> Result<f64, Error>,
    observation_slope: impl Fn(usize, f64) -> f64,
) -> Result<Uncertain<f64>, UncertainError> {
    let sample = crate::numeric_slope::sample(data, work)?;
    let values = params.map(|p| p.value());
    let deviations = params.map(|p| p.std_dev());
    let value = plain(sample, &values)?;
    let ([mut sd], warning) = crate::numeric_slope::std_devs(
        |x| plain(sample, x).ok().map(|v| [v]), &names, &values, &deviations,
    )?;
    for (i, x) in data.iter().enumerate() {
        if x.std_dev() > 0.0 {
            sd = libm::hypot(sd, observation_slope(i, x.value()) * x.std_dev());
        }
    }
    crate::numeric_slope::finish(value, sd, warning)
}

/// Derivative of a log-density contribution with respect to its observation.
fn observation_slope(x: f64, loc: f64, scale: f64, shape: f64, last: bool) -> f64 {
    let z = (x - loc) / scale;
    let tail = if last { libm::exp(-z * log1p_ratio(shape * z)) } else { 0.0 };
    (tail - (1.0 + shape)) / (scale * (1.0 + shape * z))
}

/// Independent-input uncertainty of [`gev_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::gev_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = gev_log_likelihood_u(&[m(1.0), m(2.0)], m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`gev_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gev_log_likelihood_u`
/// <!-- end references -->
pub fn gev_log_likelihood_u(data: &[Measured<f64>], loc: Measured<f64>, scale: Measured<f64>, shape: Measured<f64>, work: &mut [f64]) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(data, [loc, scale, shape], ["loc", "scale", "shape"], work,
        |sample, x| gev_log_likelihood(sample, x[0], x[1], x[2]),
        |_i, x| observation_slope(x, loc.value(), scale.value(), shape.value(), true))
}

/// Independent-input uncertainty of [`gpd_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::gpd_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = gpd_log_likelihood_u(&[m(1.0), m(2.0)], m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`gpd_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gpd_log_likelihood_u`
/// <!-- end references -->
pub fn gpd_log_likelihood_u(data: &[Measured<f64>], threshold: Measured<f64>, scale: Measured<f64>, shape: Measured<f64>, work: &mut [f64]) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(data, [threshold, scale, shape], ["threshold", "scale", "shape"], work,
        |sample, x| gpd_log_likelihood(sample, x[0], x[1], x[2]),
        |_i, x| observation_slope(x, threshold.value(), scale.value(), shape.value(), false))
}

/// Independent-input uncertainty of [`gev_r_largest_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::gev_r_largest_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = gev_r_largest_log_likelihood_u(&[m(2.0), m(1.0)], 2, m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`gev_r_largest_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gev_r_largest_log_likelihood_u`
/// <!-- end references -->
pub fn gev_r_largest_log_likelihood_u(data: &[Measured<f64>], r: usize, loc: Measured<f64>, scale: Measured<f64>, shape: Measured<f64>, work: &mut [f64]) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(data, [loc, scale, shape], ["loc", "scale", "shape"], work,
        |sample, x| gev_r_largest_log_likelihood(sample, r, x[0], x[1], x[2]),
        |i, x| observation_slope(x, loc.value(), scale.value(), shape.value(), (i + 1) % r == 0))
}

/// Independent-input uncertainty of [`point_process_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::point_process_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = point_process_log_likelihood_u(&[m(1.0), m(2.0)], m(0.0), m(1.0), m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`point_process_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#point_process_log_likelihood_u`
/// <!-- end references -->
pub fn point_process_log_likelihood_u(data: &[Measured<f64>], threshold: Measured<f64>, blocks: Measured<f64>, loc: Measured<f64>, scale: Measured<f64>, shape: Measured<f64>, work: &mut [f64]) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(data, [threshold, blocks, loc, scale, shape], ["threshold", "blocks", "loc", "scale", "shape"], work,
        |sample, x| point_process_log_likelihood(sample, x[0], x[1], x[2], x[3], x[4]),
        |_i, x| observation_slope(x, loc.value(), scale.value(), shape.value(), false))
}
