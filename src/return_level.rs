//! Return levels of the GEV distribution (block maxima) and of the GPD distribution
//! (exceedances over a threshold).
//!
//! Status: planned. Row `RETURN-LEVELS` writes this module and its test file
//! `tests/return_level.rs`, and sets `status: implemented` in `spec/return_level.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn gev_return_level<T: Float>(period: T, loc: T, scale: T, shape: T) -> Result<T, Error>
//! pub fn gpd_return_level<T: Float>(period: T, rate: T, threshold: T, scale: T, shape: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `gev_return_level`: the level that a block maximum passes with the probability
//! `1 / period` (the quantile at `1 - 1 / period`, without the rounding of `1 - 1 / period`).
//! Inputs, in this order: `period` finite and greater than 1 (else `InvalidInput "period"`),
//! then `crate::error::check_params(loc, scale, shape)`. Method:
//!
//! ```text
//! y = -ln_1p(-1 / period),  ly = ln(y),  level = loc + scale * (-ly * exprel(-xi * ly))
//! ```
//!
//! `gpd_return_level`: the level that one of `period` observations passes on average, for a
//! GPD of the exceedances over `threshold` with the rate of exceedance `rate` (the
//! probability that one observation is above the threshold; Coles calls the level the
//! m-observation return level). Inputs, in this order: `period` finite and greater than 0,
//! `rate` finite with `0 < rate <= 1`, `threshold` finite, `scale` finite and greater than
//! 0, `shape` finite (`InvalidInput` with the argument name). Method:
//!
//! ```text
//! m = period * rate;  m < 1: NoValue (the level is below the threshold)
//! lm = ln(m),  level = threshold + scale * (lm * exprel(xi * lm))     (= (m^xi - 1) / xi)
//! ```
//!
//! `exprel` is `crate::special::exprel`; each result goes through `crate::error::value`. The
//! textbook form `(m^xi - 1) / xi` loses its digits at `shape = 1e-12`: the fixture rows
//! reject it.
