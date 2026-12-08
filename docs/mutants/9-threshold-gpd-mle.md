Mutants not caught before this row: 18; killed by this row: 1; listed as equivalent: 17.

# Mutants: threshold, gpd_mle, solve, gev, gev_mle, newton

## Killed

`src/gev_mle.rs` `gev_fit_mle`, the third `||` of the final check (`scale <= T::ZERO || !shape.is_finite()`)
to `&&`. The retry fit works in units of the starting scale, so for `f32` data near the smallest
subnormal `scale.ln() + b` can give a scale that rounds to 0. The real code returns `NoValue`; the
changed code returns parameters with scale 0. Test: `tests/mutants_9_threshold_gpd_mle.rs`.
Earlier lists (rows 5, 7 and 8) call this mutant equivalent, which is not correct.

## Equivalent

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `src/gev.rs` `gev_cdf`, `None if shape > T::ZERO` | `>` to `>=` | `log_term` gives `None` only when `shape * z <= -1`, which a zero shape cannot give for a finite `z`. |
| `src/gev.rs` `gev_sf`, `None if shape > T::ZERO` | `>` to `>=` | `log_term` gives `None` only when `shape * z <= -1`, which a zero shape cannot give for a finite `z`. |
| `src/gev_mle.rs` `evaluate_values`, `!u.is_finite() \|\| T::ONE + u <= T::ZERO` | `\|\|` to `&&` | Each `u` that only the real guard rejects gives a nonfinite likelihood term through `log1p_ratio`, so the final `value.is_finite().then_some(..)` also gives `None`. |
| `src/gpd_mle.rs` `gpd_fit_mle`, `!u.is_finite() \|\| T::ONE + u <= T::ZERO` | `\|\|` to `&&` | Each `u` that only the real guard rejects gives a nonfinite `a * v * r`, so the final `value.is_finite().then_some(..)` also gives `None`. |
| `src/gpd_mle.rs` `gpd_fit_mle`, `scale <= T::ZERO \|\| !shape.is_finite()` | `\|\|` to `&&` | The one fit path returns a point that the evaluator accepted, so `shape` and `exp(-s)` are finite, and then `exp(s)` is above 0 in `f32` and `f64`. |
| `src/gpd_mle.rs` `gpd_profile_log_likelihood`, `!scale.is_finite() \|\| scale <= T::ZERO` | `\|\|` to `&&` | `eval(&point)` runs first and calls `gpd_log_likelihood`, which rejects a scale that is not finite and positive. |
| `src/gpd_mle.rs` `gpd_shape_profile_interval`, `boundary < fit.shape` | `<` to `<=` | The check before it returns an error when `fit.shape <= -0.99` or `fit.shape >= 3`, so `boundary` never equals `fit.shape`. |
| `src/newton.rs` `direction`, `.skip(i + 1)` | `+` to `*` | The one added term is the finite pivot times `d[i]`, which is still `+0`, and adding a signed zero to the `+0` start gives `+0`. |
| `src/solve.rs` `solve_monotone`, `let mut older = hi - lo` | `-` to `+` | `candidate` reads `older` only when `step >= 2`, and by then the loop has overwritten the start value. |
| `src/solve.rs` `solve_monotone`, `let mut older = hi - lo` | `-` to `/` | `candidate` reads `older` only when `step >= 2`, and by then the loop has overwritten the start value. |
| `src/solve.rs` `solve_monotone`, `let mut past = hi - lo` | `-` to `+` | The start value of `past` goes to `older` after step 0 and is replaced after step 1, before the first read at step 2. |
| `src/solve.rs` `solve_monotone`, `let mut past = hi - lo` | `-` to `/` | The start value of `past` goes to `older` after step 0 and is replaced after step 1, before the first read at step 2. |
| `src/threshold.rs` `intervals_extremal_index`, `sum = sum + gap` | `+` to `-` | `sum` is used only as `(sum / count) * (sum / denominator)`, where a change of its sign cancels exactly. |
| `src/threshold.rs` `intervals_extremal_index`, `squares + gap * gap` | `*` to `+` | `squares` is used only when each gap is 1 or 2, where the real and the changed estimate are both at least 1 and `min(T::ONE)` gives 1. |
| `src/threshold.rs` `intervals_extremal_index`, `squares + gap * gap` | `*` to `/` | `squares` is used only when each gap is 1 or 2, where the real and the changed estimate are both at least 1 and `min(T::ONE)` gives 1. |
| `src/threshold.rs` `intervals_extremal_index`, `shifted + (gap - T::ONE)` | `+` to `-` | `shifted` is used only as `(shifted / count) * (shifted / products)`, where a change of its sign cancels exactly. |
| `src/threshold.rs` `intervals_extremal_index`, `count == T::ZERO \|\| denominator == T::ZERO` | `\|\|` to `&&` | The denominator is 0 exactly when `count` is 0, because each gap adds to `squares` and a gap of 3 or more adds to `products`. |

## How this was checked

`cargo mutants` 27.1.0 is installed, but the session had no approval to run it, so the command of
the row was not run. The 17 equivalent mutants were applied by hand in two batches (the `+` and the
`/` forms), and `cargo test --offline --no-fail-fast` passed for both. The killed mutant was applied
alone, and the new test failed.

## Seen in the real code (not changed here)

`src/gev_mle.rs` `gev_fit_mle`: only the retry path rejects `shape <= -1`. The first Newton path can
return such a fit; for the `f32` data `[0.00018209801, 0.000660674, 0.00066860305]` it returned
shape -4.6 and scale 2.1e-22, where the likelihood has no maximum.
