Not caught before this row: 18; killed by this row: 0; listed as equivalent: 18.

cargo-mutants 27.1.0 was on the machine, but the session could not get approval to run it, so the
command of the row was not run. Each location below was read in the code at the head of the row, and
some mutants were applied by hand (listed at the end). The tests in
`tests/mutants_7_threshold_gpd_mle.rs` check the code facts named in this table through the public API.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/gev.rs gev_cdf, `None if shape > T::ZERO` | `>` to `>=` | `log_term` returns `None` only when `shape * z <= -1`, and for `shape == ±0` the product is `±0`, so the guard never sees a zero shape. |
| src/gev.rs gev_sf, `None if shape > T::ZERO` | `>` to `>=` | Same fact as for `gev_cdf`: the `None` arm is unreachable for a zero shape. |
| src/gev_mle.rs evaluate_values, `!u.is_finite() \|\| T::ONE + u <= T::ZERO` | `\|\|` to `&&` | For `u = -inf` the second operand is true; for `u = +inf` or NaN, `log1p_ratio(u)` is `inf / inf` or NaN, so `l` and `value` are NaN and the last line `value.is_finite().then_some(..)` returns `None`. |
| src/gev_mle.rs gev_fit_mle, `... \|\| scale <= T::ZERO \|\| !shape.is_finite()` | third `\|\|` to `&&` | `scale = s.exp()` is zero only when `s` is below about -745 (f64) or -103 (f32); then `q = exp(-s)` is infinite, `z` and `u` are nonfinite and `evaluate_values` returns `None`, so `newton_max` never accepts such a point. |
| src/gpd_mle.rs gpd_fit_mle, `!u.is_finite() \|\| T::ONE + u <= T::ZERO` | `\|\|` to `&&` | For `u = +inf` or NaN, `a * v * r` is NaN (`log1p_ratio` gives NaN, or `inf * 0`), so the closure ends with `value.is_finite().then_some(..)` returning `None`. |
| src/gpd_mle.rs gpd_fit_mle, `!scale.is_finite() \|\| scale <= T::ZERO \|\| !shape.is_finite()` | second `\|\|` to `&&` | A zero `scale` needs an underflowing `s`, which makes `inverse_scale` infinite and the likelihood nonfinite, so `newton_max` never returns such a point. |
| src/gpd_mle.rs gpd_profile_log_likelihood, `!scale.is_finite() \|\| scale <= T::ZERO` | `\|\|` to `&&` | `eval(&point)` runs first and calls `gpd_log_likelihood`, which fails for a nonfinite or nonpositive scale, so the check after it is never the first to fail. |
| src/gpd_mle.rs gpd_shape_profile_interval, `boundary < fit.shape` | `<` to `<=` | The check just before it returns an error when `fit.shape <= -0.99` or `fit.shape >= 3`, so `boundary` is never equal to `fit.shape`. |
| src/newton.rs direction, `.skip(i + 1)` | `+` to `*` | `skip(i)` adds the one term `row[i] * d[i]`; `d` is copied before the fold and `d[i]` is still `+0`, and `row[i]` is the pivot that the elimination checked to be finite and nonzero, so the term is `±0` and `+0 + ±0 == +0`. |
| src/solve.rs solve_monotone, `let mut older = hi - lo` | `-` to `+` | `candidate` reads `older` only through `step >= 2 && ...` (short circuit), and by step 2 `older` holds the width of step 0. |
| src/solve.rs solve_monotone, `let mut older = hi - lo` | `-` to `/` | Same fact: the start value of `older` is overwritten before step 2. |
| src/solve.rs solve_monotone, `let mut past = hi - lo` | `-` to `+` | The start value of `past` moves to `older` after step 0 and is overwritten after step 1, before step 2 reads `older`. |
| src/solve.rs solve_monotone, `let mut past = hi - lo` | `-` to `/` | Same fact as the line above. |
| src/threshold.rs intervals_extremal_index, `sum = sum + gap` | `+` to `-` | `sum` is used only in the small-gap case, as `(sum / count) * (sum / squares)`, which does not change when the sign of `sum` flips. |
| src/threshold.rs intervals_extremal_index, `squares + gap * gap` | `*` to `+` | In the small-gap case every gap `g` is 1 or 2; the real value is `2 m^2 / (3 m - 2) >= 1` for the mean gap `m` (as `g^2 = 3 g - 2`), and the mutated value is `m >= 1`, so `min(ONE)` gives 1 both times; in the other case `squares` is not used. |
| src/threshold.rs intervals_extremal_index, `squares + gap * gap` | `*` to `/` | The mutated `squares` is `count`, so the value is `2 m^2 >= 2` and `min(ONE)` gives 1, as the real code does. |
| src/threshold.rs intervals_extremal_index, `shifted + (gap - T::ONE)` | `+` to `-` | `shifted` is used only in the large-gap case as `(shifted / count) * (shifted / products)`, which does not change when the sign of `shifted` flips. |
| src/threshold.rs intervals_extremal_index, `count == T::ZERO \|\| denominator == T::ZERO` | `\|\|` to `&&` | `denominator` is zero when `count` is zero, and it is positive when `count` is positive: `squares >= 1` per gap, and with a gap of 3 or more `products >= 2`. |

Hand check: five of these mutants (gev_mle evaluate_values `||` to `&&`, threshold `gap * gap` to
`gap + gap`, newton `skip(i + 1)` to `skip(i * 1)`, gev_cdf `>` to `>=`, gpd_profile_log_likelihood
`||` to `&&`) were applied together, and `cargo test --offline` passed in full, as expected for
equivalent mutants. The other thirteen were not applied by hand.

No mutant showed that the real code is wrong.
