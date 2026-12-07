//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// Range: one of the variants below (the enum is `non_exhaustive`). Unit: not applicable.
/// Errors: each variant states its meaning; C, Go, Node and Python map it to a kind code.
/// Provenance: design point C3 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a scale that
    /// is not positive, a probability outside `[0, 1]`, or data that are not sorted).
    ///
    /// Range: not applicable. Unit: not applicable. Provenance: design point C3 of `PLAN.md`.
    InvalidInput {
        /// The name of the argument (`"x"`, `"p"`, `"loc"`, `"scale"`, `"shape"`,
        /// `"period"`, `"rate"`, `"threshold"`, `"level"`, `"data"`).
        ///
        /// Range: an argument name of the function. Unit: not applicable. Provenance: design point C3 of `PLAN.md`.
        name: &'static str,
        /// What is wrong.
        ///
        /// Range: a fixed English text. Unit: not applicable. Provenance: design point C3 of `PLAN.md`.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the
    /// mean of a distribution with `shape >= 1`, a quantile at the end of an unbounded
    /// support, a log density outside the support, or a result above the largest value of
    /// the type).
    ///
    /// Range: not applicable. Unit: not applicable. Provenance: design point C3 of `PLAN.md`.
    NoValue {
        /// Why.
        ///
        /// Range: a fixed English text. Unit: not applicable. Provenance: design point C3 of `PLAN.md`.
        reason: &'static str,
    },
    /// An iteration (a root or a maximum likelihood solve) did not meet its stop rule within
    /// its step limit.
    ///
    /// Range: not applicable. Unit: not applicable. Provenance: design point C3 of `PLAN.md`.
    NoConvergence {
        /// Which iteration.
        ///
        /// Range: a fixed English text. Unit: not applicable. Provenance: design point C3 of `PLAN.md`.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// An [`Error::InvalidInput`] with the argument name and the reason.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// An [`Error::NoValue`] with the reason.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite (an `x`, a `loc`, a `shape`, a `threshold`).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0 (a `scale`).
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks a probability: finite, at least 0 and at most 1.
pub(crate) fn check_probability<T: Float>(name: &'static str, p: T) -> Result<(), Error> {
    if p.is_finite() && p >= T::ZERO && p <= T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be finite, at least 0 and at most 1"))
    }
}

/// Checks the location, scale and shape of a distribution, in this order.
pub(crate) fn check_params<T: Float>(loc: T, scale: T, shape: T) -> Result<(), Error> {
    check_finite("loc", loc)?;
    check_positive("scale", scale)?;
    check_finite("shape", shape)
}

/// Checks a sample (name `"data"`): at least `min_len` values, each value finite.
pub(crate) fn check_data<T: Float>(data: &[T], min_len: usize) -> Result<(), Error> {
    if data.len() < min_len {
        return Err(invalid("data", "has too few values"));
    }
    if data.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("data", "every value must be finite"))
    }
}

/// Checks that a sample is sorted ascending (name `"data"`). Call it after [`check_data`].
pub(crate) fn check_sorted<T: Float>(data: &[T]) -> Result<(), Error> {
    if data.windows(2).all(|w| matches!(w, [a, b] if a <= b)) {
        Ok(())
    } else {
        Err(invalid("data", "must be sorted ascending"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_data, check_finite, check_params, check_positive, check_probability,
        check_sorted, no_value, value,
    };

    #[test]
    fn scalar_checks() {
        assert_eq!(check_finite("x", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("x", f64::NAN),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(check_positive("scale", 1e-30_f32), Ok(()));
        for bad in [0.0_f64, -1.0, f64::INFINITY, f64::NAN] {
            assert!(check_positive("scale", bad).is_err());
        }
        assert_eq!(check_probability("p", 0.0_f64), Ok(()));
        assert_eq!(check_probability("p", 1.0_f32), Ok(()));
        assert!(matches!(
            check_probability("p", 1.5_f64),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }

    #[test]
    fn parameter_checks() {
        assert_eq!(check_params(0.0_f64, 1.0, 0.0), Ok(()));
        assert!(matches!(
            check_params(f64::NAN, 0.0, 0.0),
            Err(Error::InvalidInput { name: "loc", .. })
        ));
        assert!(matches!(
            check_params(0.0_f64, 0.0, f64::NAN),
            Err(Error::InvalidInput { name: "scale", .. })
        ));
        assert!(matches!(
            check_params(0.0_f32, 1.0, f32::INFINITY),
            Err(Error::InvalidInput { name: "shape", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(matches!(no_value("r"), Error::NoValue { reason: "r" }));
    }

    #[test]
    fn data_checks() {
        assert_eq!(check_data(&[1.0_f64, 2.0, 3.0], 3), Ok(()));
        assert!(check_data(&[1.0_f64, 2.0], 3).is_err());
        assert!(check_data(&[1.0_f32, f32::NAN, 3.0], 1).is_err());
        assert_eq!(check_sorted(&[1.0_f64, 1.0, 3.0]), Ok(()));
        assert!(matches!(
            check_sorted(&[1.0_f64, 3.0, 2.0]),
            Err(Error::InvalidInput { name: "data", .. })
        ));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "scale",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input scale: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
