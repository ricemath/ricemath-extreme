//! Batch functions: slices in, a slice out. Each lane has the same bits, or the same error, as
//! the scalar function for that lane.
//!
//! The batch functions are in the Rust library only. They allocate nothing: the lanes run in
//! chunks of at most 64 on the stack. Chosen: the three GPD moment functions (add, multiply,
//! divide). Left out: `exp`, `log`, `pow`, fits and early-stop searches.

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;

use kernel::Op;
pub use kernel::batch_kernel;
#[cfg(feature = "simd")]
pub use kernel::force_scalar_kernel;

/// A batch call failed before any lane ran: an input slice and the output slice differ in length.
///
/// Range: not applicable. Unit: not applicable. Provenance: the spec of the scalar function (`spec/moments.yaml`, `spec/threshold.yaml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slice `name` has `found` lanes, and the output has `expected`.
    ///
    /// Range: not applicable. Unit: not applicable. Provenance: the spec of the scalar function (`spec/moments.yaml`, `spec/threshold.yaml`).
    LengthMismatch {
        /// The name of the argument.
        name: &'static str,
        /// The length of the output slice.
        expected: usize,
        /// The length of the input slice.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => {
                write!(f, "`{name}` has {found} lanes, the output has {expected}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// Checks each input against the output length, in argument order.
fn check_lengths<T, const N: usize>(
    inputs: [(&'static str, &[T]); N],
    expected: usize,
) -> Result<(), BatchError> {
    for (name, slice) in inputs {
        if slice.len() != expected {
            return Err(BatchError::LengthMismatch {
                name,
                expected,
                found: slice.len(),
            });
        }
    }
    Ok(())
}

/// Computes [`gpd_mean`](crate::moments::gpd_mean) for many sets of numbers in one call. Use it when you have a table of GPD curves.
///
/// [`gpd_mean`](crate::gpd_mean) for each lane.
///
/// # Usage
/// Pass equal-length slices. The output holds the scalar result for each lane.
/// # How it fits
///
/// The result of each lane is the same as the scalar call. [`gpd_variance_batch`] and [`gpd_mean_excess_batch`] work in the same way. [`batch_kernel`] tells you which kernel runs.
///
/// # See also
/// - [`crate::gpd_mean`]: the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `loc`, `scale` or `shape` differs in length from `out`;
/// then nothing is written. Each lane holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::batch::gpd_mean_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// gpd_mean_batch(&[10.0, 0.0], &[2.0, 1.0], &[0.5, 0.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(14.0));
/// assert_eq!(out[1], Ok(1.0));
/// ```
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: as the scalar function. Provenance: the spec of the scalar function (`spec/moments.yaml`, `spec/threshold.yaml`).
///
///     use ricemath_extreme::batch::gpd_mean_batch; let mut o = [Ok(0.0_f32)]; let mut p = [Ok(0.0_f64)]; assert!(gpd_mean_batch::<f32>(&[0.0], &[1.0], &[0.0], &mut o).is_ok()); assert!(gpd_mean_batch::<f64>(&[0.0], &[1.0], &[0.0], &mut p).is_ok());
pub fn gpd_mean_batch<T: Float>(
    loc: &[T],
    scale: &[T],
    shape: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_lengths(
        [("loc", loc), ("scale", scale), ("shape", shape)],
        out.len(),
    )?;
    kernel::run(Op::Mean, [loc, scale, shape], out, |[a, b, c]| {
        crate::gpd_mean(a, b, c)
    });
    Ok(())
}

/// Computes [`gpd_variance`](crate::moments::gpd_variance) for many sets of numbers in one call. Use it when you have a table of GPD curves.
///
/// [`gpd_variance`](crate::gpd_variance) for each lane.
///
/// # Usage
/// Inputs and output as [`gpd_mean_batch`].
/// # How it fits
///
/// The result of each lane is the same as the scalar call. [`gpd_mean_batch`] and [`gpd_mean_excess_batch`] work in the same way.
///
/// # See also
/// - [`crate::gpd_variance`]: the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when an input differs in length from `out`; nothing is
/// written then. Each lane holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::batch::gpd_variance_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// gpd_variance_batch(&[0.0], &[2.0], &[0.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(4.0));
/// ```
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: as the scalar function. Provenance: the spec of the scalar function (`spec/moments.yaml`, `spec/threshold.yaml`).
///
///     use ricemath_extreme::batch::gpd_variance_batch; let mut o = [Ok(0.0_f32)]; let mut p = [Ok(0.0_f64)]; assert!(gpd_variance_batch::<f32>(&[0.0], &[1.0], &[0.0], &mut o).is_ok()); assert!(gpd_variance_batch::<f64>(&[0.0], &[1.0], &[0.0], &mut p).is_ok());
pub fn gpd_variance_batch<T: Float>(
    loc: &[T],
    scale: &[T],
    shape: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_lengths(
        [("loc", loc), ("scale", scale), ("shape", shape)],
        out.len(),
    )?;
    kernel::run(Op::Variance, [loc, scale, shape], out, |[a, b, c]| {
        crate::gpd_variance(a, b, c)
    });
    Ok(())
}

/// Computes [`gpd_mean_excess`](crate::threshold::gpd_mean_excess) for many sets of numbers in one call. Use it when you have a table of GPD curves and levels.
///
/// [`gpd_mean_excess`](crate::gpd_mean_excess) for each lane.
///
/// # Usage
/// Inputs and output as [`gpd_mean_batch`].
/// # How it fits
///
/// The result of each lane is the same as the scalar call. [`gpd_mean_batch`] and [`gpd_variance_batch`] work in the same way.
///
/// # See also
/// - [`crate::gpd_mean_excess`]: the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when an input differs in length from `out`; nothing is
/// written then. Each lane holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::batch::gpd_mean_excess_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// gpd_mean_excess_batch(&[5.0], &[1.0], &[2.0], &[0.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(2.0));
/// ```
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: as the scalar function. Provenance: the spec of the scalar function (`spec/moments.yaml`, `spec/threshold.yaml`).
///
///     use ricemath_extreme::batch::gpd_mean_excess_batch; let mut o = [Ok(0.0_f32)]; let mut p = [Ok(0.0_f64)]; assert!(gpd_mean_excess_batch::<f32>(&[5.0], &[1.0], &[2.0], &[0.0], &mut o).is_ok()); assert!(gpd_mean_excess_batch::<f64>(&[5.0], &[1.0], &[2.0], &[0.0], &mut p).is_ok());
pub fn gpd_mean_excess_batch<T: Float>(
    level: &[T],
    threshold: &[T],
    scale: &[T],
    shape: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_lengths(
        [
            ("level", level),
            ("threshold", threshold),
            ("scale", scale),
            ("shape", shape),
        ],
        out.len(),
    )?;
    kernel::run(
        Op::MeanExcess,
        [level, threshold, scale, shape],
        out,
        |[a, b, c, d]| crate::gpd_mean_excess(a, b, c, d),
    );
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
