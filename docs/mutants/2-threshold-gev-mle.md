Original missed: 40; verified killed: 29; equivalent: 9; two additional GEV kills pending verification.

Locations use the original list unless a current location is specified. Equivalent mutations:

| Location | Mutation | Code fact making it equivalent |
| --- | --- | --- |
| `src/gev_mle.rs:72:27`, `evaluate` | `||` to `&&` | Nonfinite `u` or nonpositive support still gives a nonfinite likelihood, rejected by `value.is_finite()`. |
| `src/gev_mle.rs:167:67`, `gev_fit_mle` | `||` to `&&` | `&&` binds more tightly, retaining both nonfinite location/scale checks, while finite accepted support excludes nonfinite shape and zero scale (whose inverse scale would overflow). |
| `src/gpd_mle.rs:141:31` (current `134:31`), `gpd_fit_mle` | `||` to `&&` | Nonfinite `u` or nonpositive support still makes the likelihood nonfinite, rejected by the closure's `value.is_finite()`. |
| `src/gpd_mle.rs:160:47` (current `153:47`), `gpd_fit_mle` | `||` to `&&` | `&&` binds more tightly, retaining the nonfinite-scale check, while finite accepted support excludes nonfinite shape and zero scale (whose inverse scale would overflow). |
| `src/threshold.rs:109:27`, `intervals_extremal_index` | `+` to `-` | Negating the small-gap sum cancels between its two factors, and the large-gap branch ignores that sum. |
| `src/threshold.rs:110:41`, `intervals_extremal_index` | `*` to `+` | For small gaps (one or two), twice the gap makes the estimate their mean, at least one before clamping; the large-gap branch ignores squares. |
| `src/threshold.rs:110:41`, `intervals_extremal_index` | `*` to `/` | For small positive gaps, gap/gap is one and the estimate is twice their squared mean, at least two before clamping; the large-gap branch ignores squares. |
| `src/threshold.rs:111:35`, `intervals_extremal_index` | `+` to `-` | Negating the large-gap shifted sum cancels between its two factors, and the small-gap branch ignores it. |
| `src/threshold.rs:126:25`, `intervals_extremal_index` | `||` to `&&` | Zero gaps give zero count and denominator together, whereas positive count gives positive squares or a positive product from a gap greater than two. |

`tests/mutants_2_threshold_gev_mle.rs` covers strict thresholds, exact stationary samples,
translation, overflow, and convergence status; private test modules cover derivatives and curvature.
`translated_stationary_samples_keep_exact_parameters` kills the variance threshold-sign mutation;
`gpd_initialization_preserves_the_iteration_limit` kills the initial-shape multiplier mutation.
`overflowing_gpd_estimate_is_rejected` kills the first GPD final guard; the analogous GEV test
is being verified against the first two GEV final guards. These are not equivalent guards.

The original-40 repeat before the overflow tests caught 28 and missed 12 in five minutes;
a final repeat includes the compacted suite and both overflow regressions.
Two attempts at the requested unrestricted command found 609 current mutants, including later
profile functions; temporary-disk exhaustion and build throughput prevented completion.
Resource-induced unviable builds are not counted as kills. The gate uses task-local Go caches.
