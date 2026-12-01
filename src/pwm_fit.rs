//! Fits of the GEV and GPD distributions by probability-weighted moments (PWM, the
//! L-moment method).
//!
//! Status: planned. Row `PWM-FITS` writes this module, the private solver of `src/solve.rs`
//! and the test file `tests/pwm_fit.rs`, and sets `status: implemented` in
//! `spec/pwm_fit.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn gev_fit_pwm<T: Float>(data: &[T]) -> Result<Params<T>, Error>
//! pub fn gpd_fit_pwm<T: Float>(data: &[T], threshold: T) -> Result<Params<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, one row for each field (`variant` `<sample>/loc`, `/scale`, `/shape`; the data of
//! a sample are in `tests/fixtures/samples.tsv`; `a1` is the threshold of `gpd_fit_pwm`).
//!
//! `gev_fit_pwm`: `crate::error::check_data(data, 3)`, `crate::error::check_sorted(data)`;
//! `[l1, l2, l3] = crate::sample::l_sums(data)`; `l2 <= 0`: `NoValue`; `t3 = l3 / l2`. The
//! shape is the root `xi` of `tau3(xi) = t3` with `tau3(xi) = 2 a(3) / a(2) - 3`,
//! `a(c) = ln(c) exprel(xi ln c)` (rising in `xi`), on the bracket `[-20, 0.999]` by
//! `crate::solve::solve_monotone`; no root in the bracket: `NoValue`. Then
//! `scale = l2 / (exp(ln_gamma_1p(-xi)) a(2))` and
//! `loc = l1 - scale * crate::moments::gamma_mean_term(xi)`. The shape-near-0 data set
//! `gev_c` (PWM shape about 6e-9) rejects the textbook forms with a division by `xi`.
//!
//! `gpd_fit_pwm`: `threshold` finite (`InvalidInput "threshold"`), then `check_data(data, 3)`,
//! `check_sorted(data)`, and every value at least `threshold` (`InvalidInput "data"`). With
//! the exceedances `y_i = x_i - threshold`: `l1 = sum w1_i y_i`, `l2 = sum w2_i y_i`
//! (`crate::sample::pwm_weights`); `l2 <= 0`: `NoValue`; `shape = 2 - l1 / l2`;
//! `shape >= 1`: `NoValue`; `scale = l1 (1 - shape)`; `loc = threshold`.
//!
//! The private solver (write it in `src/solve.rs`; the module is declared in `src/lib.rs`):
//!
//! ```text
//! pub(crate) fn solve_monotone<T: Float, F: Fn(T) -> T>(f: F, lo: T, hi: T, target: T) -> Result<T, Error>
//! ```
//!
//! `f` is monotonic on `[lo, hi]`. The target must lie between `f(lo)` and `f(hi)` (ends
//! included), else `NoValue`. An end with `f = target` is the result. Then at most 200 steps
//! of the Illinois rule (false position; the weight of an end is halved when the same end
//! moved two times in a row), with a bisection step when the Illinois point is not strictly
//! inside the bracket or the bracket is wider than half of its width two steps before. Stop
//! when `f(x) = target`, or when `hi - lo <= 2 EPSILON max(|lo|, |hi|, 1e-300)`; the result is
//! the end whose value is nearer to the target. After 200 steps: `NoConvergence`. No
//! allocation.
