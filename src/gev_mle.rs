//! The maximum likelihood fit of a GEV distribution to block maxima.
//!
//! Status: planned. Row `GEV-MLE` writes this module and its test file `tests/gev_mle.rs`,
//! and sets `status: implemented` in `spec/gev_mle.yaml`. Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn gev_fit_mle<T: Float>(data: &[T]) -> Result<Params<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `gev_fit_mle`,
//! one row for each field (`variant` `<sample>/loc`, `/scale`, `/shape`).
//!
//! Inputs: `crate::error::check_data(data, 3)` (any order of the data). All values equal:
//! `NoValue`.
//!
//! Method: maximize the log-likelihood in `theta = (m, s, xi)` with `m = loc`,
//! `s = ln(scale)` by `crate::newton::newton_max` (written by the row
//! `GPD-MLE-AND-NEWTON`) with the analytic gradient and Hessian. With `z_i = (x_i - m)
//! exp(-s)`, `u_i = xi z_i`, `L_i = z_i r(u_i)`, `r = crate::special::log1p_ratio`:
//!
//! ```text
//! l(m, s, xi) = sum_i ( -s - (1 + xi) L_i - exp(-L_i) )   (outside the support: no value)
//! ```
//!
//! The derivatives of `L_i` need `r'` and `r''`: for `|u| < 1/8` use their series as the
//! GPD row does. Start: `crate::pwm_fit::gev_fit_pwm` on a sorted copy is not possible
//! without allocation, so: when the data are sorted ascending, start at the PWM fit with its
//! shape clamped to `[-0.4, 0.4]`; else at the Gumbel moments `scale0 = sqrt(6 var) / pi`,
//! `loc0 = mean - EULER scale0`, `xi0 = 0.1`; a start outside the support moves `xi0` to 0.
//! Stop weights: `[scale0 / max(1, |m0|), 1, 1]` (the location in units of the scale). The
//! data sets `gev_c` (shape near 0), `gev_b` (`xi < 0`) and `gev_far` (location 1e4, scale
//! 0.5) are the hard cases.
