//! The L-moments of the GEV and GPD distributions.
//!
//! Status: planned. Row `DISTRIBUTION-L-MOMENTS` writes this module and its test file
//! `tests/lmoments.rs`, and sets `status: implemented` in `spec/lmoments.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn gev_l_moments<T: Float>(loc: T, scale: T, shape: T) -> Result<LMoments<T>, Error>
//! pub fn gpd_l_moments<T: Float>(loc: T, scale: T, shape: T) -> Result<LMoments<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, one row for each field (`variant` `l1`, `l2`, `l3`, `t3` of `crate::LMoments`).
//!
//! Inputs: `crate::error::check_params(loc, scale, shape)`; `shape >= 1` gives `NoValue`
//! (the mean is infinite). With the shape `xi` of Coles and `a(c) = ln(c) * exprel(xi ln c)`
//! (`= (c^xi - 1) / xi`, `exprel` of `crate::special`):
//!
//! ```text
//! GEV:  l1 = loc + scale * crate::moments::gamma_mean_term(xi)     (the mean)
//!       l2 = scale * exp(crate::special::ln_gamma_1p(-xi)) * a(2)   (= scale Gamma(1 - xi) (2^xi - 1) / xi)
//!       t3 = 2 a(3) / a(2) - 3,  l3 = t3 * l2
//! GPD:  l1 = loc + scale / (1 - xi),  l2 = scale / ((1 - xi)(2 - xi)),
//!       t3 = (1 + xi) / (3 - xi),  l3 = t3 * l2
//! ```
//!
//! Each field goes through `crate::error::value`. At `xi = 0` the GEV values are the Gumbel
//! values (`l2 = scale ln 2`, `t3 = 2 ln 3 / ln 2 - 3`); the textbook form
//! `(1 - 2^-k) Gamma(1 + k) / k` (Hosking's `k = -xi`) loses its digits at `|xi| = 1e-8`:
//! the fixture rows reject it.
