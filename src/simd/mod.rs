//! SIMD lane kernels behind the feature `simd`. The scalar function is the definition: a lane
//! that is not plainly valid goes to the scalar function, so each lane has the scalar bits.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::error::Error;
use crate::float::Float;

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

/// Which scalar function a kernel runs.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    /// `gpd_mean(loc, scale, shape)`.
    Mean,
    /// `gpd_variance(loc, scale, shape)`.
    Variance,
    /// `gpd_mean_excess(level, threshold, scale, shape)`.
    MeanExcess,
}

/// Set by the test hook: run the scalar kernel even when SIMD is available.
static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// The name of the kernel in use.
pub(crate) fn kernel_name() -> &'static str {
    if !available() {
        return "scalar";
    }
    if cfg!(target_arch = "aarch64") {
        "neon"
    } else {
        "avx2"
    }
}

/// True when a supported kernel is available and the hook does not force scalar.
fn available() -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        !FORCE_SCALAR.load(Ordering::Relaxed)
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        if FORCE_SCALAR.load(Ordering::Relaxed) {
            return false;
        }
        #[cfg(all(target_arch = "x86_64", feature = "std"))]
        {
            std::is_x86_feature_detected!("avx2")
        }
        #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
        {
            false
        }
    }
}

/// Runs the SIMD kernel when it is available. Returns `false` when nothing ran.
/// `N` is 3 for `Mean` and `Variance`, and 4 for `MeanExcess`.
pub(crate) fn try_run<T: Float, const N: usize>(
    op: Op,
    inputs: [&[T]; N],
    out: &mut [Result<T, Error>],
    scalar: &impl Fn([T; N]) -> Result<T, Error>,
) -> bool {
    if !available() {
        return false;
    }
    #[cfg(target_arch = "x86_64")]
    {
        // Measured: the AVX2 `f32` variance kernel was not faster than the plain loop at 1000
        // lanes, so that one case keeps the scalar kernel (see `docs/benchmarks.md`).
        if matches!(op, Op::Variance) && size_of::<T>() == 4 {
            return false;
        }
        x86_64::run(op, inputs, out, scalar);
        true
    }
    #[cfg(target_arch = "aarch64")]
    {
        aarch64::run(op, inputs, out, scalar);
        true
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = (op, inputs, out, scalar);
        false
    }
}
