12 mutants not caught before this row, 0 killed by this row, 12 listed as equivalent (each line below).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/gev.rs `gev_cdf`, `None if shape > 0` | `>` to `>=` | `None` needs `shape * z <= -1`; with `shape == 0` (or -0) `shape * z` is zero for finite `z`, so that arm never runs at `shape == 0`. |
| src/gev.rs `gev_sf`, `None if shape > 0` | `>` to `>=` | Same fact: `log_term` returns `None` only if `shape * z <= -1`, impossible at `shape == 0`. |
| src/gev_mle.rs `evaluate_values`, `!u.is_finite() \|\| 1 + u <= 0` | `\|\|` to `&&` | For a nonfinite `u`, `ln_1p(u) / u` is NaN or `u` is NaN, so `value` is NaN and the final `value.is_finite()` returns `None` as before; `u` finite with `1 + u <= 0` is still caught by the same final check (it gives `ln` of a non-positive number or NaN). |
| src/gpd_mle.rs `gpd_fit_mle`, first `\|\|` of the eval guard | `\|\|` to `&&` | Same fact as the line above: a nonfinite `u` makes `r` NaN, and `value.is_finite()` rejects it. |
| src/gpd_mle.rs `gpd_fit_mle`, `scale <= 0 \|\| !shape.is_finite()` | `\|\|` to `&&` | `newton_max` returns only points where `eval` gave a finite value, so `scale = exp(s)` is positive and `shape` is finite there; the second operand and the third are never true. |
| src/gpd_mle.rs `gpd_profile_log_likelihood`, `!scale.is_finite() \|\| scale <= 0` | `\|\|` to `&&` | The line before it calls `eval(&point)`, which gives `None` (an error) for a scale of 0 or infinity; the guard is never reached with those values. |
| src/gpd_mle.rs `gpd_shape_profile_interval`, `boundary < fit.shape` | `<` to `<=` | The guard just above returns an error if `fit.shape <= -0.99` or `>= 3.0`, so `boundary == fit.shape` never happens. |
| src/newton.rs `direction`, `.skip(i + 1)` | `+` to `*` | `skip(i * 1)` is `skip(i)`; it adds the term `row[i] * d[i]`, and `d[i]` is still zero at that point of the back substitution while `row[i]` is a finite pivot, so the sum is unchanged. |
| src/solve.rs `solve_monotone`, `older = hi - lo`, `-` to `+` | `-` to `+` | `older` is read only when `step >= 2`; by then it was overwritten twice (`older = past` at the end of steps 0 and 1), so the initial value is never read. |
| src/solve.rs `solve_monotone`, `older = hi - lo`, `-` to `/` | `-` to `/` | Same fact: the initial `older` is never read. |
| src/solve.rs `solve_monotone`, `past = hi - lo`, `-` to `+` | `-` to `+` | `past` is copied to `older` at the end of step 0, and `older` is then replaced at the end of step 1 before the first read at step 2; the initial `past` is never read. |
| src/solve.rs `solve_monotone`, `past = hi - lo`, `-` to `/` | `-` to `/` | Same fact: the initial `past` is never read. |
