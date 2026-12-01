//! The result types: the parameters of a fitted distribution and a set of L-moments.
//!
//! Design point C4 (`PLAN.md`).

/// The location, scale and shape of a GEV or GPD distribution (a fit result).
///
/// `shape` is `xi` of Coles: the GEV distribution function is
/// `exp(-(1 + xi z)^(-1/xi))` and the GPD distribution function is `1 - (1 + xi z)^(-1/xi)`,
/// with `z = (x - loc) / scale`. For a GPD fit, `loc` is the threshold that the caller gave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params<T> {
    /// The location (GEV `mu`; GPD: the threshold `u`).
    pub loc: T,
    /// The scale `sigma`, greater than 0.
    pub scale: T,
    /// The shape `xi` (Coles; scipy's `genextreme` uses `c = -xi`, `genpareto` `c = xi`).
    pub shape: T,
}

/// The first three L-moments of a sample or of a distribution, and the L-skewness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LMoments<T> {
    /// `lambda_1`, the mean.
    pub l1: T,
    /// `lambda_2`, the L-scale (greater than 0).
    pub l2: T,
    /// `lambda_3`.
    pub l3: T,
    /// `tau_3 = lambda_3 / lambda_2`, the L-skewness.
    pub t3: T,
}
