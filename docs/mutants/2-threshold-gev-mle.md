Original missed: 40; killed: pending verification; equivalent: pending verification.

The original list predates the profile-likelihood functions now in `gpd_mle.rs`.
Locations below use current source lines; original locations are supplied where moved.
The full sweep is being verified; incomplete runs are not evidence of a kill.

| Location | Mutation | Code fact |
| --- | --- | --- |
| `gev_mle.rs:72`, `evaluate` | `||` to `&&` | A nonfinite `u` or nonpositive support produces a nonfinite likelihood, rejected by the final `value.is_finite()` check. |
| `gev_mle.rs:167`, `gev_fit_mle`, first `||` | `||` to `&&` | `newton_max` returns only finite coordinates, so `loc` is already finite. |
| `gev_mle.rs:167`, `gev_fit_mle`, second `||` | `||` to `&&` | Exponentiating finite `s` cannot yield a negative scale or NaN, so overflow is caught by the retained nonfinite-scale check and underflow by the retained nonpositive-scale check. |
| `gev_mle.rs:167`, `gev_fit_mle`, third `||` | `||` to `&&` | `newton_max` returns finite coordinates, so `shape` is finite and the remaining scale checks decide rejection. |
| `gpd_mle.rs:141`, `gpd_fit_mle` (original location) | `||` to `&&` | Nonfinite `u` or nonpositive support makes the likelihood nonfinite, rejected by the closure's final `value.is_finite()` check. |
| `gpd_mle.rs:160`, `gpd_fit_mle`, first `||` (original location) | `||` to `&&` | Exponentiating finite `s` yields a positive finite value, positive infinity or zero, and both scale checks remain effective when combined with `&&`. |
| `gpd_mle.rs:160`, `gpd_fit_mle`, second `||` (original location) | `||` to `&&` | `newton_max` returns finite shape, so the retained scale checks decide rejection. |
| `threshold.rs:126`, `intervals_extremal_index` | `||` to `&&` | Zero gaps give count and denominator zero together, while a positive gap count gives positive squares or a positive product from at least one gap greater than two. |
