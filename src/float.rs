//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// Range: `f32` or `f64` only. Unit: not applicable (the unit is that of each argument).
/// Errors: not applicable. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
pub trait Float:
    num_core::measured::MeasuredFloat
    + Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    ///
    /// Range: exactly 0. Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const ZERO: Self;
    /// 1.
    ///
    /// Range: exactly 1. Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const ONE: Self;
    /// 2.
    ///
    /// Range: exactly 2. Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const TWO: Self;
    /// 1/2.
    ///
    /// Range: exactly 0.5. Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const HALF: Self;
    /// A quiet NaN.
    ///
    /// Range: not applicable (NaN). Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const NAN: Self;
    /// Positive infinity.
    ///
    /// Range: not applicable (positive infinity). Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    ///
    /// Range: `2^-23` (`f32`) or `2^-52` (`f64`). Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const EPSILON: Self;
    /// The largest finite value.
    ///
    /// Range: the largest finite value of the type. Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const MAX: Self;
    /// The smallest positive normal value.
    ///
    /// Range: `2^-126` (`f32`) or `2^-1022` (`f64`). Unit: dimensionless. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    ///
    /// Range: 24 (`f32`) or 53 (`f64`). Unit: bits. Provenance: design point C1 of `PLAN.md`; IEEE 754 binary32/binary64 values of `core`.
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// `self` raised to the power `y` (libm).
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// `ln |Gamma(self)|` (libm `lgamma_r`).
    #[must_use]
    fn ln_gamma(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $consts:ident, $sqrt:path, $exp:path, $expm1:path, $ln:path, $ln1p:path, $pow:path, $lgamma:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                <$t as Convert>::from_f64(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                <$t as Convert>::to_f64(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn powf(self, y: Self) -> Self {
                $pow(self, y)
            }
            #[inline]
            fn ln_gamma(self) -> Self {
                $lgamma(self).0
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The conversions to and from `f64`, one impl per type (no cast of a type to itself).
trait Convert {
    fn from_f64(v: f64) -> Self;
    fn to_f64(self) -> f64;
}

impl Convert for f64 {
    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}

impl Convert for f32 {
    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "rounding f64 to the nearest f32 is the purpose of this conversion"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl_float!(
    f32,
    u32,
    f32,
    libm::sqrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::powf,
    libm::lgammaf_r
);
impl_float!(
    f64,
    u64,
    f64,
    libm::sqrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::pow,
    libm::lgamma_r
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::ln(1.0_f64).to_bits(), 0);
        assert_eq!(Float::exp(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::exp_m1(0.0_f64).to_bits(), 0);
        assert_eq!(Float::ln_1p(0.0_f64).to_bits(), 0);
        assert_eq!(Float::powf(2.0_f64, 10.0).to_bits(), 1024.0_f64.to_bits());
        assert_eq!(Float::ln_gamma(1.0_f64).to_bits(), 0);
        assert_eq!(
            Float::ln_gamma(3.0_f32).to_bits(),
            Float::ln(2.0_f32).to_bits()
        );
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(<f64 as Float>::ZERO.to_bits(), 0);
        assert_eq!(<f64 as Float>::ONE.to_bits(), 1.0_f64.to_bits());
    }
}
