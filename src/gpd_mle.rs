//! The maximum likelihood fit of a GPD to the exceedances over a known threshold.
//!
//! Implemented with the private Newton maximizer in `src/newton.rs`; fixture replay
//! and invariants are tested in `tests/gpd_mle.rs` (spec: `spec/gpd_mle.yaml`).
//!
//! Public signature:
//!
//! ```text
//! pub fn gpd_fit_mle<T: Float>(data: &[T], threshold: T) -> Result<Params<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `gpd_fit_mle`,
//! one row for each field (`variant` `<sample>/loc`, `/scale`, `/shape`; `a1` is the
//! threshold). The result has `loc = threshold` exactly.
//!
//! Inputs, in signature order: `crate::error::check_data(data, 3)` (any order of the data);
//! `threshold` finite (`InvalidInput "threshold"`); every value at least
//! `threshold` (`InvalidInput "data"`). All exceedances equal: `NoValue`.
//!
//! Method: maximize the log-likelihood of the exceedances `y_i = x_i - threshold` in the
//! parameters `theta = (s, xi)` with `s = ln(scale)`, by `crate::newton::newton_max` with the
//! analytic gradient and Hessian. With `v_i = y_i exp(-s)` (= `z_i`), `u_i = xi v_i` and
//! `r(u) = ln(1 + u) / u` (`crate::special::log1p_ratio`):
//!
//! ```text
//! l(s, xi) = sum_i ( -s - (1 + xi) v_i r(u_i) )      (outside the support: no value)
//! ```
//!
//! The derivatives of `v r(xi v)` need `r'(u) = (1 / (1 + u) - r(u)) / u` and `r''(u)`; for
//! `|u| < 1/8` use their series (`r(u) = sum_k (-1)^k u^k / (k + 1)`, differentiated term by
//! term, 30 terms) so that `xi = 0` and a tiny `xi` keep their accuracy. Start: the method of
//! moments of the exceedances, `xi0 = (1 - mean^2 / var) / 2` clamped to `[-0.4, 0.4]`,
//! `scale0 = mean (1 - xi0)`. Stop weights of `newton_max`: `[1, 1]`. The data set `gpd_c`
//! (shape near 0) and `gpd_b` (`xi < 0`, data near the upper end) are the hard cases.
//!
//! The private maximizer (write it in `src/newton.rs`; the module is declared in
//! `src/lib.rs`; the GEV fit row uses it too):
//!
//! ```text
//! pub(crate) fn newton_max<T: Float, const N: usize, F>(eval: F, start: [T; N], weights: [T; N]) -> Result<[T; N], Error>
//! where F: Fn(&[T; N]) -> Option<(T, [T; N], [[T; N]; N])>
//! ```
//!
//! `eval` gives the value, the gradient and the Hessian, or `None` outside the parameter
//! space (the start must be inside, else `NoValue`). Each step: the Newton step
//! `d = -H^-1 g` (Gaussian elimination with partial pivoting on a copy, no allocation); when
//! `H` is singular or `d . g <= 0`, the gradient step `d = g / (1 + |g|)`. Then halve `d` up
//! to 60 times until the point is inside and its value is not below the current value minus
//! `8 EPSILON (1 + |value|)`. Stop with the new point when every `|d_i| <= 4 EPSILON
//! weights_i max(1, |theta_i|)`, or when a full Newton step is accepted whose size is not
//! below half of the size of the step before it after 4 Newton steps in a row (the rounding
//! floor). After 100 steps: `NoConvergence`; no step inside: `NoConvergence`.

use crate::error::{check_data, check_finite, invalid, no_value};
use crate::newton::newton_max;
use crate::special::log1p_ratio;
use crate::{Error, Float, Params};

/// The first two derivatives of `ln(1 + u) / u`, including the limit at zero.
fn ratio_derivatives<T: Float>(u: T, r: T) -> (T, T) {
    if u.abs() < T::from_f64(0.125) {
        let (mut first, mut second) = (T::ZERO, T::ZERO);
        let mut k = T::from_f64(29.0);
        for n in (1..30).rev() {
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

/// Finds the GPD curve that makes the values above your threshold most likely. Use it when you have enough data and want the best fit.
///
/// Fit a GPD by maximizing `sum(-ln(scale) - (1 + xi) z log1p_ratio(xi z))`.
///
/// # Usage
///
/// Fit exceedances over a known threshold; use [`crate::gev_fit_mle`] for block maxima.
/// `threshold` is finite; `data` has at least three finite, nonconstant observations, each >= threshold, in any order.
/// Data and threshold share one unit; returned `loc = threshold` and positive `scale` use that unit.
/// `shape` is unitless. Pass observations in original units, not excesses already shifted by the threshold.
/// Use [`crate::gpd_fit_pwm`] for an L-moment fit when data are sorted ascending.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite threshold, fewer than three observations,
/// nonfinite data, or an observation below the threshold.
/// [`Error::NoValue`] for constant exceedances, an unusable starting point, or nonfinite estimates/computation.
/// [`Error::NoConvergence`] if no acceptable Newton step is found or the iteration limit is reached.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_fit_mle;
/// // Observations above a known threshold, in the same data unit.
/// let fit = gpd_fit_mle(&[1.0_f64, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0], 0.0).unwrap();
/// assert_eq!(fit.loc, 0.0);
/// assert!(fit.scale > 0.0 && fit.shape.is_finite());
/// ```
///
/// # How it fits
///
/// This is [maximum likelihood](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation) with a damped [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method_in_optimization). [`gpd_fit_pwm`](crate::pwm_fit::gpd_fit_pwm) is quicker and a good check. Use [`mean_excess`](crate::threshold::mean_excess) to choose the threshold first, and use the fitted numbers in [`gpd_return_level`](crate::return_level::gpd_return_level). For block maxima, call [`gev_fit_mle`](crate::gev_mle::gev_fit_mle).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/gpd_mle.md#gpd_fit_mle`
/// <!-- end references -->
/// # See also
///
/// [`crate::gpd_fit_pwm`] fits sorted data by L-moments.
/// [`crate::gpd_log_likelihood`] evaluates a supplied fit.
/// [`crate::gev_fit_mle`] fits block maxima.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, threshold (if present), fitted loc and scale in U; shape dimensionless. Provenance: `spec/gpd_mle.yaml` (read status there).
///
///     use ricemath_extreme::gpd_mle::gpd_fit_mle; assert!(gpd_fit_mle::<f32>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0], 0.0).is_ok()); assert!(gpd_fit_mle::<f64>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0], 0.0).is_ok());
pub fn gpd_fit_mle<T: Float>(data: &[T], threshold: T) -> Result<Params<T>, Error> {
    profile_data(data, threshold)?;
    let (sum, count) = data.iter().fold((T::ZERO, T::ZERO), |(s, n), &x| {
        (s + (x - threshold), n + T::ONE)
    });
    let mean = sum / count;
    let variance = data.iter().fold(T::ZERO, |s, &x| {
        let d = (x - threshold) - mean;
        s + d * d
    }) / count;
    let bound = T::from_f64(0.4);
    let shape = ((T::ONE - mean * mean / variance) * T::HALF)
        .max(-bound)
        .min(bound);
    let start = [(mean * (T::ONE - shape)).ln(), shape];
    let eval = |theta: &[T; 2]| {
        let [s, xi] = *theta;
        let inverse_scale = (-s).exp();
        let (mut value, mut g, mut h) = (T::ZERO, [T::ZERO; 2], [[T::ZERO; 2]; 2]);
        for &x in data {
            let v = (x - threshold) * inverse_scale;
            let u = xi * v;
            if !u.is_finite() || T::ONE + u <= T::ZERO {
                return None;
            }
            let r = log1p_ratio(u);
            let (rp, rpp) = ratio_derivatives(u, r);
            let t = T::ONE / (T::ONE + u);
            let a = T::ONE + xi;
            value = value - s - a * v * r;
            g[0] = g[0] - T::ONE + a * v * t;
            g[1] = g[1] - v * r - a * v * v * rp;
            h[0][0] = h[0][0] - a * v * t * t;
            h[0][1] = h[0][1] + v * t - a * v * v * t * t;
            h[1][1] = h[1][1] - T::TWO * v * v * rp - a * v * v * v * rpp;
        }
        h[1][0] = h[0][1];
        value.is_finite().then_some((value, g, h))
    };
    let [s, shape] = newton_max(eval, start, [T::ONE; 2])?;
    let scale = s.exp();
    if !scale.is_finite() || scale <= T::ZERO || !shape.is_finite() {
        return Err(no_value("nonfinite estimate"));
    }
    Ok(Params {
        loc: threshold,
        scale,
        shape,
    })
}

/// Gives the best log-likelihood that a GPD can reach when you fix the shape and let the scale vary. Use it to explore how the fit changes with the shape.
///
/// Maximize the fixed-shape GPD likelihood over log scale; return `[scale_hat, l_p]`.
/// # Usage
/// Pass nonconstant observations as for [`gpd_fit_mle`], and finite unitless shape.
/// Scale shares the data unit. Start at `max(mean*(1-shape), -2*shape*max_excess)`.
/// # Errors
/// [`Error::InvalidInput`] for threshold, data or shape, checked in that order.
/// [`Error::NoValue`] for constant data, shape <= -1, unusable start or overflow.
/// [`Error::NoConvergence`] when Newton iteration fails.
/// # Examples
/// ```
/// use ricemath_extreme::gpd_mle::gpd_profile_log_likelihood;
/// let p = gpd_profile_log_likelihood(&[0.0_f64, 1.0, 2.0, 3.0], 0.0, 0.0)?;
/// assert!((p[0] - 1.5).abs() < 1e-12);
/// # Ok::<(), ricemath_extreme::Error>(())
/// ```
/// # How it fits
///
/// It is a step toward a confidence interval for the shape: [`gpd_shape_profile_interval`] calls it. [`gpd_fit_mle`] lets the shape vary too. This is the [profile likelihood](https://en.wikipedia.org/wiki/Profile_likelihood).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/gpd_mle.md#gpd_profile_log_likelihood`
/// <!-- end references -->
/// # See also
/// [`gpd_fit_mle`], [`gpd_shape_profile_interval`], [`crate::gpd_log_likelihood`].
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data and threshold in U; shape dimensionless; log likelihood depends on U. Provenance: `spec/gpd_profile.yaml` (read status there).
///
///     use ricemath_extreme::gpd_mle::gpd_profile_log_likelihood; assert!(gpd_profile_log_likelihood::<f32>(&[0.0, 1.0, 2.0, 3.0], 0.0, 0.0).is_ok()); assert!(gpd_profile_log_likelihood::<f64>(&[0.0, 1.0, 2.0, 3.0], 0.0, 0.0).is_ok());
pub fn gpd_profile_log_likelihood<T: Float>(
    data: &[T],
    threshold: T,
    shape: T,
) -> Result<[T; 2], Error> {
    profile_data(data, threshold)?;
    check_finite("shape", shape)?;
    if shape <= -T::ONE {
        return Err(no_value("no interior scale maximum for shape <= -1"));
    }
    let (sum, count, largest) =
        data.iter()
            .fold((T::ZERO, T::ZERO, T::ZERO), |(sum, count, largest), &x| {
                let y = x - threshold;
                (sum + y, count + T::ONE, largest.max(y))
            });
    let start = ((sum / count) * (T::ONE - shape)).max(-T::TWO * shape * largest);
    let eval = |theta: &[T; 1]| {
        let scale = theta[0].exp();
        let value = crate::gpd_log_likelihood(data, threshold, scale, shape).ok()?;
        let g = crate::likelihood::gpd_score(data, threshold, scale, shape).ok()?;
        let h = crate::likelihood::gpd_observed_information(data, threshold, scale, shape).ok()?;
        let score = scale * g[0];
        Some((value, [score], [[score - scale * scale * h[0][0]]]))
    };
    let point = newton_max(eval, [start.ln()], [T::ONE])?;
    let scale = point[0].exp();
    let result = eval(&point).ok_or_else(|| no_value("nonfinite profile"))?;
    if !scale.is_finite() || scale <= T::ZERO {
        return Err(no_value("nonfinite profile scale"));
    }
    Ok([scale, result.0])
}

fn profile_data<T: Float>(data: &[T], threshold: T) -> Result<(), Error> {
    check_data(data, 3)?;
    check_finite("threshold", threshold)?;
    if data.iter().any(|&x| x < threshold) {
        return Err(invalid("data", "must be at least the threshold"));
    }
    if data.iter().all(|x| Some(x) == data.first()) {
        return Err(no_value("constant exceedances"));
    }
    Ok(())
}

/// Gives a range of shapes that fit your data nearly as well as the best shape. Use it to see how sure you can be about the tail.
///
/// Return the shape endpoints with profile likelihood-ratio deviance `critical`.
/// # Usage
/// Inputs follow [`gpd_fit_mle`]; `critical` is finite and positive, typically a
/// chi-squared quantile with one degree of freedom. Step by 0.1 from the fitted shape
/// toward each boundary of `[-0.99, 3]`, then solve the bracketed deviance equation.
/// # Errors
/// [`Error::InvalidInput`] for threshold, data or critical, in that order.
/// [`Error::NoValue`] for constant data, unavailable fit or missing crossing in the range.
/// [`Error::NoConvergence`] for a failed numerical solve.
/// # Examples
/// ```
/// use ricemath_extreme::gpd_mle::gpd_shape_profile_interval;
/// assert!(gpd_shape_profile_interval(&[1.0_f64; 3], 0.0, 3.84).is_err());
/// ```
/// # How it fits
///
/// It builds on [`gpd_profile_log_likelihood`] and starts from the fit of [`gpd_fit_mle`]. The `critical` value is usually a quantile of the [chi-squared distribution](https://en.wikipedia.org/wiki/Chi-squared_distribution) with one degree of freedom, such as 3.84. The method is a [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test) read as an interval.
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/gpd_mle.md#gpd_shape_profile_interval`
/// <!-- end references -->
/// # See also
/// [`gpd_profile_log_likelihood`], [`gpd_fit_mle`].
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data and threshold in U; critical deviance and returned shape bounds dimensionless. Provenance: `spec/gpd_profile.yaml` (read status there).
///
///     use ricemath_extreme::gpd_mle::gpd_shape_profile_interval; assert!(gpd_shape_profile_interval::<f32>(&[1.0; 3], 0.0, 3.84).is_err()); assert!(gpd_shape_profile_interval::<f64>(&[1.0; 3], 0.0, 3.84).is_err());
pub fn gpd_shape_profile_interval<T: Float>(
    data: &[T],
    threshold: T,
    critical: T,
) -> Result<[T; 2], Error> {
    profile_data(data, threshold)?;
    crate::error::check_positive("critical", critical)?;
    let fit = gpd_fit_mle(data, threshold)?;
    let lm = crate::gpd_log_likelihood(data, threshold, fit.scale, fit.shape)?;
    let deviance =
        |xi| gpd_profile_log_likelihood(data, threshold, xi).map(|p| T::TWO * (lm - p[1]));
    let mut ends = [fit.shape; 2];
    for (end, boundary) in ends.iter_mut().zip([T::from_f64(-0.99), T::from_f64(3.0)]) {
        if fit.shape <= T::from_f64(-0.99) || fit.shape >= T::from_f64(3.0) {
            return Err(no_value("fitted shape outside profile search range"));
        }
        let direction = if boundary < fit.shape {
            -T::ONE
        } else {
            T::ONE
        };
        let mut inner = fit.shape;
        loop {
            let outer = (inner + direction * T::from_f64(0.1))
                .max(T::from_f64(-0.99))
                .min(T::from_f64(3.0));
            if deviance(outer)? > critical {
                // The root solver takes scalar values; retain an evaluation error separately.
                let error = core::cell::Cell::new(None);
                let root = crate::solve::solve_monotone(
                    |xi| match deviance(xi) {
                        Ok(value) => value,
                        Err(e) => {
                            error.set(Some(e));
                            T::NAN
                        }
                    },
                    inner.min(outer),
                    inner.max(outer),
                    critical,
                );
                if let Some(e) = error.get() {
                    return Err(e);
                }
                *end = root?;
                break;
            }
            if outer == boundary {
                return Err(no_value("profile endpoint outside search range"));
            }
            inner = outer;
        }
    }
    Ok(ends)
}

#[rustfmt::skip]
#[path = "generated/gpd_mle.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::ratio_derivatives;
    use crate::special::log1p_ratio;

    #[test]
    fn switch_boundary_uses_the_supplied_ratio() {
        // Given |u|=1/8, when the cached ratio changes by one ulp, the closed branch observes it.
        for u in [-0.125_f64, 0.125] {
            let r = log1p_ratio(u);
            let adjacent = f64::from_bits(r.to_bits() + 1);
            assert_ne!(ratio_derivatives(u, r), ratio_derivatives(u, adjacent));
        }
    }

    #[test]
    fn single_precision_zero_derivatives_are_exact() {
        // Given zero shape, when derivatives use f32, then their analytic limits round exactly.
        let (first, second) = ratio_derivatives(0.0_f32, 1.0_f32);
        assert_eq!(first.to_bits(), (-0.5_f32).to_bits());
        assert_eq!(second.to_bits(), (2.0_f32 / 3.0).to_bits());
    }

    #[test]
    fn derivatives_at_zero_and_tiny_arguments() {
        // Given r(u)=integral_0^1 1/(1+ut) dt, then r prime=-1/2 and r double-prime=2/3 at zero.
        for u in [0.0_f64, 1e-20, -1e-20] {
            let (first, second) = ratio_derivatives(u, log1p_ratio(u));
            assert_eq!(first.to_bits(), (-0.5_f64).to_bits());
            assert_eq!(second.to_bits(), (2.0_f64 / 3.0).to_bits());
        }
    }

    #[test]
    fn interior_derivatives_match_independent_differences() {
        // Given nonzero series arguments, when differentiated numerically, then both derivatives agree.
        // libm evaluates the defining logarithm independently of the derivative recurrence.
        let step = 1e-4;
        let ratio = |u: f64| libm::log1p(u) / u;
        for u in [-0.0625_f64, 0.0625] {
            let (first, second) = ratio_derivatives(u, log1p_ratio(u));
            let left = ratio(u - step);
            let right = ratio(u + step);
            let slope = (right - left) / (2.0 * step);
            let curvature = (right - 2.0 * ratio(u) + left) / (step * step);
            assert!(libm::fabs(first - slope) < 1e-6);
            assert!(libm::fabs(second - curvature) < 1e-6);
        }
    }
}
