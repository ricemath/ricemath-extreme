//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! A [`Measured`] number is a value and a standard deviation. A `_u` function takes one
//! `Measured` for each real input and returns an [`Uncertain`] result. The plain functions do not
//! use these types. The model is the first-order propagation
//! `var = sum_ij g_i g_j u_i u_j r_ij` (g: partial derivatives, u: standard deviations,
//! r: correlation matrix, identity when none is given).

use crate::error::Error;
use crate::float::Float;
use core::fmt;

/// A value with a standard deviation (`std_dev` = 0 is an exact input).
///
/// Range: `std_dev` finite and at least 0; the value is checked by the function that receives it.
/// Unit: `std_dev` has the unit of the value (a difference for a temperature).
/// Errors: [`Measured::new`] gives [`UncertainError::BadStdDev`].
/// Provenance: first-order propagation of uncertainty (design of the owner, 2026-12-22).
///
/// # Examples
/// ```
/// use ricemath_extreme::uncertain::Measured;
/// let m = Measured::new(2.0_f64, 0.1).unwrap();
/// assert_eq!(m.value(), 2.0);
/// assert!(Measured::new(2.0_f64, -1.0).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. `std_dev` must be finite and not negative.
    ///
    /// # Usage
    ///
    /// Pair a value with its standard deviation; `value` is not checked here.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] with an empty input name.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_extreme::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// assert!(Measured::new(1.0_f64, -0.1).is_err());
    /// ```
    ///
    /// # References
    /// - No outside source: kind definition.
    /// - Method: `docs/methods/uncertain.md#Measured-new`
    /// <!-- end references -->
    /// # See also
    ///
    /// [`Measured::exact`] makes a number with `std_dev` 0.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (`std_dev` 0).
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_extreme::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # References
    /// - No outside source: kind definition.
    /// - Method: `docs/methods/uncertain.md#Measured-exact`
    /// <!-- end references -->
    /// # See also
    ///
    /// [`Measured::new`] checks a `std_dev`.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Read the stored value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_extreme::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # References
    /// - No outside source: kind definition.
    /// - Method: `docs/methods/uncertain.md#Measured-accessors`
    /// <!-- end references -->
    /// # See also
    ///
    /// [`Measured::std_dev`] reads the spread.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the stored standard deviation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_extreme::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # References
    /// - No outside source: kind definition.
    /// - Method: `docs/methods/uncertain.md#Measured-accessors`
    /// <!-- end references -->
    /// # See also
    ///
    /// [`Measured::value`] reads the value.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// Nominal +/- 2 standard deviations of an input leaves its range, or a seam is near.
    NearLimit,
}

/// A warning that names an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with its standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value (the bits of the plain result).
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, or none.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with its reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
