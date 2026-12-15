//! NEON kernels: 2 lanes of `f64`, 4 lanes of `f32`. Each lane does the operations of the scalar
//! function in the same order, with no fused multiply-add. A lane that is not plainly valid
//! (non-finite input, out of range, non-finite result) is computed again by the scalar function.

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vandq_u32, vandq_u64, vceqq_f32, vceqq_f64,
    vcgeq_f32, vcgeq_f64, vcgtq_f32, vcgtq_f64, vcltq_f32, vcltq_f64, vdivq_f32, vdivq_f64,
    vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64,
    vst1q_u32, vst1q_u64, vsubq_f32, vsubq_f64,
};

use super::Op;
use crate::error::Error;
use crate::float::Float;

/// Defines the kernel and the driver for one lane type; the intrinsic names are the only difference.
macro_rules! lane_kernel {
    (
        $kernel:ident, $drive:ident, $t:ty, $lanes:expr, $v:ty, $load:ident, $store:ident,
        $set1:ident, $uint:ty, $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident,
        $eq:ident, $gt:ident, $lt:ident, $ge:ident, $mask_store:ident
    ) => {
        /// Computes one chunk. A nonzero mask value marks a plainly valid lane.
        #[target_feature(enable = "neon")]
        unsafe fn $kernel(
            op: Op,
            ins: &[[$t; $lanes]; 4],
            out: &mut [$t; $lanes],
        ) -> [$uint; $lanes] {
            let [pa, pb, pc, pd] = ins;
            // SAFETY: each array has `$lanes` values, so the unaligned load stays in bounds.
            let a: $v = unsafe { $load(pa.as_ptr()) };
            // SAFETY: as above.
            let b: $v = unsafe { $load(pb.as_ptr()) };
            // SAFETY: as above.
            let c: $v = unsafe { $load(pc.as_ptr()) };
            // SAFETY: as above.
            let d: $v = unsafe { $load(pd.as_ptr()) };
            let zero = $set1(0.0);
            let one = $set1(1.0);
            let finite = |x: $v| $eq($sub(x, x), zero);
            let (ok, r) = match op {
                Op::Mean => {
                    let ok = $and(
                        $and($and(finite(a), finite(b)), $gt(b, zero)),
                        $and(finite(c), $lt(c, one)),
                    );
                    (ok, $add(a, $div(b, $sub(one, c))))
                }
                Op::Variance => {
                    let ok = $and(
                        $and($and(finite(a), finite(b)), $gt(b, zero)),
                        $and(finite(c), $lt(c, $set1(0.5))),
                    );
                    let s = $div(b, $sub(one, c));
                    (ok, $div($mul(s, s), $sub(one, $add(c, c))))
                }
                Op::MeanExcess => {
                    let num = $add(c, $mul(d, $sub(a, b)));
                    let ok = $and(
                        $and($and(finite(a), finite(b)), $ge(a, b)),
                        $and($and(finite(c), $gt(c, zero)), $and(finite(d), $lt(d, one))),
                    );
                    ($and(ok, $gt(num, zero)), $div(num, $sub(one, d)))
                }
            };
            let ok = $and(ok, finite(r));
            // SAFETY: `out` has `$lanes` values, so the unaligned store stays in bounds.
            unsafe { $store(out.as_mut_ptr(), r) };
            let mut mask = [0; $lanes];
            // SAFETY: `mask` has `$lanes` elements for this store.
            unsafe { $mask_store(mask.as_mut_ptr(), ok) };
            mask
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
                    // SAFETY: NEON is part of the AArch64 baseline.
                    unsafe { $kernel(op, &ins, &mut res) }
                } else {
                    [0; $lanes]
                };
                for (j, (slot, lane)) in chunk.iter_mut().zip(raw.iter()).enumerate() {
                    *slot = match res.get(j) {
                        Some(r) if mask.get(j).is_some_and(|m| *m != 0) => {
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
    2,
    float64x2_t,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    u64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64,
    vandq_u64,
    vceqq_f64,
    vcgtq_f64,
    vcltq_f64,
    vcgeq_f64,
    vst1q_u64
);
lane_kernel!(
    kernel_f32,
    drive_f32,
    f32,
    4,
    float32x4_t,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    u32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32,
    vandq_u32,
    vceqq_f32,
    vcgtq_f32,
    vcltq_f32,
    vcgeq_f32,
    vst1q_u32
);

/// Runs the NEON kernel for `f64` or `f32` lanes on `AArch64`.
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
