Mutants not caught before this row: 18; killed by this row: 0; listed as equivalent: 18.

# Equivalent mutants: threshold, gpd_mle, solve, gev, gev_mle, newton

The mutation run did not run in this session, so these are the 18 MISSED lines of the
mutation run on the base commit. Each line was checked by reading the code at the location.
`tests/mutants_8_threshold_gpd_mle.rs` holds tests for the boundary facts that the reasons
below use, where the public API can show them.

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| `src/gev.rs` `gev_cdf`, `None if shape > T::ZERO` | `>` to `>=` | `log_term` gives `None` only when `shape * z <= -1`, and with `shape` equal to 0 or -0 the product is a signed zero, so the `None` arm is never reached when `shape == 0`. |
| `src/gev.rs` `gev_sf`, `None if shape > T::ZERO` | `>` to `>=` | The same `log_term` fact: `None` is not possible with `shape == 0`, so `>` and `>=` choose the same arm. |
| `src/gev_mle.rs` `evaluate_values`, `!u.is_finite() \|\| T::ONE + u <= T::ZERO` | `\|\|` to `&&` | Every input that only the real guard rejects (`u <= -1`, `u = +inf` or `u = NaN`) makes `log1p_ratio(u)` NaN or infinite, so `value` is not finite and the final `value.is_finite().then_some(..)` also gives `None`. |
| `src/gev_mle.rs` `gev_fit_mle`, `scale <= T::ZERO \|\| !shape.is_finite()` | `\|\|` to `&&` | The mutant differs only if `s.exp()` underflows to 0 with a finite shape. Both fit paths return an `s` where `evaluate` accepted `exp(-s)` as finite (the second path also adds the log of a checked positive start scale), and this row found no input that gets past those checks and still underflows. |
| `src/gpd_mle.rs` `gpd_fit_mle` eval, `!u.is_finite() \|\| T::ONE + u <= T::ZERO` | `\|\|` to `&&` | Each `u` that only the real guard rejects makes `r = log1p_ratio(u)` NaN or infinite, and `value - s - a * v * r` is then not finite, so `value.is_finite().then_some(..)` gives `None`. |
| `src/gpd_mle.rs` `gpd_fit_mle`, `scale <= T::ZERO \|\| !shape.is_finite()` | `\|\|` to `&&` | `newton_max` returns an `s` where the evaluator accepted it, so `exp(-s)` is finite (otherwise `v` is infinite and `u` is not finite), and then `exp(s) > 0`. |
| `src/gpd_mle.rs` `gpd_profile_log_likelihood`, `!scale.is_finite() \|\| scale <= T::ZERO` | `\|\|` to `&&` | `eval(&point)` succeeds first, and it calls `gpd_log_likelihood`, which rejects a `scale` that is not finite and greater than 0. So the real check is never true, and the mutant check (always false) agrees. |
| `src/gpd_mle.rs` `gpd_shape_profile_interval`, `if boundary < fit.shape` | `<` to `<=` | The check just before it returns an error when `fit.shape <= -0.99` or `fit.shape >= 3`, so `boundary == fit.shape` cannot occur. |
| `src/newton.rs` `direction`, `.skip(i + 1)` | `+` to `*` | `skip(i)` adds the product of the diagonal with `d[i]`, which is still 0 in the copy of `d`. The diagonal is the finite, nonzero pivot that the elimination checked, so the extra term is a zero, and `+0 + (±0)` is `+0`. |
| `src/solve.rs` `solve_monotone`, `let mut older = hi - lo` | `-` to `+` | `candidate` reads `older` only when `step >= 2`. By step 2, `older` has been set to the bracket width of step 0, so the start value is never read. |
| `src/solve.rs` `solve_monotone`, `let mut older = hi - lo` | `-` to `/` | Same reason: the start value of `older` is overwritten before `step >= 2` lets `candidate` read it. |
| `src/solve.rs` `solve_monotone`, `let mut past = hi - lo` | `-` to `+` | The start value of `past` becomes `older` at step 1 and is overwritten at the end of step 1, before `step >= 2` lets `candidate` read it. |
| `src/solve.rs` `solve_monotone`, `let mut past = hi - lo` | `-` to `/` | Same reason as the line above: this start value is not read at step 2 or later. |
| `src/threshold.rs` `intervals_extremal_index`, `sum = sum + gap` | `+` to `-` | `sum` is used only in the small-gap estimate `2 (sum / count) (sum / denominator)`. Negating it negates both factors, which gives the same bits. |
| `src/threshold.rs` `intervals_extremal_index`, `squares + gap * gap` | `*` to `+` | `squares` is used only when every gap is 1 or 2. With the real code that estimate is `2 mu^2 / E[t^2] >= 16/9`; with `gap + gap` it is `mu >= 1`. Both are clamped to 1. |
| `src/threshold.rs` `intervals_extremal_index`, `squares + gap * gap` | `*` to `/` | With `gap / gap = 1` the small-gap estimate becomes `2 mu^2 >= 2`, which is also clamped to 1. The zero-denominator check is not affected because `squares` is still positive when `count > 0`. |
| `src/threshold.rs` `intervals_extremal_index`, `shifted + (gap - T::ONE)` | `+` to `-` | `shifted` is used only in `2 (shifted / count) (shifted / products)`. Negating it negates both factors, which gives the same bits. |
| `src/threshold.rs` `intervals_extremal_index`, `count == T::ZERO \|\| denominator == T::ZERO` | `\|\|` to `&&` | With `count == 0`, `small` stays true and `squares == 0`. With `count > 0`, `squares >= 1`, or the large-gap branch has a gap of 3 or more with `products >= 2`. So the two conditions are always equal. |
