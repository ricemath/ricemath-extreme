//! The log-likelihood of a sample under a GEV or a GPD distribution.
//!
//! Status: planned. Row `LOG-LIKELIHOOD` writes this module and its test file
//! `tests/likelihood.rs`, and sets `status: implemented` in `spec/likelihood.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn gev_log_likelihood<T: Float>(data: &[T], loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_log_likelihood<T: Float>(data: &[T], threshold: T, scale: T, shape: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`variant` is the sample; `a1 .. a3` are the parameters).
//!
//! Inputs, in this order: `crate::error::check_data(data, 1)` (any order of the data), then
//! the parameters: GEV `crate::error::check_params(loc, scale, shape)`; GPD `threshold`
//! finite (`InvalidInput "threshold"`), `scale` finite and greater than 0, `shape` finite.
//!
//! Method: the sum over the data of the log density, with `L_i` of `src/gev.rs` (GEV) or of
//! the GPD (`z_i = (x_i - threshold) / scale`, `L_i = z_i log1p_ratio(xi z_i)`):
//!
//! ```text
//! GEV: sum_i ( -ln(scale) - (1 + xi) L_i - exp(-L_i) )
//! GPD: sum_i ( -ln(scale) - (1 + xi) L_i )
//! ```
//!
//! An observation outside the support (GEV `1 + xi z_i <= 0`; GPD `z_i < 0` or
//! `1 + xi z_i <= 0`) gives `NoValue` (the likelihood is 0). Sum in the order of the data;
//! the result goes through `crate::error::value`. The bound of each row is
//! `256 eps scale`, and the scale holds the sum of the magnitudes of the terms (PLAN.md C9).
