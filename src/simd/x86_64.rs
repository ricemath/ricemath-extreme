//! AVX2 kernels: 4 lanes of `f64`, 8 lanes of `f32`. Each lane does the operations of the scalar
//! function in the same order, with no fused multiply-add. A lane that is not plainly valid
//! (non-finite input, out of range, non-finite result) is computed again by the scalar function.

use core::arch::x86_64::{
    __m256, __m256d, _CMP_EQ_OQ, _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LT_OQ, _mm256_add_pd, _mm256_add_ps,
    _mm256_and_pd, _mm256_and_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd,
    _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_setzero_pd, _mm256_setzero_ps,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

use super::Op;
use crate::error::Error;
use crate::float::Float;

/// Defines the kernel and the driver for one lane type; the intrinsic names are the only difference.
macro_rules! lane_kernel {
    (
        $drive:ident, $t:ty, $lanes:expr, $v:ty, $load:ident, $store:ident,
        $set1:ident, $zero:ident, $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident,
        $cmp:ident, $mask:ident
    ) => {
        /// Runs whole chunks with the kernel and the tail with the scalar function. The whole loop
        /// is inside this function, so every intrinsic is inlined into one AVX2 body.
        ///
        /// # Safety
        /// The CPU must support AVX2, `T` must have the size of `$t`, and each input must have at
        /// least `out.len()` values.
        #[target_feature(enable = "avx2")]
        unsafe fn $drive<T: Float, const N: usize>(
            op: Op,
            inputs: [&[T]; N],
            out: &mut [Result<T, Error>],
            scalar: &impl Fn([T; N]) -> Result<T, Error>,
        ) {
            let zero = $zero();
            let one = $set1(1.0);
            let half = $set1(0.5);
            let finite = |x: $v| $cmp::<{ _CMP_EQ_OQ }>($sub(x, x), zero);
            let mut base = 0;
            for chunk in out.chunks_mut($lanes) {
                let n = chunk.len();
                let mut res = [0.0; $lanes];
                let mut mask = 0;
                if n == $lanes && inputs.iter().all(|i| i.len() >= base + $lanes) {
                    // Mean and Variance read three inputs: the fourth pointer repeats the first.
                    let p = |k: usize| -> *const $t {
                        inputs
                            .get(k)
                            .or(inputs.first())
                            .map_or(core::ptr::null(), |s| {
                                s.as_ptr().wrapping_add(base).cast::<$t>()
                            })
                    };
                    // SAFETY: every input has at least `base + $lanes` values (checked above) and
                    // `T` has the size of `$t`, so each unaligned load stays in bounds.
                    let a = unsafe { $load(p(0)) };
                    // SAFETY: as for the first load; `p(1)` falls back to the first input.
                    let b = unsafe { $load(p(1)) };
                    // SAFETY: as for the first load; `p(2)` falls back to the first input.
                    let c = unsafe { $load(p(2)) };
                    // SAFETY: as for the first load; `p(3)` falls back to the first input.
                    let d = unsafe { $load(p(3)) };
                    let (ok, r) = match op {
                        Op::Mean => {
                            let ok = $and(
                                $and($and(finite(a), finite(b)), $cmp::<{ _CMP_GT_OQ }>(b, zero)),
                                $and(finite(c), $cmp::<{ _CMP_LT_OQ }>(c, one)),
                            );
                            (ok, $add(a, $div(b, $sub(one, c))))
                        }
                        Op::Variance => {
                            let ok = $and(
                                $and($and(finite(a), finite(b)), $cmp::<{ _CMP_GT_OQ }>(b, zero)),
                                $and(finite(c), $cmp::<{ _CMP_LT_OQ }>(c, half)),
                            );
                            let s = $div(b, $sub(one, c));
                            (ok, $div($mul(s, s), $sub(one, $add(c, c))))
                        }
                        Op::MeanExcess => {
                            let num = $add(c, $mul(d, $sub(a, b)));
                            let ok = $and(
                                $and($and(finite(a), finite(b)), $cmp::<{ _CMP_GE_OQ }>(a, b)),
                                $and(
                                    $and(finite(c), $cmp::<{ _CMP_GT_OQ }>(c, zero)),
                                    $and(finite(d), $cmp::<{ _CMP_LT_OQ }>(d, one)),
                                ),
                            );
                            (
                                $and(ok, $cmp::<{ _CMP_GT_OQ }>(num, zero)),
                                $div(num, $sub(one, d)),
                            )
                        }
                    };
                    let ok = $and(ok, finite(r));
                    // SAFETY: `res` has `$lanes` values, so the unaligned store stays in bounds.
                    unsafe { $store(res.as_mut_ptr(), r) };
                    mask = $mask(ok);
                }
                for (j, slot) in chunk.iter_mut().enumerate() {
                    *slot = match res.get(j) {
                        Some(r) if (mask >> j) & 1 == 1 => {
                            Ok(T::from_f64(<$t as Float>::to_f64(*r)))
                        }
                        _ => {
                            let mut lane = [T::ZERO; N];
                            for (x, input) in lane.iter_mut().zip(inputs.iter()) {
                                if let Some(v) = input.get(base + j) {
                                    *x = *v;
                                }
                            }
                            scalar(lane)
                        }
                    };
                }
                base += n;
            }
        }
    };
}

lane_kernel!(
    drive_f64,
    f64,
    4,
    __m256d,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_setzero_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_and_pd,
    _mm256_cmp_pd,
    _mm256_movemask_pd
);
lane_kernel!(
    drive_f32,
    f32,
    8,
    __m256,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_setzero_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_and_ps,
    _mm256_cmp_ps,
    _mm256_movemask_ps
);

/// Runs the AVX2 kernel for `f64` or `f32` lanes. The caller has checked that AVX2 is present.
pub(super) fn run<T: Float, const N: usize>(
    op: Op,
    inputs: [&[T]; N],
    out: &mut [Result<T, Error>],
    scalar: &impl Fn([T; N]) -> Result<T, Error>,
) {
    if size_of::<T>() == 8 {
        // SAFETY: the caller checked AVX2; `T` is `f64`; the caller checked the input lengths.
        unsafe { drive_f64(op, inputs, out, scalar) };
    } else {
        // SAFETY: as above, with `T` equal to `f32`.
        unsafe { drive_f32(op, inputs, out, scalar) };
    }
}
