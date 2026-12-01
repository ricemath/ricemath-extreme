//! The generalized Pareto distribution (GPD): density, log density, distribution function,
//! survival function and quantile.
//!
//! Status: planned. Row `GPD-DISTRIBUTION` writes this module and its test file
//! `tests/gpd.rs`, and sets `status: implemented` in `spec/gpd.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn gpd_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_ln_pdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_cdf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_sf<T: Float>(x: T, loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_quantile<T: Float>(p: T, loc: T, scale: T, shape: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in this order: `x` (`crate::error::check_finite("x", x)`) or `p`
//! (`crate::error::check_probability("p", p)`), then `crate::error::check_params(loc, scale,
//! shape)`. `loc` is the threshold `u`; the shape `xi` is the one of Coles (scipy's
//! `genpareto` has `c = xi`).
//!
//! Method (design point C5 of `PLAN.md`; copy the structure of `src/gev.rs`):
//!
//! ```text
//! z = (x - loc) / scale         (not finite: crate::error::no_value)
//! z < 0:                        below the support: pdf 0, cdf 0, sf 1, ln_pdf NoValue
//! u = xi z;  u <= -1:           above the upper end (xi < 0): pdf 0, cdf 1, sf 0, ln_pdf NoValue
//! L = z * crate::special::log1p_ratio(u)      (= ln(1 + xi z) / xi; L = z at xi = 0)
//! pdf = exp(-(1 + xi) L) / scale
//! ln_pdf = -ln(scale) - (1 + xi) L
//! cdf = -exp_m1(-L)             sf = exp(-L)
//! quantile: p = 1: xi < 0: loc - scale / xi, else NoValue;
//!           else y = -ln_1p(-p),  w = y * crate::special::exprel(xi * y),  loc + scale * w
//! ```
//!
//! At `z = 0` the density is `1 / scale` and `cdf = 0`. Each result goes through
//! `crate::error::value`. The textbook forms `1 - (1 + xi z)^(-1/xi)` and
//! `((1 - p)^(-xi) - 1) / xi` lose their digits for a small `xi` and a small `z`: the fixture
//! rows at `shape = 1e-12` and `x = loc + 1e-8 scale` reject them.
