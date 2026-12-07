Not caught before this row: 18; killed by this row: 0; listed as equivalent: 18 (by code reading; cargo-mutants was not re-run, see the end).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/gev.rs gev_cdf, `shape > ZERO` | `>` to `>=` | `log_term` returns `None` only when `shape * z <= -1`, which is impossible for `shape == 0`, so the arm never sees a zero shape. |
| src/gev.rs gev_sf, `shape > ZERO` | `>` to `>=` | Same reason: the `None` arm is unreachable for `shape == 0`. |
| src/gev_mle.rs evaluate_values, `!u.is_finite() \|\| 1 + u <= 0` | `\|\|` to `&&` | A nonfinite `u` (+inf or NaN) makes the likelihood or a derivative nonfinite, and the optimizer rejects a nonfinite value; `-inf` is caught by the second test as well. |
| src/gev_mle.rs gev_fit_mle, `scale <= ZERO \|\| !shape.is_finite()` | `\|\|` to `&&` | The optimizer accepts only finite likelihood values, so the shape is finite whenever `scale <= 0` could occur; the error arm is a guard. |
| src/gpd_mle.rs gpd_fit_mle, `!u.is_finite() \|\| 1 + u <= 0` | `\|\|` to `&&` | A nonfinite `u` makes `value` nonfinite, and the closure ends with `value.is_finite().then_some(..)`. |
| src/gpd_mle.rs gpd_fit_mle, `scale <= ZERO \|\| !shape.is_finite()` | `\|\|` to `&&` | The accepted shape is always finite, so the result of the second operand is false in every reachable case. |
| src/gpd_mle.rs gpd_profile_log_likelihood, `!scale.is_finite() \|\| scale <= ZERO` | `\|\|` to `&&` | `eval(&point)` runs first and fails for a nonfinite or zero scale, so the check is never the first to fail. |
| src/gpd_mle.rs gpd_shape_profile_interval, `boundary < fit.shape` | `<` to `<=` | The check before it returns an error when the shape is `<= -0.99` or `>= 3`, so `boundary` never equals `fit.shape`. |
| src/newton.rs direction, `.skip(i + 1)` | `+` to `*` | `skip(i)` adds the term `row[i] * d[i]`, and `d[i]` is still zero at that step, so the sum is the same. |
| src/solve.rs solve_monotone, `older = hi - lo` (both mutants) | `-` to `+`, `-` to `/` | `older` is read only when `step >= 2`, and by then it holds a width from the loop. |
| src/solve.rs solve_monotone, `past = hi - lo` (both mutants) | `-` to `+`, `-` to `/` | The start value of `past` moves to `older` after step 0 and is replaced before step 2, the first step that reads it. |
| src/threshold.rs intervals_extremal_index, `sum = sum + gap` | `+` to `-` | The sum is used only as `(sum / count) * (sum / denominator)`, which does not change when the sign of `sum` flips. |
| src/threshold.rs intervals_extremal_index, `gap * gap` (both mutants) | `*` to `+`, `*` to `/` | In the small-gap case the estimate is at least 1 for every gap of at least 1, also with the mutated sum, so `min(ONE)` returns 1; in the other case `squares` is not used. |
| src/threshold.rs intervals_extremal_index, `shifted + (gap - 1)` | `+` to `-` | `shifted` is used only in the same sign-free product as `sum`. |
| src/threshold.rs intervals_extremal_index, `count == ZERO \|\| denominator == ZERO` | `\|\|` to `&&` | `denominator` is zero exactly when `count` is zero: with a gap of 3 or more, `products` is positive, and `squares` is positive for every counted gap. |

The row adds `tests/mutants_5_threshold_gpd_mle.rs` with boundary tests of the same functions. cargo-mutants 27.1.0 is on the machine, but the run was not allowed in this session, so the list above rests on code reading and must be checked with the command of the row.
