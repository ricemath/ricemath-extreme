//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! The types are shared by the ricemath libraries: they are those of `ricemath-core`
//! (`num_core::measured`), re-exported here.
//!
//! A [`Measured`] number is a value and a standard deviation. A `_u` function takes one
//! `Measured` for each real input and returns an [`Uncertain`] result. The plain functions do not
//! use these types. The model is the first-order propagation
//! `var = sum_ij g_i g_j u_i u_j r_ij` (g: partial derivatives, u: standard deviations,
//! r: correlation matrix, identity when none is given).

use crate::error::Error;
use core::fmt;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or empty.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// The reason.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        use num_core::measured::UncertainError as Core;
        match e {
            Core::BadStdDev { input } => Self::BadStdDev { input },
            Core::BadCorrelation { reason } => Self::BadCorrelation { reason },
            Core::Unavailable(u) => Self::Unavailable(u),
            // The shared enum is non_exhaustive; a later variant is a bad standard deviation here.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative of the output for each input, also of an exact input.
    pub gradient: [T; N],
}

/// Reads entry `(i, j)` of a square matrix; the callers keep both indices below `N`.
fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// Writes entry `(i, j)` of a square matrix; the callers keep both indices below `N`.
fn put<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(x) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *x = v;
    }
}

/// True when `a` and `b` are equal numbers (false for NaN, as `==`).
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.0
        || (a.is_infinite() && a.is_sign_positive() == b.is_sign_positive() && b.is_infinite())
}

/// Checks a correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if !same(at(r, i, i), 1.0) {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            let (a, b) = (at(r, i, j), at(r, j, i));
            if !same(a, b) || !a.is_finite() || a.abs() > 1.0 {
                return bad("is not symmetric or has an entry outside -1 to 1");
            }
        }
    }
    // Cholesky with a tolerance: a zero pivot needs a zero column below it.
    let mut l = [[0.0_f64; N]; N];
    let tol = 1e-12;
    for j in 0..N {
        let mut d = at(r, j, j);
        for k in 0..j {
            d -= at(&l, j, k) * at(&l, j, k);
        }
        if d < -tol {
            return bad("is not positive semidefinite");
        }
        let has_pivot = d > tol;
        let piv = if has_pivot { libm::sqrt(d) } else { 0.0 };
        put(&mut l, j, j, piv);
        for i in (j + 1)..N {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if has_pivot {
                put(&mut l, i, j, s / piv);
            } else if s.abs() > 1e-9 {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}
