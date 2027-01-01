//! Threshold tools of the peaks-over-threshold method: the sample mean excess and the mean
//! excess of a GPD.
//!
//! Row: `MEAN-EXCESS`. Spec: `spec/threshold.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `mean_excess` and `gpd_mean_excess`.
//!
//! ```text
//! sample mean excess = mean of (x_i - threshold) over x_i > threshold
//! GPD mean excess    = (scale + xi (level - threshold)) / (1 - xi)     (xi < 1)
//! ```
//!
//! The sample sum runs in the order of the data, and the number of exceedances is a float
//! counter (design point C6 of `PLAN.md`: no cast). The plot of the sample mean excess over
//! a range of thresholds is the mean residual life plot (a GPD gives a straight line).

use crate::error::{Error, check_data, check_finite, check_positive, invalid, no_value, value};
use crate::float::Float;

/// Counts the groups (clusters) of values above a threshold in time-ordered data. Use it when high values come in bursts, such as the days of one storm.
///
/// Count runs clusters of strict exceedances in time-ordered `data`.
/// # Usage
/// A new cluster starts after at least `run` non-exceedances. No exceedances gives zero.
/// Supply at least two finite observations, a finite threshold, and `run >= 1`.
/// # Errors
/// [`Error::InvalidInput`] names invalid `"data"`, `"threshold"`, or `"run"`, in that order.
/// # Examples
/// ```
/// use ricemath_extreme::threshold::runs_cluster_count;
/// assert_eq!(runs_cluster_count(&[2.0_f64, 0.0, 2.0], 1.0, 1), Ok(2));
/// ```
/// # How it fits
///
/// [`runs_extremal_index`] divides this count by the number of exceedances. [`intervals_extremal_index`] is another way to estimate the same thing. This is the runs method for the extremal index, a number that tells how much high values cluster.
///
/// # References
/// - No outside source: kind definition.
/// - Method: `docs/methods/threshold.md#runs_cluster_count`
/// <!-- end references -->
/// # See also
/// [`runs_extremal_index`] divides the cluster count by the exceedance count.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data and threshold in U; run and result count observations/clusters. Provenance: `spec/extremal_index.yaml` (read status there).
///
///     use ricemath_extreme::threshold::runs_cluster_count; assert!(runs_cluster_count::<f32>(&[2.0, 0.0, 2.0], 1.0, 1).is_ok()); assert!(runs_cluster_count::<f64>(&[2.0, 0.0, 2.0], 1.0, 1).is_ok());
pub fn runs_cluster_count<T: Float>(data: &[T], threshold: T, run: usize) -> Result<usize, Error> {
    check_data(data, 2)?;
    check_finite("threshold", threshold)?;
    if run == 0 {
        return Err(invalid("run", "must be at least one"));
    }
    let (mut clusters, mut quiet) = (0, run);
    for &x in data {
        if x > threshold {
            if quiet >= run {
                clusters += 1;
            }
            quiet = 0;
        } else {
            quiet = quiet.saturating_add(1);
        }
    }
    Ok(clusters)
}
/// Estimates the extremal index with the runs method. Use it to find how much high values cluster: 1 means no clustering, and a value near 0 means long bursts.
///
/// Estimate the extremal index as runs clusters divided by strict exceedances.
/// # Usage
/// Supply time-ordered data with at least two finite values, a finite threshold, and `run >= 1`.
/// The dimensionless estimate is in `(0, 1]`; equal-to-threshold values are non-exceedances.
/// # Errors
/// [`Error::InvalidInput`] names invalid `"data"`, `"threshold"`, or `"run"`.
/// [`Error::NoValue`] means there are no exceedances.
/// # Examples
/// ```
/// use ricemath_extreme::threshold::runs_extremal_index;
/// assert_eq!(runs_extremal_index(&[2.0_f32, 2.0], 1.0, 1), Ok(0.5));
/// ```
/// # How it fits
///
/// It divides [`runs_cluster_count`] by the number of values above the threshold. [`intervals_extremal_index`] estimates the same number from the gaps between exceedances. The inverse of the index is roughly the mean size of a cluster.
///
/// # References
/// - No outside source: kind definition.
/// - Method: `docs/methods/threshold.md#runs_extremal_index`
/// <!-- end references -->
/// # See also
/// [`runs_cluster_count`] and [`intervals_extremal_index`].
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data and threshold in U; run counts observations; result dimensionless. Provenance: `spec/extremal_index.yaml` (read status there).
///
///     use ricemath_extreme::threshold::runs_extremal_index; assert!(runs_extremal_index::<f32>(&[2.0, 0.0, 2.0], 1.0, 1).is_ok()); assert!(runs_extremal_index::<f64>(&[2.0, 0.0, 2.0], 1.0, 1).is_ok());
pub fn runs_extremal_index<T: Float>(data: &[T], threshold: T, run: usize) -> Result<T, Error> {
    let clusters = runs_cluster_count(data, threshold, run)?;
    let mut count = T::ZERO;
    let mut total = T::ZERO;
    for &x in data {
        if x > threshold {
            count = count + T::ONE;
        }
    }
    if count == T::ZERO {
        return Err(no_value("no value is above the threshold"));
    }
    for _ in 0..clusters {
        total = total + T::ONE;
    }
    value(total / count)
}
/// Estimates the extremal index from the gaps between values above a threshold. Use it to find how much high values cluster, without choosing a run length.
///
/// Estimate the extremal index from interexceedance times (Ferro–Segers).
/// # Usage
/// Supply at least two finite observations in time order and a finite threshold.
/// For gaps at most two use `2 sum(t)^2 / (m sum(t^2))`; otherwise use
/// `2 sum(t-1)^2 / (m sum((t-1)(t-2)))`, where `m` is the number of gaps.
/// Clamp the dimensionless estimate to one. Equal-to-threshold values do not exceed it.
/// # Errors
/// [`Error::InvalidInput`] names invalid `"data"` or `"threshold"`, in that order.
/// [`Error::NoValue`] means fewer than two exceedances or a zero denominator.
/// # Examples
/// ```
/// use ricemath_extreme::threshold::intervals_extremal_index;
/// assert_eq!(intervals_extremal_index(&[2.0_f64, 0.0, 2.0], 1.0), Ok(1.0));
/// ```
/// # How it fits
///
/// [`runs_extremal_index`] estimates the same number with the runs method and needs a run length. This estimator is the one of Ferro and Segers. The result is at most 1.
///
/// # References
/// - No outside source: kind published.
/// - Method: `docs/methods/threshold.md#intervals_extremal_index`
/// <!-- end references -->
/// # See also
/// [`runs_extremal_index`] uses a specified run length.
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data and threshold in U; gaps count observations; result dimensionless. Provenance: `spec/extremal_index.yaml` (read status there).
///
///     use ricemath_extreme::threshold::intervals_extremal_index; assert!(intervals_extremal_index::<f32>(&[2.0, 0.0, 2.0], 1.0).is_ok()); assert!(intervals_extremal_index::<f64>(&[2.0, 0.0, 2.0], 1.0).is_ok());
pub fn intervals_extremal_index<T: Float>(data: &[T], threshold: T) -> Result<T, Error> {
    check_data(data, 2)?;
    check_finite("threshold", threshold)?;
    let (mut seen, mut small) = (false, true);
    let (mut gap, mut count, mut sum, mut squares, mut shifted, mut products) =
        (T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO);
    for &x in data {
        if x > threshold {
            if seen {
                small = small && gap <= T::TWO;
                count = count + T::ONE;
                sum = sum + gap;
                squares = squares + gap * gap;
                shifted = shifted + (gap - T::ONE);
                products = products + (gap - T::ONE) * (gap - T::TWO);
            }
            seen = true;
            gap = T::ZERO;
        }
        if seen {
            gap = gap + T::ONE;
        }
    }
    let (sum, denominator) = if small {
        (sum, squares)
    } else {
        (shifted, products)
    };
    if count == T::ZERO || denominator == T::ZERO {
        return Err(no_value("fewer than two exceedances or a zero denominator"));
    }
    value((T::TWO * (sum / count) * (sum / denominator)).min(T::ONE))
}

/// Gives the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.
///
/// The sample mean excess over `threshold` (the mean residual life).
///
/// The mean of `x_i - threshold` over the values with `x_i > threshold`. `data` holds at
/// least one finite value, in any order; `threshold` is finite.
///
/// # Usage
///
/// Use this to explore thresholds with a sample mean residual life plot.
/// Use [`gpd_mean_excess`] for a fitted GPD's theoretical mean excess instead.
/// `data` must contain at least one finite value, in any order; `threshold` must be finite.
/// Data, threshold, and returned excess use the same unit.
/// Only values strictly above the threshold contribute; equal values are excluded.
/// The result is an excess, so do not interpret it as an observation including the threshold.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` when a value is not finite or `data` has no value, or
/// `"threshold"` when `threshold` is not finite; [`Error::NoValue`] when no value is above
/// the threshold, or the mean is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::mean_excess;
/// assert_eq!(mean_excess(&[1.0_f64, 2.0, 3.0, 6.0], 2.0).unwrap(), 2.5);
/// ```
///
/// # How it fits
///
/// Use it before [`gpd_fit_pwm`](crate::pwm_fit::gpd_fit_pwm) or [`gpd_fit_mle`](crate::gpd_mle::gpd_fit_mle) to choose a threshold. After the fit, compare it with [`gpd_mean_excess`] of the fitted curve. A plot of this value against the threshold is the mean residual life plot.
///
/// # References
/// - No outside source: kind definition.
/// - Method: `docs/methods/threshold.md#mean_excess`
/// <!-- end references -->
/// # See also
///
/// - [`gpd_mean_excess`]: theoretical mean excess.
/// - [`crate::gpd_fit_pwm`]: fit above a chosen threshold.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, threshold and result in U. Provenance: `spec/threshold.yaml` (read status there).
///
///     use ricemath_extreme::threshold::mean_excess; assert!(mean_excess::<f32>(&[1.0, 2.0, 3.0, 6.0], 2.0).is_ok()); assert!(mean_excess::<f64>(&[1.0, 2.0, 3.0, 6.0], 2.0).is_ok());
pub fn mean_excess<T: Float>(data: &[T], threshold: T) -> Result<T, Error> {
    check_data(data, 1)?;
    check_finite("threshold", threshold)?;
    let mut sum = T::ZERO;
    let mut count = T::ZERO;
    for &x in data {
        if x > threshold {
            sum = sum + (x - threshold);
            count = count + T::ONE;
        }
    }
    if count <= T::ZERO {
        return Err(no_value("no value is above the threshold"));
    }
    value(sum / count)
}

/// Gives the average distance above a level for a GPD curve. Compare it with the mean excess of your data to check the fit.
///
/// The mean excess of a GPD over `level`.
///
/// `(scale + xi (level - threshold)) / (1 - xi)`. `level` and `threshold` are finite and
/// `level` is at least `threshold`; `scale` is finite and greater than 0; `shape` is finite.
///
/// # Usage
///
/// Use this for a GPD's theoretical mean excess; use [`mean_excess`] for a sample estimate.
/// Finite `level` must be at least finite `threshold`; `scale` must be finite and positive.
/// Level, threshold, scale, and returned excess use the data unit; `shape` is dimensionless.
/// Finite `shape` must be below 1; for negative shape, level must be below the upper endpoint.
/// Pass a level in the original data unit, not an excess with the threshold subtracted.
/// The returned excess excludes the level itself.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"level"`, `"threshold"`, `"scale"` or `"shape"` for an input
/// outside its domain (`"level"` also when `level` is below `threshold`);
/// [`Error::NoValue`] for `shape >= 1` (the mean excess is infinite), when `level` is at or
/// above the upper end (`shape < 0` and the numerator is not positive), or when the result
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::gpd_mean_excess;
/// // Exponential (shape 0): the mean excess is the scale at every level.
/// assert_eq!(gpd_mean_excess(5.0_f64, 1.0, 2.0, 0.0).unwrap(), 2.0);
/// ```
///
/// # How it fits
///
/// [`mean_excess`] gives the same number for a sample. [`gpd_mean`](crate::moments::gpd_mean) gives the mean of the values themselves, threshold included. [`gpd_return_level`](crate::return_level::gpd_return_level) gives the level for a return period.
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/threshold.md#gpd_mean_excess`
/// <!-- end references -->
/// # See also
///
/// - [`mean_excess`]: sample estimate.
/// - [`crate::gpd_mean`]: mean observation including the threshold.
/// - [`crate::gpd_return_level`]: level for a specified observation period.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: level, threshold, scale and result in U; shape dimensionless. Provenance: `spec/threshold.yaml` (read status there).
///
///     use ricemath_extreme::threshold::gpd_mean_excess; assert!(gpd_mean_excess::<f32>(5.0, 1.0, 2.0, 0.0).is_ok()); assert!(gpd_mean_excess::<f64>(5.0, 1.0, 2.0, 0.0).is_ok());
pub fn gpd_mean_excess<T: Float>(level: T, threshold: T, scale: T, shape: T) -> Result<T, Error> {
    check_finite("level", level)?;
    check_finite("threshold", threshold)?;
    if level < threshold {
        return Err(invalid("level", "must be at least the threshold"));
    }
    check_positive("scale", scale)?;
    check_finite("shape", shape)?;
    if shape >= T::ONE {
        return Err(no_value("the mean excess is infinite for shape >= 1"));
    }
    let numerator = scale + shape * (level - threshold);
    if numerator <= T::ZERO {
        return Err(no_value("the level is at or above the upper end"));
    }
    value(numerator / (T::ONE - shape))
}

/// Estimates how heavy a heavy tail is from the `k` largest values of sorted data. Use it for data with only positive values and a tail that has no top limit.
///
/// Hill's tail index from the `k` largest observations of ascending sorted `data`.
/// # Usage
/// Use this to explore the positive shape of a heavy tail over several values of `k`.
/// # How it fits
///
/// Try several values of `k` and look for a flat stretch. [`moment_estimator`] and [`pickands_estimator`] also work when the shape is not positive. [`gev_fit_pwm`](crate::pwm_fit::gev_fit_pwm) and [`gpd_fit_pwm`](crate::pwm_fit::gpd_fit_pwm) fit the full curve. See the [Hill estimator](https://en.wikipedia.org/wiki/Hill_estimator).
///
/// # References
/// - No outside source: kind definition.
/// - Method: `docs/methods/threshold.md#hill_estimator`
/// <!-- end references -->
/// # See also
/// [`moment_estimator`] and [`pickands_estimator`] also allow a shape that is not positive.
/// # Errors
/// [`Error::InvalidInput`]: nonfinite/unsorted `"data"`, or `"k"` unless `1 <= k < data.len()`. [`Error::NoValue`] means the threshold is
/// nonpositive or the result is not finite.
/// # Examples
/// ```
/// use ricemath_extreme::threshold::hill_estimator;
/// assert!(hill_estimator(&[1.0_f64, 2.0, 4.0], 2).unwrap() > 0.0);
/// ```
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data in a common positive U; k counts order statistics; result dimensionless. Provenance: `spec/tail_index.yaml` (read status there).
///
///     use ricemath_extreme::threshold::hill_estimator; assert!(hill_estimator::<f32>(&[1.0, 2.0, 4.0, 8.0], 1).is_ok()); assert!(hill_estimator::<f64>(&[1.0, 2.0, 4.0, 8.0], 1).is_ok());
pub fn hill_estimator<T: Float>(data: &[T], k: usize) -> Result<T, Error> {
    check_data(data, 0)?;
    crate::error::check_sorted(data)?;
    if k == 0 || k >= data.len() {
        return Err(invalid("k", "requires 1 <= k < n"));
    }
    let threshold = *data
        .get(data.len() - k - 1)
        .ok_or_else(|| invalid("k", "rank"))?;
    if threshold <= T::ZERO {
        return Err(no_value("the threshold must be positive"));
    }
    let (mut sum, mut count) = (T::ZERO, T::ZERO);
    for &x in data.iter().rev().take(k) {
        let ratio = (x - threshold) / threshold;
        let log = if ratio.is_finite() {
            ratio.ln_1p()
        } else {
            x.ln() - threshold.ln()
        };
        sum = sum + log;
        count = count + T::ONE;
    }
    value(sum / count)
}
/// Estimates the tail shape, of any sign, from the `k` largest values of sorted positive data. Use it to check the shape that a fit gives.
///
/// The Dekkers–Einmahl–de Haan moment tail index of ascending sorted `data`.
/// With log-ratio moments `H` and `M2`, returns `H + 1 - 1 / (2 (1 - H²/M2))`.
/// # Usage
/// Use this for a tail index of any sign from ascending data with a positive tail threshold.
/// # How it fits
///
/// [`hill_estimator`] works for a positive shape only. [`pickands_estimator`] also works for data that are not positive. Try several values of `k` and look for a flat stretch. The estimator is that of Dekkers, Einmahl and de Haan.
///
/// # References
/// - No outside source: kind published.
/// - Method: `docs/methods/threshold.md#moment_estimator`
/// <!-- end references -->
/// # See also
/// [`hill_estimator`] uses the first log moment only.
/// # Errors
/// [`Error::InvalidInput`]: nonfinite/unsorted `"data"`, or `"k"` unless `1 <= k < data.len()`. [`Error::NoValue`] means a nonpositive
/// threshold, degenerate log moments, or a nonfinite result.
/// # Examples
/// ```
/// use ricemath_extreme::threshold::moment_estimator;
/// assert!(moment_estimator(&[1.0_f64, 2.0, 4.0], 2).is_ok());
/// ```
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data in a common positive U; k counts order statistics; result dimensionless. Provenance: `spec/tail_index.yaml` (read status there).
///
///     use ricemath_extreme::threshold::moment_estimator; assert!(moment_estimator::<f32>(&[1.0, 2.0, 4.0, 8.0], 2).is_ok()); assert!(moment_estimator::<f64>(&[1.0, 2.0, 4.0, 8.0], 2).is_ok());
pub fn moment_estimator<T: Float>(data: &[T], k: usize) -> Result<T, Error> {
    let h = hill_estimator(data, k)?;
    let threshold = *data
        .get(data.len() - k - 1)
        .ok_or_else(|| invalid("k", "rank"))?;
    let (mut squares, mut count) = (T::ZERO, T::ZERO);
    for &x in data.iter().rev().take(k) {
        let ratio = (x - threshold) / threshold;
        let log = if ratio.is_finite() {
            ratio.ln_1p()
        } else {
            x.ln() - threshold.ln()
        };
        squares = squares + log * log;
        count = count + T::ONE;
    }
    let m2 = squares / count;
    let denominator = T::ONE - h * h / m2;
    if m2 <= T::ZERO || denominator <= T::ZERO {
        return Err(no_value("the log moments are degenerate"));
    }
    value(h + T::ONE - T::HALF / denominator)
}
/// Estimates the tail shape, of any sign, from three ranks of sorted data. Use it when the data need not be positive.
///
/// Pickands' tail index from ranks `k`, `2k`, and `4k` counted from the largest.
/// Requires ascending data and positive adjacent rank gaps.
/// # Usage
/// Use this for a tail index of any sign when the data need not be positive.
/// # How it fits
///
/// [`hill_estimator`] and [`moment_estimator`] use more of the top values. Try several values of `k` and look for a flat stretch. The estimator is that of Pickands.
///
/// # References
/// - No outside source: kind published.
/// - Method: `docs/methods/threshold.md#pickands_estimator`
/// <!-- end references -->
/// # See also
/// [`hill_estimator`] and [`moment_estimator`] use log ratios above a positive threshold.
/// # Errors
/// [`Error::InvalidInput`]: nonfinite/unsorted `"data"`, or `"k"` unless `k >= 1` and `4k <= data.len()`. [`Error::NoValue`] means a zero
/// rank gap or a nonfinite result.
/// # Examples
/// ```
/// use ricemath_extreme::threshold::pickands_estimator;
/// assert!(pickands_estimator(&[1.0_f64, 2.0, 4.0, 8.0], 1).is_ok());
/// ```
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data in U; k counts order statistics; result dimensionless. Provenance: `spec/tail_index.yaml` (read status there).
///
///     use ricemath_extreme::threshold::pickands_estimator; assert!(pickands_estimator::<f32>(&[1.0, 2.0, 4.0, 8.0], 1).is_ok()); assert!(pickands_estimator::<f64>(&[1.0, 2.0, 4.0, 8.0], 1).is_ok());
pub fn pickands_estimator<T: Float>(data: &[T], k: usize) -> Result<T, Error> {
    check_data(data, 0)?;
    crate::error::check_sorted(data)?;
    if k == 0 || k > data.len() / 4 {
        return Err(invalid("k", "requires 1 <= k <= n/4"));
    }
    let at = |rank| {
        data.get(data.len() - rank)
            .copied()
            .ok_or_else(|| invalid("k", "rank"))
    };
    let (a, b, c) = (at(k)?, at(2 * k)?, at(4 * k)?);
    if a <= b || b <= c {
        return Err(no_value("the rank gaps must be positive"));
    }
    // Take logs before dividing gaps; halve both endpoints if subtraction overflows.
    let log_gap = |a: T, b: T| {
        let gap = a - b;
        if gap.is_finite() {
            gap.ln()
        } else {
            (a * T::HALF - b * T::HALF).ln() + T::TWO.ln()
        }
    };
    value((log_gap(a, b) - log_gap(b, c)) / T::TWO.ln())
}

#[rustfmt::skip]
#[path = "generated/threshold.rs"]
mod forms;
pub use forms::*;


/// Independent-input uncertainty of [`mean_excess`].
///
/// # Usage
/// Pass measured data and threshold and a workspace of at least `data.len()` numbers.
/// Within a fixed exceedance set, each contributing observation has slope `1/count`
/// and the threshold has slope `-1`. A measured value on the threshold has no slope.
/// Range and units: as the plain mean; standard deviation is in the data unit.
/// Precision: f64 analytic first-order propagation for independent inputs.
/// Provenance: differentiation of the sample mean definition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` at a measured classification boundary.
/// # Examples
/// ```
/// use ricemath_extreme::{threshold::mean_excess_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = mean_excess_u(&[m(1.0), m(2.0)], m(0.0), &mut [0.0; 2]).unwrap();
/// assert_eq!(r.value, 1.5);
/// ```
/// # See also
/// [`mean_excess`] for the strict exceedance rule.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#mean_excess_u`
/// <!-- end references -->
pub fn mean_excess_u(
    data: &[crate::uncertain::Measured<f64>],
    threshold: crate::uncertain::Measured<f64>,
    work: &mut [f64],
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    use crate::uncertain::{Unavailable, UncertainError, Warning, WarningKind};
    let sample = crate::numeric_slope::sample(data, work)?;
    let value = mean_excess(sample, threshold.value())?;
    let mut count = 0.0;
    let mut sd = 0.0;
    let mut warning = None;
    for x in data {
        let gap = x.value() - threshold.value();
        if gap.abs() <= 0.0 && (x.std_dev() > 0.0 || threshold.std_dev() > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable { reason: "an uncertain observation is on the threshold" }));
        }
        if gap.abs() <= 2.0 * libm::hypot(x.std_dev(), threshold.std_dev()) && (x.std_dev() > 0.0 || threshold.std_dev() > 0.0) {
            warning = Some(Warning { kind: WarningKind::NearLimit, input: "data" });
        }
        if gap > 0.0 { count += 1.0; sd = libm::hypot(sd, x.std_dev()); }
    }
    crate::numeric_slope::finish(value, libm::hypot(sd / count, threshold.std_dev()), warning)
}
