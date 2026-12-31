//! The maximum likelihood fit of a GEV distribution to block maxima.
//!
//! Implemented with analytic Newton derivatives; replay and property tests in
//! `tests/gev_mle.rs`, with the contract in `spec/gev_mle.yaml`.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn gev_fit_mle<T: Float>(data: &[T]) -> Result<Params<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `gev_fit_mle`,
//! one row for each field (`variant` `<sample>/loc`, `/scale`, `/shape`).
//!
//! Inputs: `crate::error::check_data(data, 3)` (any order of the data). All values equal:
//! `NoValue`.
//!
//! Method: maximize the log-likelihood in `theta = (m, s, xi)` with `m = loc`,
//! `s = ln(scale)` by `crate::newton::newton_max` (written by the row
//! `GPD-MLE-AND-NEWTON`) with the analytic gradient and Hessian. With `z_i = (x_i - m)
//! exp(-s)`, `u_i = xi z_i`, `L_i = z_i r(u_i)`, `r = crate::special::log1p_ratio`:
//!
//! ```text
//! l(m, s, xi) = sum_i ( -s - (1 + xi) L_i - exp(-L_i) )   (outside the support: no value)
//! ```
//!
//! The derivatives of `L_i` need `r'` and `r''`: for `|u| < 1/8` use their series as the
//! GPD row does. Start: `crate::pwm_fit::gev_fit_pwm` on a sorted copy is not possible
//! without allocation, so: when the data are sorted ascending, start at the PWM fit with its
//! shape clamped to `[-0.4, 0.4]`; else at the Gumbel moments `scale0 = sqrt(6 var) / pi`,
//! `loc0 = mean - EULER scale0`, `xi0 = 0.1`; a start outside the support moves `xi0` to 0.
//! Stop weights: `[scale0 / max(1, |m0|), 1, 1]` (the location in units of the scale). The
//! data sets `gev_c` (shape near 0), `gev_b` (`xi < 0`) and `gev_far` (location 1e4, scale
//! 0.5) are the hard cases.

use crate::error::{check_data, check_sorted, no_value};
use crate::generated::consts::EULER;
use crate::newton::newton_max;
use crate::pwm_fit::gev_fit_pwm;
use crate::special::log1p_ratio;
use crate::{Error, Float, Params};

/// Derivatives of `r(u) = ln(1 + u) / u`, continued through zero.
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

/// Likelihood, analytic score and Hessian in `(loc, ln(scale), shape)`.
fn evaluate<T: Float>(data: &[T], theta: &[T; 3]) -> Option<(T, [T; 3], [[T; 3]; 3])> {
    evaluate_values(data.iter().copied(), theta, false)
}

/// Evaluate observations supplied in the coordinates used by the optimizer.
fn evaluate_values<T: Float>(
    data: impl Iterator<Item = T>,
    theta: &[T; 3],
    compensated: bool,
) -> Option<(T, [T; 3], [[T; 3]; 3])> {
    let [m, s, xi] = *theta;
    let q = (-s).exp();
    let (mut value, mut g, mut h) = (T::ZERO, [T::ZERO; 3], [[T::ZERO; 3]; 3]);
    let mut correction = T::ZERO;
    for x in data {
        let z = (x - m) * q;
        let u = xi * z;
        if !u.is_finite() || T::ONE + u <= T::ZERO {
            return None;
        }
        let r = log1p_ratio(u);
        let (rp, rpp) = ratio_derivatives(u, r);
        let inv = T::ONE / (T::ONE + u);
        let inv2 = inv * inv;
        let l = z * r;
        let e = (-l).exp();
        let a = e - T::ONE - xi;
        let dl = [-q * inv, -z * inv, z * z * rp];
        let ddl = [
            [-xi * q * q * inv2, q * inv2, q * z * inv2],
            [q * inv2, z * inv2, z * z * inv2],
            [q * z * inv2, z * z * inv2, z * z * z * rpp],
        ];
        if compensated {
            let term = -s - (T::ONE + xi) * l - e - correction;
            let next = value + term;
            correction = (next - value) - term;
            value = next;
        } else {
            value = value - s - (T::ONE + xi) * l - e;
        }
        for (j, gj) in g.iter_mut().enumerate() {
            let lj = *dl.get(j)?;
            *gj = *gj + a * lj;
            for (k, hjk) in h.get_mut(j)?.iter_mut().enumerate() {
                let lk = *dl.get(k)?;
                let cross =
                    (if j == 2 { lk } else { T::ZERO }) + (if k == 2 { lj } else { T::ZERO });
                *hjk = *hjk + a * *ddl.get(j)?.get(k)? - e * lj * lk - cross;
            }
        }
        g[1] = g[1] - T::ONE;
        g[2] = g[2] - l;
    }
    value.is_finite().then_some((value, g, h))
}

/// Finds the GEV curve that makes your block maxima most likely. Use it when you have enough data and want the best fit.
///
/// Fit block maxima by maximizing `sum(-ln(scale) - (1 + xi) L - exp(-L))`,
/// where `L = log1p(xi * z) / xi` and `z = (x - loc) / scale`, continued at zero.
///
/// # Usage
///
/// Fit a GEV to block maxima; use [`crate::gev_fit_pwm`] for an L-moment fit of sorted data.
/// `data` contains at least three finite, nonconstant observations in any order, all in one unit.
/// Returned `loc` and positive `scale` use that unit; `shape` is unitless (Coles convention).
/// Sorted data use a PWM start; other orders use Gumbel moments. The fit does not sort the slice.
/// Do not mix maxima from different block durations or pass threshold exceedances; use [`crate::gpd_fit_mle`] for those.
///
/// # Errors
///
/// [`Error::InvalidInput`] for fewer than three observations or any nonfinite observation.
/// [`Error::NoValue`] for constant data, an unusable starting fit, or nonfinite estimates/computation.
/// [`Error::NoConvergence`] if the PWM starting solve or damped Newton iteration cannot meet its stopping rule.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_fit_mle;
/// let fit = gev_fit_mle(&[0.0_f64, 1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0]).unwrap();
/// // The fitted scale is positive and below the sample range.
/// assert!(fit.scale > 0.0 && fit.scale < 20.0);
/// ```
///
/// # How it fits
///
/// This is [maximum likelihood](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation) with a damped [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method_in_optimization). [`gev_fit_pwm`] is quicker and a good check, and its result is the start of this search for sorted data. Use the fitted numbers in [`gev_return_level`](crate::return_level::gev_return_level) or [`gev_cdf`](crate::gev::gev_cdf). For values above a threshold, call [`gpd_fit_mle`](crate::gpd_mle::gpd_fit_mle).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/gev_mle.md#gev_fit_mle`
/// <!-- end references -->
/// # See also
///
/// [`crate::gev_fit_pwm`] fits sorted data by L-moments.
/// [`crate::gev_log_likelihood`] evaluates a supplied fit.
/// [`crate::gpd_fit_mle`] fits threshold exceedances.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, threshold (if present), fitted loc and scale in U; shape dimensionless. Provenance: `spec/gev_mle.yaml` (read status there).
///
///     use ricemath_extreme::gev_mle::gev_fit_mle; assert!(gev_fit_mle::<f32>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0]).is_ok()); assert!(gev_fit_mle::<f64>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0]).is_ok());
pub fn gev_fit_mle<T: Float>(data: &[T]) -> Result<Params<T>, Error> {
    check_data(data, 3)?;
    if data.iter().all(|x| Some(x) == data.first()) {
        return Err(no_value("constant data"));
    }
    let bound = T::from_f64(0.4);
    let (m, scale, xi) = if check_sorted(data).is_ok() {
        let p = gev_fit_pwm(data)?;
        (p.loc, p.scale, p.shape.max(-bound).min(bound))
    } else {
        let (sum, count) = data
            .iter()
            .fold((T::ZERO, T::ZERO), |(sum, n), &x| (sum + x, n + T::ONE));
        let mean = sum / count;
        let variance = data.iter().fold(T::ZERO, |sum, &x| {
            let d = x - mean;
            sum + d * d
        }) / count;
        let scale = (T::from_f64(6.0) * variance).sqrt() / T::from_f64(core::f64::consts::PI);
        (mean - T::from_f64(EULER) * scale, scale, T::from_f64(0.1))
    };
    if !scale.is_finite() || scale <= T::ZERO {
        return Err(no_value("nonfinite starting scale"));
    }
    let mut start = [m, scale.ln(), xi];
    if evaluate(data, &start).is_none() {
        start[2] = T::ZERO;
    }
    let weights = [scale / T::ONE.max(m.abs()), T::ONE, T::ONE];
    let [loc, s, shape] = match newton_max(|p| evaluate(data, p), start, weights) {
        Ok(fit) => fit,
        Err(error @ Error::NoConvergence { .. }) => {
            // Retry in units of the starting scale. Compensated likelihood sums
            // prevent rounding noise from rejecting corrections near the maximum.
            let normalized =
                |p: &[T; 3]| evaluate_values(data.iter().map(|&x| (x - m) / scale), p, true);
            let [a, b, shape] = newton_max(normalized, [T::ZERO, T::ZERO, start[2]], [T::ONE; 3])?;
            // Below -1 the likelihood is unbounded at the upper support endpoint;
            // a shortened step there does not establish a stationary maximum.
            if shape <= -T::ONE {
                return Err(error);
            }
            [m + scale * a, scale.ln() + b, shape]
        }
        Err(error) => return Err(error),
    };
    let scale = s.exp();
    if !loc.is_finite() || !scale.is_finite() || scale <= T::ZERO || !shape.is_finite() {
        return Err(no_value("nonfinite estimate"));
    }
    Ok(Params { loc, scale, shape })
}

#[rustfmt::skip]
#[path = "generated/gev_mle.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::{evaluate, ratio_derivatives};
    use crate::special::log1p_ratio;

    #[test]
    fn invalid_support_never_returns_a_likelihood() {
        // Given an endpoint, an exterior point or overflow, when evaluated, then return None.
        for (x, shape) in [(1.0_f64, -1.0), (2.0, -1.0), (f64::MAX, 2.0)] {
            for compensated in [false, true] {
                assert!(
                    super::evaluate_values([x].into_iter(), &[0.0, 0.0, shape], compensated)
                        .is_none()
                );
            }
        }
    }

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
        // Given the integral r(u)=integral_0^1 1/(1+ut) dt, its zero derivatives are exact.
        for u in [0.0_f64, 1e-20, -1e-20] {
            let (first, second) = ratio_derivatives(u, log1p_ratio(u));
            assert_eq!(first.to_bits(), (-0.5_f64).to_bits());
            assert_eq!(second.to_bits(), (2.0_f64 / 3.0).to_bits());
        }
    }

    #[test]
    fn nonzero_shape_origin_has_exact_curvature() {
        // Given x=loc=ln(scale)=0 and shape=1, then the scale curvature vanishes exactly.
        assert_eq!(
            evaluate(&[0.0_f64], &[0.0, 0.0, 1.0]),
            Some((
                -1.0,
                [1.0, -1.0, 0.0],
                [[0.0, -1.0, 1.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0],]
            ))
        );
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
    #[test]
    fn compensated_sum_preserves_exact_origin_likelihood() {
        // Given repeated unit densities at the origin, when compensated, then each contributes -1.
        for (data, expected) in [
            (&[0.0_f64][..], -1.0_f64),
            (&[0.0, 0.0][..], -2.0),
            (&[0.0, 0.0, 0.0][..], -3.0),
        ] {
            let result =
                super::evaluate_values(data.iter().copied(), &[0.0, 0.0, 1.0], true).unwrap();
            assert_eq!(result.0.to_bits(), expected.to_bits());
        }
    }
    #[test]
    fn compensated_sum_retains_two_small_contributions() {
        // Given a power of two followed by two unit terms, then compensation retains their sum.
        let big = 9_007_199_254_740_992.0_f64;
        let result =
            super::evaluate_values([big, 0.0, 0.0].into_iter(), &[0.0, 0.0, 0.0], true).unwrap();
        assert_eq!(result.0.to_bits(), (-(big + 2.0)).to_bits());
    }
}
