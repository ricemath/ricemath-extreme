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

/// The sample mean excess over `threshold` (the mean residual life).
///
/// The mean of `x_i - threshold` over the values with `x_i > threshold`. `data` holds at
/// least one finite value, in any order; `threshold` is finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` when a value is not finite or `data` has no value, or
/// `"threshold"` when `threshold` is not finite; [`Error::NoValue`] when no value is above
/// the threshold, or the mean is not finite.
///
/// # Example
///
/// ```
/// use ricemath_extreme::threshold::mean_excess;
/// assert_eq!(mean_excess(&[1.0_f64, 2.0, 3.0, 6.0], 2.0).unwrap(), 2.5);
/// ```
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

/// The mean excess of a GPD over `level`.
///
/// `(scale + xi (level - threshold)) / (1 - xi)`. `level` and `threshold` are finite and
/// `level` is at least `threshold`; `scale` is finite and greater than 0; `shape` is finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"level"`, `"threshold"`, `"scale"` or `"shape"` for an input
/// outside its domain (`"level"` also when `level` is below `threshold`);
/// [`Error::NoValue`] for `shape >= 1` (the mean excess is infinite), when `level` is at or
/// above the upper end (`shape < 0` and the numerator is not positive), or when the result
/// is not finite.
///
/// # Example
///
/// ```
/// use ricemath_extreme::threshold::gpd_mean_excess;
/// // Exponential (shape 0): the mean excess is the scale at every level.
/// assert_eq!(gpd_mean_excess(5.0_f64, 1.0, 2.0, 0.0).unwrap(), 2.0);
/// ```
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
