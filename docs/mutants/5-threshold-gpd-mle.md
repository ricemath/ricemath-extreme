Not caught before this row: 18; killed by this row: 0; listed as equivalent: 18.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/gev.rs gev_cdf, `shape > ZERO` | `>` to `>=` | `log_term` returns `None` only when `shape * z <= -1`, which is impossible for `shape == 0`, so the arm never sees a zero shape. |
| src/gev.rs gev_sf, `shape > ZERO` | `>` to `>=` | Same reason: the `None` arm is unreachable for `shape == 0`. |
| src/gev_mle.rs evaluate_values, `!u.is_finite() \|\| 1 + u <= 0` | `\|\|` to `&&` | A nonfinite `u` (+inf or NaN) makes the likelihood or a derivative nonfinite, and the optimizer rejects a nonfinite value; `-inf` is caught by the second test as well. |
| src/gev_mle.rs gev_fit_mle, `scale <= ZERO \|\| !shape.is_finite()` | `\|\|` to `&&` | A nonfinite shape makes `u` nonfinite and is rejected by `evaluate_values`; a zero scale would require a log scale whose inverse exponential overflows, also rejected there. |
| src/gpd_mle.rs gpd_fit_mle, `!u.is_finite() \|\| 1 + u <= 0` | `\|\|` to `&&` | A nonfinite `u` makes `value` nonfinite, and the closure ends with `value.is_finite().then_some(..)`. |
| src/gpd_mle.rs gpd_fit_mle, `scale <= ZERO \|\| !shape.is_finite()` | `\|\|` to `&&` | A nonfinite shape is rejected by the likelihood evaluator, while scale underflow makes the inverse scale overflow and the likelihood nonfinite, so neither operand can be true for an accepted fit. |
| src/gpd_mle.rs gpd_profile_log_likelihood, `!scale.is_finite() \|\| scale <= ZERO` | `\|\|` to `&&` | `eval(&point)` runs first and fails for a nonfinite or zero scale, so the check is never the first to fail. |
| src/gpd_mle.rs gpd_shape_profile_interval, `boundary < fit.shape` | `<` to `<=` | The check before it returns an error when the shape is `<= -0.99` or `>= 3`, so `boundary` never equals `fit.shape`. |
| src/newton.rs direction, `.skip(i + 1)` | `+` to `*` | `skip(i)` adds the term `row[i] * d[i]`, and `d[i]` is still zero at that step, so the sum is the same. |
| src/solve.rs solve_monotone, `older = hi - lo` (both mutants) | `-` to `+`, `-` to `/` | `older` is read only when `step >= 2`, and by then it holds a width from the loop. |
| src/solve.rs solve_monotone, `past = hi - lo` (both mutants) | `-` to `+`, `-` to `/` | The start value of `past` moves to `older` after step 0 and is replaced before step 2, the first step that reads it. |
| src/threshold.rs intervals_extremal_index, `sum = sum + gap` | `+` to `-` | The sum is used only as `(sum / count) * (sum / denominator)`, which does not change when the sign of `sum` flips. |
| src/threshold.rs intervals_extremal_index, `gap * gap` (both mutants) | `*` to `+`, `*` to `/` | In the small-gap case the estimate is at least 1 for every gap of at least 1, also with the mutated sum, so `min(ONE)` returns 1; in the other case `squares` is not used. |
| src/threshold.rs intervals_extremal_index, `shifted + (gap - 1)` | `+` to `-` | `shifted` is used only in the same sign-free product as `sum`. |
| src/threshold.rs intervals_extremal_index, `count == ZERO \|\| denominator == ZERO` | `\|\|` to `&&` | `denominator` is zero exactly when `count` is zero: with a gap of 3 or more, `products` is positive, and `squares` is positive for every counted gap. |

The row retains boundary tests in `tests/mutants_5_threshold_gpd_mle.rs` and adds exact
single-precision support-endpoint and strict-exceedance checks. These exercise public
behavior without duplicating an estimator or fitting formula.

Verification uses cargo-mutants 27.1.0 offline with two jobs, as required by the repository
CPU limit. The unfiltered six-module command selected 901 mutants and passed its baseline
(50 seconds build, 41 seconds tests); that sweep was stopped to focus on the 18 requested
cases. A second run uses the same six files with `--re` selecting exactly the locations
and operators in this table. This is a targeted verification, not a completed 901-case sweep.

The targeted run completed: **18 mutants tested, 18 missed, no timeouts** (18 minutes).
All 18 remain classified as equivalent for the code facts above; none was killed by this
row. Cargo-mutants returns exit status 2 when mutants are missed. The six boundary tests
pass in standard and no_std modes (0.00 seconds total per focused run), and Clippy passes
with warnings denied.

The final `tools/gate.sh` run passed the Rust, C, Python, Go, WebAssembly, Perl,
MATLAB/Octave and Excel stages, including the previously reported Prettier check.
It stopped at the final XLL Wine harness before executing that harness because Wine
could not create `/run/user/1000/wine/server-fc02-1410124c` on the read-only filesystem.
Setting `XDG_RUNTIME_DIR` to a writable build directory did not change that failure;
the gate therefore did not reach `GATE GREEN` in this environment.
