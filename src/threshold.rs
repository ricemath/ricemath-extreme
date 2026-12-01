//! Threshold tools of the peaks-over-threshold method: the sample mean excess and the mean
//! excess of a GPD.
//!
//! Status: planned. Row `MEAN-EXCESS` writes this module and its test file
//! `tests/threshold.rs`, and sets `status: implemented` in `spec/threshold.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn mean_excess<T: Float>(data: &[T], threshold: T) -> Result<T, Error>
//! pub fn gpd_mean_excess<T: Float>(level: T, threshold: T, scale: T, shape: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`mean_excess`: `variant` is the sample, `a1` the threshold).
//!
//! `mean_excess`: `crate::error::check_data(data, 1)` (any order), `threshold` finite
//! (`InvalidInput "threshold"`). The mean of `x_i - threshold` over the values with
//! `x_i > threshold`; no such value: `NoValue`. Sum the differences in the order of the data
//! and count them with a float counter (no cast). The plot of this function over a range of
//! thresholds is the mean residual life plot (a GPD gives a straight line).
//!
//! `gpd_mean_excess`: inputs in this order: `level` finite (`InvalidInput "level"`),
//! `threshold` finite (`InvalidInput "threshold"`), then `level >= threshold` (else
//! `InvalidInput "level"`), `scale` finite and greater than 0, `shape` finite. `shape >= 1`: `NoValue`. The mean excess over `level` of
//! a GPD with the given threshold: `(scale + xi (level - threshold)) / (1 - xi)`; a numerator
//! `<= 0` (the level is at or above the upper end, `xi < 0`): `NoValue`. Each result goes
//! through `crate::error::value`.
