Original missed: 40; verified killed: 28; proved equivalent: 7; unclassified: 5.

Verification is incomplete. The original list predates the profile-likelihood functions
now in `gpd_mle.rs`. Locations below are from the original list except where stated.
A missed test result alone is not proof of equivalence.

| Location | Mutation | Code fact making it equivalent |
| --- | --- | --- |
| `gev_mle.rs:72`, `evaluate` | `||` to `&&` | A nonfinite `u` or nonpositive support produces a nonfinite likelihood, rejected by the final `value.is_finite()` check. |
| `gpd_mle.rs:141`, `gpd_fit_mle` (original location) | `||` to `&&` | Nonfinite `u` or nonpositive support makes the likelihood nonfinite, rejected by the closure's final `value.is_finite()` check. |
| `threshold.rs:109`, `intervals_extremal_index` | `+` to `-` | The small-gap branch multiplies two factors containing the sum, so negating that sum cancels, and the large-gap branch does not use it. |
| `threshold.rs:110`, `intervals_extremal_index` | `*` to `+` | Gaps in the small branch are one or two, so replacing squared gaps by twice the gap still gives an estimate at least one before clamping, while the large-gap branch ignores squares. |
| `threshold.rs:110`, `intervals_extremal_index` | `*` to `/` | Gaps in the small branch are one or two, so replacing squared gaps by one still gives an estimate at least one before clamping, while the large-gap branch ignores squares. |
| `threshold.rs:111`, `intervals_extremal_index` | `+` to `-` | The large-gap branch multiplies two factors containing the shifted sum, so negating it cancels, and the small-gap branch does not use it. |
| `threshold.rs:126`, `intervals_extremal_index` | `||` to `&&` | Zero gaps give count and denominator zero together, while a positive gap count gives positive squares or a positive product from at least one gap greater than two. |

The following final-estimate guard mutations remain unclassified: `gev_fit_mle` at
line 167, columns 25, 47 and 67, and `gpd_fit_mle` at original line 160
(current line 153), columns 27 and 47, each replacing `||` with `&&`.
`newton_max` does not explicitly validate every returned coordinate, and
exponentiation of a finite log scale can overflow, so neither fact alone proves
these mutations equivalent.

The initial full sweep exhausted the system temporary filesystem; the restart
uses temporary directories under `target/`. Full sweeps were interrupted because
build throughput did not permit completion within the session. Their unviable
results caused by resource exhaustion are not counted as kills.

The two initialization mutations are now killed:

| Location | Mutation | Regression |
| --- | --- | --- |
| `gpd_mle.rs:119:20` (original line 126) | `-` to `+` | `translated_stationary_samples_keep_exact_parameters` uses nonzero binary thresholds so changing threshold subtraction in the variance cannot hide behind convergence tolerance. |
| `gpd_mle.rs:123:52` (original line 130) | `*` to `/` | `gpd_initialization_preserves_the_iteration_limit` observes the changed initialization's different convergence status on a four-value sample. |

The supplemental sweep selected all 40 original operators using current locations
and ran the library, this row's integration tests, and the existing GEV/GPD MLE
fixture suites: 26 caught, 14 missed, no timeout or unviable result (10 minutes).

Both initialization mutations were retested together: two caught, no missed,
no timeout or unviable result; the full original-40 repeat is in progress.
