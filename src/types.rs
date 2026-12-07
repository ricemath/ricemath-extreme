//! The result types: the parameters of a fitted distribution and a set of L-moments.
//!
//! Design point C4 (`PLAN.md`).

/// The location, scale and shape of a GEV or GPD distribution (a fit result).
///
/// `shape` is `xi` of Coles: the GEV distribution function is
/// `exp(-(1 + xi z)^(-1/xi))` and the GPD distribution function is `1 - (1 + xi z)^(-1/xi)`,
/// with `z = (x - loc) / scale`. For a GPD fit, `loc` is the threshold that the caller gave.
///
/// Range: every field is finite; `scale > 0`. Unit: `loc` and `scale` in the unit U of the
/// data, `shape` dimensionless. Errors: a function that returns it reports invalid data or a
/// failed solve as [`crate::Error`]; a returned value is always finite.
/// Provenance: design point C4 of `PLAN.md`; formulas in the specs under `spec/`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params<T> {
    /// The location (GEV `mu`; GPD: the threshold `u`).
    ///
    /// Range: finite. Unit: U (the data unit). Provenance: GEV and GPD definitions, `spec/gev.yaml`, `spec/gpd.yaml`.
    pub loc: T,
    /// The scale `sigma`, greater than 0.
    ///
    /// Range: finite and greater than 0. Unit: U (the data unit). Provenance: GEV and GPD definitions, `spec/gev.yaml`, `spec/gpd.yaml`.
    pub scale: T,
    /// The shape `xi` (Coles; scipy's `genextreme` uses `c = -xi`, `genpareto` `c = xi`).
    ///
    /// Range: finite. Unit: dimensionless. Provenance: GEV and GPD definitions, `spec/gev.yaml`, `spec/gpd.yaml`; `PROVENANCE.md` (shape convention).
    pub shape: T,
}

/// The first three L-moments of a sample or of a distribution, and the L-skewness.
///
/// Range: every field is finite; `l2 > 0`; `-1 < t3 < 1`. Unit: `l1`, `l2`, `l3` in the data
/// unit U, `t3` dimensionless. Errors: a function that returns it reports invalid input or no
/// finite value as [`crate::Error`]. Provenance: design point C4 of `PLAN.md`; L-moment
/// definitions in `spec/sample.yaml` and `spec/lmoments.yaml`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LMoments<T> {
    /// `lambda_1`, the mean.
    ///
    /// Range: finite. Unit: U (the data unit). Provenance: L-moment definition, `spec/lmoments.yaml`.
    pub l1: T,
    /// `lambda_2`, the L-scale (greater than 0).
    ///
    /// Range: finite and greater than 0. Unit: U (the data unit). Provenance: L-moment definition, `spec/lmoments.yaml`.
    pub l2: T,
    /// `lambda_3`.
    ///
    /// Range: finite. Unit: U (the data unit). Provenance: L-moment definition, `spec/lmoments.yaml`.
    pub l3: T,
    /// `tau_3 = lambda_3 / lambda_2`, the L-skewness.
    ///
    /// Range: greater than -1 and less than 1. Unit: dimensionless. Provenance: L-moment definition, `spec/lmoments.yaml`.
    pub t3: T,
}
