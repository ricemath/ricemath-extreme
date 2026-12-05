Previously uncaught: 36; killed: 26; equivalent: 10.

Locations below use the production line numbers in the work packet; test additions are below production code.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `solve.rs:91:24` | `-` to `+` | The initial `older` is only consulted with `step < 2`, where short circuiting disables the progress check, and is overwritten before step 2. |
| `solve.rs:91:24` | `-` to `/` | The initial `older` is overwritten before the progress check can read it at step 2. |
| `solve.rs:92:23` | `-` to `+` | The initial `past` only feeds the unused `older` at step 1 and is replaced by the first measured width before step 2. |
| `solve.rs:92:23` | `-` to `/` | The initial `past` only feeds the unused `older` at step 1 and is replaced by the first measured width before step 2. |
| `gev_mle.rs:82:27` | `\|\|` to `&&` | Invalid or nonfinite support arguments produce a nonfinite likelihood through `log1p_ratio`, so the final finite-value check still returns `None`. |
| `gpd_mle.rs:134:31` | `\|\|` to `&&` | Invalid or nonfinite support arguments produce a nonfinite likelihood through `log1p_ratio`, so the final finite-value check still returns `None`. |
| `gpd_mle.rs:208:27` | `\|\|` to `&&` | The immediately preceding successful `eval` calls the public likelihood, which rejects a nonfinite or nonpositive scale. |
| `gpd_mle.rs:153:47` | `\|\|` to `&&` | Operator precedence retains the nonfinite-scale rejection, while a successful evaluator excludes zero scale and nonfinite shape for nonconstant exceedances. |
| `gev_mle.rs:200:67` | `\|\|` to `&&` | Operator precedence retains both nonfinite-location and nonfinite-scale rejections, while successful evaluations exclude zero scale and nonfinite shape for nonconstant data. |
| `gpd_mle.rs:258:37` | `<` to `<=` | Equality between the fitted shape and either boundary has already returned the outside-search-range error. |

The tests exercise helper boundaries, evaluation counts, exact residual ties, compensated sums,
exact fixed-shape scale optima, and the profile search's error and strict-crossing behavior.

A production issue is intentionally retained: `gpd_profile_log_likelihood` forms a nonpositive starting scale
for every shape at least 1, since both candidates in `start` are nonpositive; valid data therefore
return `NoValue` with reason `start outside parameter space` instead of an interior profile maximum.
This also prevents a profile interval from reaching the advertised upper boundary of 3.

| Killed locations and mutations | Regression |
|---|---|
| `solve.rs:20`, four non-strict sign comparisons | `zero_has_no_opposite_sign` |
| `solve.rs:32`, both non-strict endpoint comparisons and `&&` to `\|\|`; `:33`, `>` to `>=` | `interpolation_rejects_ends_and_bisects_only_when_slow` |
| `solve.rs:46`, `*` to `+` and `/` | `repeated_upper_moves_halve_the_weight` |
| `solve.rs:94`, `<` to `<=` | `exhausted_iteration_budget_has_exact_evaluation_count` |
| `solve.rs:97`, both residual subtractions to addition/division and `<=` to `>` | `narrow_bracket_selects_smallest_residual_with_lower_ties` |
| `gev_mle.rs:99:51`, `-` to `+`; `:100:30`, `+` to `*`; `:101:41`, `-` to `/` | The two `compensated_sum_*` unit tests |
| `gev_mle.rs:171:58`, `/` to `*` | `unsorted_quantile_samples_have_usable_moment_starts` |
| `gpd_mle.rs:193:27`, `-` to `+` | `fixed_shape_scale_has_an_exact_stationary_point`, with negative threshold |
| `gpd_mle.rs:196:32`, `*` to `+` and `/`; `:196:42`, `-` to `+` | Exact stationary-scale and near-one profile tests |
| `gpd_mle.rs:255:44`, `\|\|` to `&&` | `profile_search_rejects_fits_beyond_the_shape_range` |
| `gpd_mle.rs:268:33`, `>` to `>=` | `exact_deviance_equality_continues_the_search` |

Verification with cargo-mutants 27.1.0 used two workers and the 36 exact mutation names
from the packet, passing `--lib --test mutants_3_solve_gpd_mle` as cargo test arguments.
The current-source sweep completed: 26 caught, 10 missed, no timeouts or unviable cases.
An `--iterate` recheck confirmed the same ten misses, with no timeouts or unviable cases.
Every missed mutation is listed in the equivalence table above. The invalid-support
regression also checks endpoint, exterior and overflowing support arguments in both
likelihood summation modes.

The unrestricted command generates 570 mutations; its run was stopped after 19 caught
and no misses to prioritize the named 36. No claim is made about the other 534 mutations.

Gate verification passed the Rust, C, Go, WebAssembly and Perl checks, then stopped at
`matlab/src/mex_core.c:132`: clang-tidy reports `clang-analyzer-core.NullDereference`
for `out[k][i] = res[k]`. That unchanged file is outside this tests-only row's scope;
the gate has not reached `GATE GREEN`. Staticcheck required a writable cache, supplied
with `XDG_CACHE_HOME="$PWD/target/cache"` for the gate process only.
