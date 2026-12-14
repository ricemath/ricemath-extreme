//! Scalar lane kernel: runs a scalar function over chunks of at most 64 lanes on the stack.

use crate::error::Error;
use crate::float::Float;

/// The largest number of lanes in one chunk.
const CHUNK: usize = 64;

/// The name of the kernel in use. Today every build uses the scalar kernel.
///
/// # Usage
///
/// Call this to report which lane kernel a batch function runs.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_extreme::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// - [`gpd_mean_batch`](crate::batch::gpd_mean_batch): a batch function.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Runs `f` for each lane. The caller has checked that every input has `out.len()` lanes.
/// Each chunk is copied to a stack array, then each lane is computed in order.
pub(super) fn run<T: Float, const N: usize>(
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
        for (slot, lane) in out_chunk.iter_mut().zip(lanes.iter()) {
            *slot = f(*lane);
        }
        base += n;
    }
}
