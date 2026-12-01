//! The maximum likelihood fit of a GPD to the exceedances over a known threshold.
//!
//! Status: planned. Row `GPD-MLE-AND-NEWTON` writes this module, the private Newton
//! maximizer of `src/newton.rs` and the test file `tests/gpd_mle.rs`, and sets
//! `status: implemented` in `spec/gpd_mle.yaml`. Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn gpd_fit_mle<T: Float>(data: &[T], threshold: T) -> Result<Params<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `gpd_fit_mle`,
//! one row for each field (`variant` `<sample>/loc`, `/scale`, `/shape`; `a1` is the
//! threshold). The result has `loc = threshold` exactly.
//!
//! Inputs, in this order: `threshold` finite (`InvalidInput "threshold"`);
//! `crate::error::check_data(data, 3)` (any order of the data); every value at least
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

/// Fit a GPD by maximizing `sum(-ln(scale) - (1 + xi) z log1p_ratio(xi z))`.
///
/// The threshold must be finite. Data may be in any order and must contain at least
/// three finite values, each at least the threshold. The location equals the threshold.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid threshold or data, [`Error::NoValue`]
/// for constant exceedances or nonfinite estimates, and [`Error::NoConvergence`]
/// if the damped Newton maximizer cannot meet its stopping rule.
///
/// # Example
/// ```
/// use ricemath_extreme::{gpd_mle::gpd_fit_mle, Error};
/// assert!(matches!(gpd_fit_mle(&[2.0_f64; 4], 1.0), Err(Error::NoValue { .. })));
/// ```
pub fn gpd_fit_mle<T: Float>(data: &[T], threshold: T) -> Result<Params<T>, Error> {
    check_finite("threshold", threshold)?;
    check_data(data, 3)?;
    if data.iter().any(|&x| x < threshold) {
        return Err(invalid("data", "must be at least the threshold"));
    }
    if data.iter().all(|x| Some(x) == data.first()) {
        return Err(no_value("constant exceedances"));
    }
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
