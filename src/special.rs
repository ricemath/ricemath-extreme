//! Crate-internal helpers with the limits at 0 as their own branches (design point C5 of
//! `PLAN.md`): `ln(1 + u) / u`, `(exp(v) - 1) / v`, and the log gamma function near 1.
//!
//! The shape `xi` of the GEV and GPD formulas divides: `(1 + xi z)^(-1/xi)` and
//! `(y^(-xi) - 1) / xi` have removable singularities at `xi = 0`. The textbook forms lose all
//! digits for a small `xi`; these helpers do not:
//!
//! ```text
//! log1p_ratio(u) = ln_1p(u) / u   (1 at u = 0)      ln(1 + xi z) / xi = z * log1p_ratio(xi z)
//! exprel(v)      = exp_m1(v) / v  (1 at v = 0)      (y^(-xi) - 1) / xi = -ln(y) * exprel(-xi ln y)
//! ```
//!
//! `ln_gamma_1p_ratio(x) = ln Gamma(1 + x) / x` (`-EULER` at 0) for `|x| <= 1/4` by its
//! zeta series `-EULER + sum_(n >= 2) (-1)^n zeta(n) x^(n - 1) / n`; `ln_gamma_1p(x)` is
//! `x * ln_gamma_1p_ratio(x)` there and libm `lgamma(1 + x)` outside. The series of
//! `ln Gamma(1 - 2 xi) - 2 ln Gamma(1 - xi)` (`gamma_variance_ratio`) is
//! `sum_(n >= 2) zeta(n) (2^n - 2) xi^n / n`: its terms have one sign, so it has no
//! cancellation. The zeta values are the generated constants of `src/generated/consts.rs`.

use crate::float::Float;
use crate::generated::consts::{EULER, ZETA};

/// The largest `|x|` of the zeta series (`ln_gamma_1p_ratio`, `gamma_variance_ratio`).
pub(crate) const SERIES_LIMIT: f64 = 0.25;

/// `ln_1p(u) / u`, and 1 at `u = 0`. `u > -1`.
pub(crate) fn log1p_ratio<T: Float>(u: T) -> T {
    if u == T::ZERO { T::ONE } else { u.ln_1p() / u }
}

/// `exp_m1(v) / v`, and 1 at `v = 0`.
pub(crate) fn exprel<T: Float>(v: T) -> T {
    if v == T::ZERO { T::ONE } else { v.exp_m1() / v }
}

/// `ln Gamma(1 + x) / x` for `|x| <= 1/4` (zeta series, Horner from the last term), and
/// `-EULER` at `x = 0`.
pub(crate) fn ln_gamma_1p_ratio<T: Float>(x: T) -> T {
    // sum_(n >= 2) (-1)^n zeta(n) x^(n - 2) / n, from the largest n down.
    let mut acc = T::ZERO;
    let mut n = T::from_f64(61.0);
    // ZETA ends with zeta(60): the last term has an even n.
    let mut even = true;
    for z in ZETA.iter().rev() {
        n = n - T::ONE;
        let c = T::from_f64(*z) / n;
        acc = acc * x + if even { c } else { -c };
        even = !even;
    }
    -T::from_f64(EULER) + x * acc
}

/// `ln Gamma(1 + x)` for `x > -1`: the zeta series for `|x| <= 1/4`, libm `lgamma` outside.
pub(crate) fn ln_gamma_1p<T: Float>(x: T) -> T {
    if x.abs() <= T::from_f64(SERIES_LIMIT) {
        x * ln_gamma_1p_ratio(x)
    } else {
        (T::ONE + x).ln_gamma()
    }
}

/// `(ln Gamma(1 - 2 xi) - 2 ln Gamma(1 - xi)) / xi^2` for `|xi| <= 1/4`: the series
/// `sum_(n >= 2) zeta(n) (2^n - 2) xi^(n - 2) / n` (`zeta(2) = pi^2 / 6` at `xi = 0`).
pub(crate) fn gamma_variance_ratio<T: Float>(xi: T) -> T {
    let mut acc = T::ZERO;
    let mut n = T::from_f64(61.0);
    let mut two_n = T::from_f64(libm::ldexp(1.0, 61));
    for z in ZETA.iter().rev() {
        n = n - T::ONE;
        two_n = two_n * T::HALF;
        acc = acc * xi + T::from_f64(*z) * ((two_n - T::TWO) / n);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::{exprel, gamma_variance_ratio, ln_gamma_1p, ln_gamma_1p_ratio, log1p_ratio};
    use crate::float::Float;

    fn close(a: f64, b: f64, k: f64) -> bool {
        Float::abs(a - b) <= k * f64::EPSILON * Float::abs(b)
    }

    #[test]
    fn ratios_at_and_near_zero() {
        assert_eq!(log1p_ratio(0.0_f64).to_bits(), 1.0_f64.to_bits());
        assert_eq!(exprel(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert!(close(log1p_ratio(1e-20_f64), 1.0, 1.0));
        assert!(close(exprel(-1e-20_f64), 1.0, 1.0));
        // ln(2) / 1 and (e - 1) / 1.
        assert!(close(log1p_ratio(1.0_f64), core::f64::consts::LN_2, 2.0));
        assert!(close(exprel(1.0_f64), core::f64::consts::E - 1.0, 2.0));
    }

    #[test]
    fn log_gamma_series_and_libm_agree() {
        // At the switch point both methods give ln Gamma(1 + x).
        for x in [-0.25_f64, -0.1, 0.1, 0.25] {
            let series = x * ln_gamma_1p_ratio(x);
            let lib = Float::ln_gamma(1.0 + x);
            assert!(close(series, lib, 16.0), "{x}: {series} {lib}");
        }
        // ln Gamma(1 + x) / x tends to -Euler; ln Gamma(2) = 0.
        assert!(close(
            ln_gamma_1p_ratio(0.0_f64),
            -0.577_215_664_901_532_9,
            1.0
        ));
        assert!(ln_gamma_1p(1.0_f64).abs() <= f64::EPSILON);
        // ln Gamma(1 - 2 xi) - 2 ln Gamma(1 - xi) by the two methods at xi = 0.2.
        let v = gamma_variance_ratio(0.2_f64) * 0.04;
        let lib = Float::ln_gamma(0.6_f64) - 2.0 * Float::ln_gamma(0.8_f64);
        assert!(close(v, lib, 64.0), "{v} {lib}");
        assert!(close(
            gamma_variance_ratio(0.0_f64),
            core::f64::consts::PI * core::f64::consts::PI / 6.0,
            2.0
        ));
    }
}
