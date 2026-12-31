//! The sample L-moments of sorted data, from the unbiased probability-weighted moments.
//!
//! Row: seed. Spec: `spec/sample.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), function `sample_l_moments`, variants `<sample>/<field>` (the data are in
//! `tests/fixtures/samples.tsv`).
//!
//! For `n` sorted values `x_0 <= ... <= x_(n-1)` (index `i` from 0), the unbiased
//! probability-weighted moments are
//!
//! ```text
//! b0 = (1/n) sum x_i
//! b1 = (1/n) sum i / (n - 1) x_i
//! b2 = (1/n) sum i (i - 1) / ((n - 1)(n - 2)) x_i
//! l1 = b0,  l2 = 2 b1 - b0,  l3 = 6 b2 - 6 b1 + b0,  t3 = l3 / l2
//! ```
//!
//! The crate-internal `pwm_weights` gives the weights of `l1`, `l2` and `l3` for one index
//! as exact integer numerators over the common denominators `n`, `(n - 1) n` and
//! `(n - 1)(n - 2) n`, so that each L-moment is one sum `sum w_i x_i` (design point C6 of
//! `PLAN.md`; the PWM fit rows use the same helper). Integer counts are carried as floats
//! (exact below `2^24` in `f32`).

use crate::error::{Error, check_data, check_sorted, no_value, value};
use crate::float::Float;
use crate::types::LMoments;

/// The weights of `l1`, `l2`, `l3` for the index `i` (as a float) of `n` values, `n >= 3`:
/// `[1 / n, (2 i - (n - 1)) / ((n - 1) n), (6 i (i - 1) - 6 i (n - 2) + (n - 1)(n - 2)) /
/// ((n - 1)(n - 2) n)]`.
pub(crate) fn pwm_weights<T: Float>(i: T, n: T) -> [T; 3] {
    let m1 = n - T::ONE;
    let m2 = n - T::TWO;
    let six = T::from_f64(6.0);
    let w1 = T::ONE / n;
    let w2 = (i + i - m1) / (m1 * n);
    let w3 = (six * i * (i - T::ONE) - six * i * m2 + m1 * m2) / (m1 * m2 * n);
    [w1, w2, w3]
}

/// The sums `[l1, l2, l3]` of sorted data (`n >= 3`, checked by the caller).
pub(crate) fn l_sums<T: Float>(data: &[T]) -> [T; 3] {
    let mut n = T::ZERO;
    for _ in data {
        n = n + T::ONE;
    }
    let mut i = T::ZERO;
    let mut sums = [T::ZERO; 3];
    for &x in data {
        let [w1, w2, w3] = pwm_weights(i, n);
        let [s1, s2, s3] = sums;
        sums = [s1 + w1 * x, s2 + w2 * x, s3 + w3 * x];
        i = i + T::ONE;
    }
    sums
}

/// Gives the L-moments of your own sorted data: the centre, the spread and the lopsidedness. Use it as a first look at a sample, before you fit a curve.
///
/// The sample L-moments `l1`, `l2`, `l3` and the L-skewness `t3` of sorted data.
///
/// `data` holds at least 3 finite values, sorted ascending (sort a copy first, for example
/// with `sort_unstable_by(f64::total_cmp)`). The formulas are in the module doc.
///
/// # Usage
///
/// Use this to summarize a sample; use [`crate::gev_l_moments`] for a specified GEV distribution.
/// `data` must contain at least 3 finite values sorted ascending, with positive `l2`.
/// `l1`, `l2`, and `l3` use the data unit; `t3` is dimensionless.
/// Sort a copy if the original order matters; this function does not sort the slice.
/// Constant samples have no L-skewness. Float counters are exact below `2^24` values in `f32`;
/// prefer `f64` for larger samples.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for fewer than 3 values, a value that is not finite, or
/// data that are not sorted ascending; [`Error::NoValue`] when all values are equal
/// (`l2 = 0`, so `t3` has no value) or a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_extreme::sample_l_moments;
/// let m = sample_l_moments(&[1.0_f64, 2.0, 3.0, 4.0]).unwrap();
/// assert_eq!(m.l1, 2.5);
/// assert!((m.l2 - 5.0 / 6.0).abs() < 1e-15);
/// assert!(m.t3.abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`gev_fit_pwm`](crate::pwm_fit::gev_fit_pwm) and [`gpd_fit_pwm`](crate::pwm_fit::gpd_fit_pwm) use the same sums to fit a curve. To check a fit, compare the result with [`gev_l_moments`](crate::lmoments::gev_l_moments) or [`gpd_l_moments`](crate::lmoments::gpd_l_moments). See [L-moments](https://en.wikipedia.org/wiki/L-moment).
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/sample.md#sample_l_moments`
/// <!-- end references -->
/// # See also
///
/// - [`crate::gev_l_moments`]: theoretical GEV L-moments.
/// - [`crate::gpd_l_moments`]: theoretical GPD L-moments.
/// - [`crate::gev_fit_pwm`]: GEV fit from sample L-moments.
/// - [`crate::gpd_fit_pwm`]: GPD fit with a known threshold.
///
/// Evaluation: [caller type and coefficients](crate#evaluation). Units: data, l1, l2, l3 in U; t3 dimensionless. Provenance: `spec/sample.yaml` (read status there).
///
///     use ricemath_extreme::sample::sample_l_moments; assert!(sample_l_moments::<f32>(&[1.0, 2.0, 3.0, 4.0]).is_ok()); assert!(sample_l_moments::<f64>(&[1.0, 2.0, 3.0, 4.0]).is_ok());
pub fn sample_l_moments<T: Float>(data: &[T]) -> Result<LMoments<T>, Error> {
    check_data(data, 3)?;
    check_sorted(data)?;
    let [l1, l2, l3] = l_sums(data);
    if l2 <= T::ZERO {
        return Err(no_value("all values are equal: l2 is 0"));
    }
    Ok(LMoments {
        l1: value(l1)?,
        l2: value(l2)?,
        l3: value(l3)?,
        t3: value(l3 / l2)?,
    })
}

#[rustfmt::skip]
#[path = "generated/sample.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{pwm_weights, sample_l_moments};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn weights_sum_to_one_zero_zero() {
        let n = 7.0_f64;
        let mut s = [0.0_f64; 3];
        for i in 0..7_u8 {
            let w = pwm_weights(f64::from(i), n);
            s = [s[0] + w[0], s[1] + w[1], s[2] + w[2]];
        }
        assert!(Float::abs(s[0] - 1.0) <= 4.0 * f64::EPSILON);
        assert!(Float::abs(s[1]) <= 4.0 * f64::EPSILON);
        assert!(Float::abs(s[2]) <= 4.0 * f64::EPSILON);
    }

    #[test]
    fn errors_and_a_symmetric_sample() {
        assert!(matches!(
            sample_l_moments(&[1.0_f64, 2.0]),
            Err(Error::InvalidInput { name: "data", .. })
        ));
        assert!(matches!(
            sample_l_moments(&[2.0_f32, 2.0, 2.0]),
            Err(Error::NoValue { .. })
        ));
        let m = sample_l_moments(&[-1.0_f32, 0.0, 1.0]).unwrap();
        assert!(m.l1.abs() <= f32::EPSILON && m.t3.abs() <= f32::EPSILON);
        assert!(Float::abs(m.l2 - 2.0 / 3.0) <= 2.0 * f32::EPSILON);
    }
}
