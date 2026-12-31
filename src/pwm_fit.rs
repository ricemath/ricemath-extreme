//! Fits of the GEV and GPD distributions by probability-weighted moments (the
//! L-moment method).
//!
//! Spec: `spec/pwm_fit.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions [`gev_fit_pwm`] and [`gpd_fit_pwm`].
//!
//! The sample moments are the unbiased sums `l1`, `l2` and `l3` (`l_sums` of
//! `src/sample.rs`; design point C6 of `PLAN.md`). With
//! `a(c) = ln(c) exprel(xi ln c)` (`(c^xi - 1) / xi`, and `ln(c)` at `xi = 0`):
//!
//! ```text
//! GEV:  t3 = l3 / l2
//!       tau3(xi) = 2 a(3) / a(2) - 3     (rising; the root is on [-20, 0.999])
//!       scale = l2 / (exp(ln Gamma(1 - xi)) a(2))
//!       loc = l1 - scale * gamma_mean_term(xi)
//! GPD:  y = x - threshold
//!       shape = 2 - l1 / l2,   scale = l1 (1 - shape),   loc = threshold
//! ```
//!
//! `exprel` and `ln Gamma` are the helpers of `src/special.rs`, so a shape near 0
//! (`gev_c`, about 6e-9) does not divide by `xi`. The GEV shape is the root from
//! `solve_monotone` (Illinois with bisection, at most 200 steps, no allocation).

use crate::error::{Error, check_data, check_finite, check_sorted, invalid, no_value, value};
use crate::float::Float;
use crate::moments::gamma_mean_term;
use crate::sample::{l_sums, pwm_weights};
use crate::solve::solve_monotone;
use crate::special::{exprel, ln_gamma_1p};
use crate::types::Params;
/// `a(c) = ln(c) * exprel(xi ln c)`, the shape-0 form of `(c^xi - 1) / xi`.
fn a_factor<T: Float>(c: T, xi: T) -> T {
    let ln_c = c.ln();
    ln_c * exprel(xi * ln_c)
}

/// `tau3(xi) = 2 a(3) / a(2) - 3`, rising in `xi`.
fn gev_tau3<T: Float>(xi: T) -> T {
    let three = T::from_f64(3.0);
    T::TWO * a_factor(three, xi) / a_factor(T::TWO, xi) - three
}

/// `[l1, l2]` of the exceedances `x - threshold` (`n >= 3`, checked by the caller).
fn exceedance_l12<T: Float>(data: &[T], threshold: T) -> [T; 2] {
    let mut n = T::ZERO;
    for _ in data {
        n = n + T::ONE;
    }
    let mut i = T::ZERO;
    let mut l1 = T::ZERO;
    let mut l2 = T::ZERO;
    for &x in data {
        let y = x - threshold;
        let [w1, w2, _] = pwm_weights(i, n);
        l1 = l1 + w1 * y;
        l2 = l2 + w2 * y;
        i = i + T::ONE;
    }
    [l1, l2]
}

/// Finds the GEV curve for sorted block maxima by matching L-moments. Use it for a quick, stable fit, also with small samples.
///
/// The GEV location, scale and shape fitted by probability-weighted moments.
///
/// `data` holds at least 3 finite values, sorted ascending. With the sample L-moments
/// `l1`, `l2`, `l3` and `t3 = l3 / l2`, the shape `xi` is the root of `tau3(xi) = t3` on
/// `[-20, 0.999]`, where `tau3(xi) = 2 a(3) / a(2) - 3` and `a(c) = ln(c) exprel(xi ln c)`.
/// Then `scale = l2 / (Gamma(1 - xi) a(2))` and
/// `loc = l1 - scale * gamma_mean_term(xi)`, using continuous limits at zero.
///
/// # Usage
///
/// Use this to fit block maxima by L-moments; use [`crate::gev_fit_mle`] for a likelihood fit.
/// `data` must contain at least 3 finite values sorted ascending, with positive sample `l2`.
/// Data and returned `loc` and `scale` share a unit; returned `shape` is dimensionless.
/// The shape solver searches `[-20, 0.999]`; some sample L-skewness values have no root there.
/// Sort the data before calling: this function does not sort or change the slice.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for fewer than 3 values, a value that is not finite,
/// or data that are not sorted ascending. [`Error::NoValue`] when `l2` is not positive,
/// when no shape in `[-20, 0.999]` has this L-skewness, or when a result is not finite.
/// [`Error::NoConvergence`] when the root solve does not stop within 200 steps.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gev_fit_pwm;
/// let fit = gev_fit_pwm(&[1.0_f64, 2.0, 3.0, 4.0]).unwrap();
/// // Symmetric sample, so the shape is below the Gumbel value 0; l1 is 2.5.
/// assert!((fit.loc - 2.5).abs() < 1.0, "{}", fit.loc);
/// assert!(fit.scale > 0.0 && fit.scale < 2.0, "{}", fit.scale);
/// assert!(fit.shape < 0.0 && fit.shape > -1.0, "{}", fit.shape);
/// ```
///
/// # How it fits
///
/// The method of probability-weighted moments (the [L-moments](https://en.wikipedia.org/wiki/L-moment) method) compares the numbers of [`sample_l_moments`](crate::sample::sample_l_moments) with those of [`gev_l_moments`](crate::lmoments::gev_l_moments). [`gev_fit_mle`](crate::gev_mle::gev_fit_mle) gives the best fit for large samples, and it uses this fit as its start. Use the result in [`gev_return_level`](crate::return_level::gev_return_level). For values above a threshold, call [`gpd_fit_pwm`].
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/pwm_fit.md#gev_fit_pwm`
/// <!-- end references -->
/// # See also
///
/// - [`crate::gev_fit_mle`]: maximum likelihood fit.
/// - [`crate::sample_l_moments`]: sample summaries without a distribution fit.
/// - [`gpd_fit_pwm`]: fit above a known threshold.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, threshold (if present), fitted loc and scale in U; shape dimensionless. Provenance: `spec/pwm_fit.yaml` (read status there).
///
///     use ricemath_extreme::pwm_fit::gev_fit_pwm; assert!(gev_fit_pwm::<f32>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0]).is_ok()); assert!(gev_fit_pwm::<f64>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0]).is_ok());
pub fn gev_fit_pwm<T: Float>(data: &[T]) -> Result<Params<T>, Error> {
    check_data(data, 3)?;
    check_sorted(data)?;
    let [l1, l2, l3] = l_sums(data);
    if l2 <= T::ZERO {
        return Err(no_value("l2 is not positive"));
    }
    let shape = solve_monotone(gev_tau3, T::from_f64(-20.0), T::from_f64(0.999), l3 / l2)?;
    let gamma = ln_gamma_1p(-shape).exp();
    let scale = value(l2 / (gamma * a_factor(T::TWO, shape)))?;
    let loc = value(l1 - scale * gamma_mean_term(shape))?;
    Ok(Params {
        loc,
        scale,
        shape: value(shape)?,
    })
}

/// Finds the GPD curve for sorted values above a threshold by matching L-moments. Use it for a quick, stable fit.
///
/// The GPD location, scale and shape fitted by probability-weighted moments.
///
/// `threshold` is finite. `data` holds at least 3 finite values, sorted ascending, and
/// each value is at least `threshold`. On the exceedances `y = x - threshold`,
/// `shape = 2 - l1 / l2` and `scale = l1 (1 - shape)`, with `l1` and `l2` the
/// probability-weighted sums of `y`. `loc` is the threshold.
///
/// # Usage
///
/// Use this to fit observations above a known threshold by L-moments.
/// Use [`crate::gpd_fit_mle`] for a likelihood fit with data in any order.
/// `data` must contain at least 3 finite values sorted ascending, each at least `threshold`.
/// `threshold` must be finite; use the same unit for data, threshold, and fitted `loc` and `scale`.
/// Returned `loc` equals `threshold`; dimensionless `shape` must be below 1 and sample `l2` positive.
/// Pass observations, not already-subtracted excesses, unless the threshold is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"threshold"` when the threshold is not finite;
/// [`Error::InvalidInput`] `"data"` for fewer than 3 values, a value that is not finite,
/// data that are not sorted ascending, or a value below the threshold.
/// [`Error::NoValue`] when `l2` is not positive, when the shape is not below 1, or when
/// a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_fit_pwm;
/// // Exceedances 0, 1, 2. Exact arithmetic gives shape 1/2 and scale 1/2.
/// let fit = gpd_fit_pwm(&[0.0_f64, 1.0, 2.0], 0.0).unwrap();
/// assert_eq!(fit.loc, 0.0);
/// assert!((fit.scale - 0.5).abs() < 1e-12);
/// assert!((fit.shape - 0.5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// The method of probability-weighted moments (the [L-moments](https://en.wikipedia.org/wiki/L-moment) method) compares the numbers of [`sample_l_moments`](crate::sample::sample_l_moments) with those of [`gpd_l_moments`](crate::lmoments::gpd_l_moments). Choose the threshold with [`mean_excess`](crate::threshold::mean_excess) first. [`gpd_fit_mle`](crate::gpd_mle::gpd_fit_mle) is the best-fit alternative. Use the result in [`gpd_return_level`](crate::return_level::gpd_return_level).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/pwm_fit.md#gpd_fit_pwm`
/// <!-- end references -->
/// # See also
///
/// - [`crate::gpd_fit_mle`]: maximum likelihood fit.
/// - [`crate::mean_excess`]: sample diagnostic for threshold choice.
/// - [`gev_fit_pwm`]: fit of block maxima.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, threshold (if present), fitted loc and scale in U; shape dimensionless. Provenance: `spec/pwm_fit.yaml` (read status there).
///
///     use ricemath_extreme::pwm_fit::gpd_fit_pwm; assert!(gpd_fit_pwm::<f32>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0], 0.0).is_ok()); assert!(gpd_fit_pwm::<f64>(&[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0], 0.0).is_ok());
pub fn gpd_fit_pwm<T: Float>(data: &[T], threshold: T) -> Result<Params<T>, Error> {
    check_finite("threshold", threshold)?;
    check_data(data, 3)?;
    check_sorted(data)?;
    if data.iter().any(|&v| v < threshold) {
        return Err(invalid(
            "data",
            "every value must be at least the threshold",
        ));
    }
    let [l1, l2] = exceedance_l12(data, threshold);
    if l2 <= T::ZERO {
        return Err(no_value("l2 is not positive"));
    }
    let shape = T::TWO - l1 / l2;
    if shape >= T::ONE {
        return Err(no_value("the shape is not below 1"));
    }
    Ok(Params {
        loc: threshold,
        scale: value(l1 * (T::ONE - shape))?,
        shape: value(shape)?,
    })
}

#[rustfmt::skip]
#[path = "generated/pwm_fit.rs"]
mod forms;
pub use forms::*;
