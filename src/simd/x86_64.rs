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
        $kernel:ident, $drive:ident, $t:ty, $lanes:expr, $v:ty, $load:ident, $store:ident,
        $set1:ident, $zero:ident, $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident,
        $cmp:ident, $mask:ident
    ) => {
        /// Computes one chunk. Bit `i` of the result is set when lane `i` is plainly valid.
        #[target_feature(enable = "avx2")]
        unsafe fn $kernel(op: Op, ins: &[[$t; $lanes]; 4], out: &mut [$t; $lanes]) -> i32 {
            let [pa, pb, pc, pd] = ins;
            // SAFETY: each array has `$lanes` values, so the unaligned load stays in bounds.
            let a: $v = unsafe { $load(pa.as_ptr()) };
            // SAFETY: as above.
            let b: $v = unsafe { $load(pb.as_ptr()) };
            // SAFETY: as above.
            let c: $v = unsafe { $load(pc.as_ptr()) };
            // SAFETY: as above.
            let d: $v = unsafe { $load(pd.as_ptr()) };
            let zero = $zero();
            let one = $set1(1.0);
            let finite = |x: $v| $cmp::<{ _CMP_EQ_OQ }>($sub(x, x), zero);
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
                        $and(finite(c), $cmp::<{ _CMP_LT_OQ }>(c, $set1(0.5))),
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
            // SAFETY: `out` has `$lanes` values, so the unaligned store stays in bounds.
            unsafe { $store(out.as_mut_ptr(), r) };
            $mask(ok)
        }

        /// Runs whole chunks with the kernel and the tail with the scalar function.
        fn $drive<T: Float, const N: usize>(
            op: Op,
            inputs: [&[T]; N],
            out: &mut [Result<T, Error>],
            scalar: &impl Fn([T; N]) -> Result<T, Error>,
        ) {
            for (index, chunk) in out.chunks_mut($lanes).enumerate() {
                let base = index * $lanes;
                let mut ins = [[0.0; $lanes]; 4];
                let mut raw = [[T::ZERO; N]; $lanes];
                for (k, input) in inputs.iter().enumerate() {
                    for (j, value) in input.iter().skip(base).take(chunk.len()).enumerate() {
                        if let (Some(lane), Some(row)) = (raw.get_mut(j), ins.get_mut(k)) {
                            if let (Some(slot), Some(cell)) = (lane.get_mut(k), row.get_mut(j)) {
                                *slot = *value;
                                *cell = <$t as Float>::from_f64(value.to_f64());
                            }
                        }
                    }
                }
                // Mean and Variance read three inputs: the fourth array repeats the first.
                if N < 4 {
                    let [first, _, _, last] = &mut ins;
                    *last = *first;
                }
                let mut res = [0.0; $lanes];
                let mask = if chunk.len() == $lanes {
                    // SAFETY: `run` is called only after the run-time check found AVX2.
                    unsafe { $kernel(op, &ins, &mut res) }
                } else {
                    0
                };
                for (j, (slot, lane)) in chunk.iter_mut().zip(raw.iter()).enumerate() {
                    *slot = match res.get(j) {
                        Some(r) if (mask >> j) & 1 == 1 => {
                            Ok(T::from_f64(<$t as Float>::to_f64(*r)))
                        }
                        _ => scalar(*lane),
                    };
                }
            }
        }
    };
}

lane_kernel!(
    kernel_f64,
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
    kernel_f32,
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
        drive_f64(op, inputs, out, scalar);
    } else {
        drive_f32(op, inputs, out, scalar);
    }
}
