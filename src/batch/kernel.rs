//! Scalar lane kernel: runs a scalar function over chunks of at most 64 lanes on the stack.

use crate::error::Error;
use crate::float::Float;

#[cfg(feature = "simd")]
pub(crate) use crate::simd::Op;

/// Which scalar function a kernel runs; only the SIMD kernels read it.
#[cfg(not(feature = "simd"))]
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    /// `gpd_mean`.
    Mean,
    /// `gpd_variance`.
    Variance,
    /// `gpd_mean_excess`.
    MeanExcess,
}

/// The largest number of lanes in one chunk.
const CHUNK: usize = 64;

/// Tells you which kernel (code path) the batch functions use now: `"avx2"`, `"neon"` or `"scalar"`. Use it to log what your program runs on.
///
/// The name of the kernel in use: `"avx2"` with the feature `simd`, std and a processor with AVX2;
/// `"neon"` with the feature on ARM64; `"scalar"` otherwise.
///
/// # Usage
/// Call this to report which lane kernel a batch function runs.
/// # How it fits
///
/// It applies to [`gpd_mean_batch`](crate::batch::gpd_mean_batch), [`gpd_variance_batch`](crate::batch::gpd_variance_batch) and [`gpd_mean_excess_batch`](crate::batch::gpd_mean_excess_batch). `force_scalar_kernel` changes the choice in tests (feature `simd` only). The [SIMD](https://en.wikipedia.org/wiki/SIMD) kernels need the feature `simd`.
///
///
/// # References
/// - No outside source: kind definition.
/// - Method: docs/methods/kernel.md#batch_kernel
/// <!-- end references -->
/// # See also
/// - [`gpd_mean_batch`](crate::batch::gpd_mean_batch): a batch function.
/// # Examples
///
/// ```
/// assert!(matches!(ricemath_extreme::batch::batch_kernel(), "scalar" | "avx2" | "neon"));
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
}

/// Forces the batch functions to use the scalar kernel, or lets the program choose again. Use it in a test that compares the scalar kernel with the SIMD kernel.
///
/// Test hook: `true` forces the scalar kernel, `false` lets the run-time check choose again.
///
/// # Usage
/// Call this in a test to compare the scalar kernel with the SIMD kernel. Results have the same bits.
/// # How it fits
///
/// [`batch_kernel`](crate::batch::batch_kernel) reports the kernel in use. The results of both kernels have the same bits. See [SIMD](https://en.wikipedia.org/wiki/SIMD).
///
///
/// # References
/// - No outside source: kind definition.
/// - Method: docs/methods/kernel.md#force_scalar_kernel
/// <!-- end references -->
/// # See also
/// - [`batch_kernel`]: the name of the kernel in use.
/// # Examples
///
/// ```
/// ricemath_extreme::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_extreme::batch::batch_kernel(), "scalar");
/// ricemath_extreme::batch::force_scalar_kernel(false);
/// ```
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::force_scalar(on);
}

/// Runs `f` for each lane. The caller has checked that every input has `out.len()` lanes.
/// Each chunk is copied to a stack array, then each lane is computed in order.
pub(super) fn run<T: Float, const N: usize>(
    op: Op,
    inputs: [&[T]; N],
    out: &mut [Result<T, Error>],
    f: impl Fn([T; N]) -> Result<T, Error>,
) {
    #[cfg(feature = "simd")]
    if crate::simd::try_run(op, inputs, out, &f) {
        return;
    }
    #[cfg(not(feature = "simd"))]
    let _ = op;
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
        for (slot, lane) in out_chunk.iter_mut().zip(lanes.iter()) {
            *slot = f(*lane);
        }
        base += n;
    }
}
