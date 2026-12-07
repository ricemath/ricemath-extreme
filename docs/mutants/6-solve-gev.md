Not caught before this row: 9; killed by this row: 1; listed as equivalent: 8.

cargo-mutants could not be run in the session of this row, so each mutant was applied by hand, one at a
time, and the full `cargo test --offline` was run: the killed mutant fails the new test, and each
equivalent mutant passes all tests.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/newton.rs line 41 (`direction`, listed as line 40), col 21 | `+` to `*` in the back-substitution fold | `newton::tests::back_substitution_uses_the_solved_components` (the solution of an upper-triangular system with exact values) |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/gev.rs line 169 (`gev_cdf`), col 23 | `>` to `>=` | `log_term` returns `None` only when `shape * z <= -1`, and with `shape` equal to `+0` or `-0` and a finite `z` that product is zero, so the `None` arm is never reached with `shape == 0`. |
| src/gev.rs line 208 (`gev_sf`), col 23 | `>` to `>=` | The same fact as line 169: `log_term` gives `None` only for `shape * z <= -1`, which is false when `shape` is zero. |
| src/gev_mle.rs line 82 (`evaluate_values`), col 27 | `\|\|` to `&&` | An input that only the mutant lets through (`u` finite with `1 + u <= 0`, or `u` equal to `+inf` or NaN) makes `log1p_ratio(u)` infinite or NaN, so `value` becomes infinite or NaN and the final `value.is_finite().then_some(..)` still returns `None`. |
| src/gev_mle.rs line 203 (`gev_fit_mle`), col 67 | `\|\|` to `&&` | `shape` comes from `newton_max`, which only accepts a point where the evaluator returns `Some`, and `evaluate_values` returns `None` for a nonfinite `shape` (`u = shape * z` is then nonfinite or NaN), so `!shape.is_finite()` is always false here. |
| src/solve.rs line 91 (`solve_monotone`), col 24 | `-` to `+` | The first value of `older` is moved out by `older = past` at the end of step 0 and is never read, because `candidate` reads `older` only when `step >= 2`. |
| src/solve.rs line 91 (`solve_monotone`), col 24 | `-` to `/` | The same fact as the `+` mutant of this line: the first value of `older` is never read. |
| src/solve.rs line 92 (`solve_monotone`), col 23 | `-` to `+` | The first value of `past` becomes `older` at step 1 only, and `candidate` reads `older` only when `step >= 2`, where it is the width at step 0 that the loop set again. |
| src/solve.rs line 92 (`solve_monotone`), col 23 | `-` to `/` | The same fact as the `+` mutant of this line: the first value of `past` is never read by `candidate`. |

`tests/mutants_6_solve_gev.rs` pins the public boundaries named above: the exact probabilities at the
support ends, the Gumbel tails for both signed zeros, and the finite estimates of a fit.
