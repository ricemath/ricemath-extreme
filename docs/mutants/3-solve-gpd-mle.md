Previously uncaught: 36; killed: verification in progress; equivalent: verification in progress.

Locations below use the production line numbers in the work packet; test additions are below production code.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `solve.rs:91:24` | `-` to `+` | The initial `older` is only consulted with `step < 2`, where short circuiting disables the progress check, and is overwritten before step 2. |
| `solve.rs:91:24` | `-` to `/` | The initial `older` is overwritten before the progress check can read it at step 2. |
| `solve.rs:92:23` | `-` to `+` | The initial `past` only feeds the unused `older` at step 1 and is replaced by the first measured width before step 2. |
| `solve.rs:92:23` | `-` to `/` | The initial `past` only feeds the unused `older` at step 1 and is replaced by the first measured width before step 2. |
| `gev_mle.rs:82:27` | `\|\|` to `&&` | Invalid or nonfinite support arguments produce a nonfinite likelihood through `log1p_ratio`, so the final finite-value check still returns `None`. |
| `gpd_mle.rs:134:31` | `\|\|` to `&&` | Invalid or nonfinite support arguments produce a nonfinite likelihood through `log1p_ratio`, so the final finite-value check still returns `None`. |
| `gpd_mle.rs:153:47` | `\|\|` to `&&` | A successful finite likelihood evaluation already excludes nonfinite shape and nonpositive scale, while overflowed scale has constant nonzero scale score and cannot satisfy the Newton stopping rules. |
| `gpd_mle.rs:208:27` | `\|\|` to `&&` | The immediately preceding successful `eval` calls the public likelihood, which rejects a nonfinite or nonpositive scale. |
| `gev_mle.rs:200:67` | `\|\|` to `&&` | Successful optimizer evaluations exclude nonfinite location or shape and zero scale, while overflowed scale leaves a nonzero scale score and no converged estimate. |
| `gpd_mle.rs:258:37` | `<` to `<=` | Equality between the fitted shape and either boundary has already returned the outside-search-range error. |

The tests exercise helper boundaries, evaluation counts, exact residual ties, compensated sums,
exact fixed-shape scale optima, and the profile search's error and strict-crossing behavior.

A production issue is intentionally retained: `gpd_profile_log_likelihood` starts at zero scale
for every shape at least 1, since both candidates in `start` are nonpositive; valid data therefore
return `NoValue` with reason `start outside parameter space` instead of an interior profile maximum.
This also prevents a profile interval from reaching the advertised upper boundary of 3.
