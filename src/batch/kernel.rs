//! Scalar lane kernel: runs a scalar function over chunks of at most 64 lanes on the stack.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::error::Error;
use crate::float::Float;

/// The largest number of lanes in one chunk.
const CHUNK: usize = 64;

/// The name of the kernel in use: `"avx2"` with the feature `simd` on a processor with AVX2
/// (unless forced off), else `"scalar"`.
///
/// # Usage
/// Call this to report which lane kernel a batch function runs.
/// # See also
/// - [`gpd_mean_batch`](crate::batch::gpd_mean_batch): a batch function.
/// # Examples
///
/// ```
/// assert_eq!(ricemath_extreme::batch::batch_kernel(), "scalar");
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    if use_avx2() { "avx2" } else { "scalar" }
}

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`). A test hook.
///
/// # Usage
/// Call this in a test to compare the kernels. The bits of a result do not change.
/// # See also
/// - [`batch_kernel`]: the name of the kernel in use.
/// # Examples
///
/// ```
/// ricemath_extreme::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_extreme::batch::batch_kernel(), "scalar");
/// ricemath_extreme::batch::force_scalar_kernel(false);
/// ```
pub fn force_scalar_kernel(force: bool) {
    FORCE_SCALAR.store(force, Ordering::Relaxed);
}

/// Set by [`force_scalar_kernel`].
static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// True when the AVX2 kernel runs.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn use_avx2() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && crate::simd::x86_64::available()
}

/// True when the AVX2 kernel runs: never in this build.
#[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
fn use_avx2() -> bool {
    false
}

/// The batch function that a lane run computes.
#[derive(Clone, Copy, Debug)]
pub(super) enum Op {
    /// `gpd_mean`.
    Mean,
    /// `gpd_variance`.
    Variance,
    /// `gpd_mean_excess`.
    Excess,
}

/// Writes the results of the groups of 4 lanes with the AVX2 kernel. A group with an error
/// lane goes to the scalar function. `lanes` and `out` have a length that is a multiple of 4.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn vector_part<T: Float, const N: usize>(
    op: Op,
    lanes: &[[T; N]],
    out: &mut [Result<T, Error>],
    f: &impl Fn([T; N]) -> Result<T, Error>,
) {
    use crate::simd::x86_64::{Op as VOp, group};
    let vop = match op {
        Op::Mean => VOp::Mean,
        Op::Variance => VOp::Variance,
        Op::Excess => VOp::Excess,
    };
    for (rows, slots) in lanes.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        if let Some(values) = group(vop, rows) {
            for (slot, v) in slots.iter_mut().zip(values) {
                *slot = Ok(v);
            }
        } else {
            for (slot, row) in slots.iter_mut().zip(rows) {
                *slot = f(*row);
            }
        }
    }
}

/// This build has no vector part: the scalar loop does every lane.
#[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
fn vector_part<T: Float, const N: usize>(
    _op: Op,
    _lanes: &[[T; N]],
    _out: &mut [Result<T, Error>],
    _f: &impl Fn([T; N]) -> Result<T, Error>,
) {
}

/// Runs `f` for each lane. The caller has checked that every input has `out.len()` lanes.
/// Each chunk is copied to a stack array, then each lane is computed in order.
pub(super) fn run<T: Float, const N: usize>(
    op: Op,
    inputs: [&[T]; N],
    out: &mut [Result<T, Error>],
    f: impl Fn([T; N]) -> Result<T, Error>,
) {
    let mut base = 0;
    for out_chunk in out.chunks_mut(CHUNK) {
        let n = out_chunk.len();
        let mut lanes = [[T::ZERO; N]; CHUNK];
        for (k, input) in inputs.iter().enumerate() {
            for (row, value) in lanes.iter_mut().zip(input.iter().skip(base).take(n)) {
                if let Some(slot) = row.get_mut(k) {
                    *slot = *value;
                }
            }
        }
        let done = if use_avx2() { n - n % 4 } else { 0 };
        if let (Some(head), Some(lane_head)) = (out_chunk.get_mut(..done), lanes.get(..done)) {
            vector_part(op, lane_head, head, &f);
        }
        for (slot, lane) in out_chunk.iter_mut().zip(lanes.iter()).skip(done) {
            *slot = f(*lane);
        }
        base += n;
    }
}
