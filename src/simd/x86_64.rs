//! AVX2 kernels for the batch functions. Each group of 4 lanes runs the operations of the scalar
//! code in the same order, with no fused multiply-add. A group that has a lane with an error, or
//! a non-finite result, is left to the scalar function, so the errors are the same.
//!
//! The f32 lanes are computed as f64 and rounded to f32 after each operation. For one add,
//! subtract, multiply or divide this gives the f32 result (53 bits are at least 2 * 24 + 2).

use core::arch::x86_64::{
    __m256d, _CMP_EQ_OQ, _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LT_OQ, _mm256_add_pd, _mm256_and_pd,
    _mm256_cmp_pd, _mm256_cvtpd_ps, _mm256_cvtps_pd, _mm256_div_pd, _mm256_movemask_pd,
    _mm256_mul_pd, _mm256_set_pd, _mm256_set1_pd, _mm256_storeu_pd, _mm256_sub_pd,
};

use crate::float::Float;

/// The batch function that a group runs.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    /// `gpd_mean`: inputs loc, scale, shape.
    Mean,
    /// `gpd_variance`: inputs loc, scale, shape.
    Variance,
    /// `gpd_mean_excess`: inputs level, threshold, scale, shape.
    Excess,
}

/// True when the processor has AVX2.
pub(crate) fn available() -> bool {
    std::is_x86_feature_detected!("avx2")
}

/// The result of 4 lanes when every lane is plain (no error, finite result), else `None`.
/// The caller has checked `available()`.
pub(crate) fn group<T: Float, const N: usize>(op: Op, rows: &[[T; N]]) -> Option<[T; 4]> {
    let mut cols = [[0.0_f64; 4]; 4];
    for (lane, row) in rows.iter().take(4).enumerate() {
        for (k, x) in row.iter().enumerate() {
            *cols.get_mut(k)?.get_mut(lane)? = x.to_f64();
        }
    }
    let single = T::from_f64(0.1).to_f64().to_bits() != 0.1_f64.to_bits();
    let mut out = [0.0_f64; 4];
    // SAFETY: the caller checked `available()`, so the processor has AVX2.
    let plain = unsafe { avx2(op, single, &cols, &mut out) };
    plain.then(|| out.map(T::from_f64))
}

/// Computes 4 lanes into `out`; false when any lane is not plain.
///
/// # Safety
/// The processor must have AVX2.
#[target_feature(enable = "avx2")]
unsafe fn avx2(op: Op, single: bool, cols: &[[f64; 4]; 4], out: &mut [f64; 4]) -> bool {
    let col = |k: usize| {
        let c = cols.get(k).copied().unwrap_or([0.0; 4]);
        _mm256_set_pd(c[3], c[2], c[1], c[0])
    };
    // Rounds to the type of the caller after each operation.
    let r = |x: __m256d| {
        if single {
            _mm256_cvtps_pd(_mm256_cvtpd_ps(x))
        } else {
            x
        }
    };
    let (zero, one) = (_mm256_set1_pd(0.0), _mm256_set1_pd(1.0));
    let finite = |x: __m256d| _mm256_cmp_pd::<_CMP_EQ_OQ>(_mm256_sub_pd(x, x), zero);
    let and = |a: __m256d, b: __m256d| _mm256_and_pd(a, b);
    let (v, ok) = match op {
        Op::Mean | Op::Variance => {
            let (loc, scale, shape) = (col(0), col(1), col(2));
            let q = r(_mm256_div_pd(scale, r(_mm256_sub_pd(one, shape))));
            let mut ok = and(finite(loc), finite(shape));
            ok = and(ok, _mm256_cmp_pd::<_CMP_GT_OQ>(scale, zero));
            if matches!(op, Op::Mean) {
                ok = and(ok, _mm256_cmp_pd::<_CMP_LT_OQ>(shape, one));
                (r(_mm256_add_pd(loc, q)), ok)
            } else {
                ok = and(ok, _mm256_cmp_pd::<_CMP_LT_OQ>(shape, _mm256_set1_pd(0.5)));
                let num = r(_mm256_mul_pd(q, q));
                let den = r(_mm256_sub_pd(one, r(_mm256_add_pd(shape, shape))));
                (r(_mm256_div_pd(num, den)), ok)
            }
        }
        Op::Excess => {
            let (level, thr, scale, shape) = (col(0), col(1), col(2), col(3));
            let mut ok = and(finite(level), finite(thr));
            ok = and(ok, _mm256_cmp_pd::<_CMP_GE_OQ>(level, thr));
            ok = and(ok, _mm256_cmp_pd::<_CMP_GT_OQ>(scale, zero));
            ok = and(ok, finite(shape));
            ok = and(ok, _mm256_cmp_pd::<_CMP_LT_OQ>(shape, one));
            let span = r(_mm256_sub_pd(level, thr));
            let num = r(_mm256_add_pd(scale, r(_mm256_mul_pd(shape, span))));
            ok = and(ok, _mm256_cmp_pd::<_CMP_GT_OQ>(num, zero));
            (r(_mm256_div_pd(num, r(_mm256_sub_pd(one, shape)))), ok)
        }
    };
    let ok = and(ok, finite(v));
    // SAFETY: `out` has room for 4 f64, and `_mm256_storeu_pd` needs no alignment.
    unsafe { _mm256_storeu_pd(out.as_mut_ptr(), v) };
    _mm256_movemask_pd(ok) == 0xF
}
