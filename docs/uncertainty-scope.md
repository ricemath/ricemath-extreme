# Plain functions and uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/REA <<cut 1255 chars by kit>>

Plain calls retain their signatures and result bits. This table describes which
functions can accept uncertain real inputs in a later change. It adds no uncertainty API.

Inputs and results use the caller's f32 or f64 type. All inputs must be finite.
A finite formula can still overflow; such a call returns an error. A boundary with
an error on one side has no two-sided numerical slope and needs domain handling.

Every public free function and every Float method appears below. Root aliases refer
to the same functions. Array inputs, including a fixed covariance matrix, are excluded;
a fixed small gradient result is included. C functions mirror these classifications:
the `_f32` suffix selects f32, and error/version functions are helpers.

| Function (source identity) | Decision | Input limits | Seams |
|---|---|---|---|
| `rust:src/batch/kernel.rs:batch_kernel` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/batch/kernel.rs:force_scalar_kernel` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/batch.rs:gpd_mean_batch` | out: batch arrays | See the function's Rust documentation. | not applicable |
| `rust:src/batch.rs:gpd_variance_batch` | out: batch arrays | See the function's Rust documentation. | not applicable |
| `rust:src/batch.rs:gpd_mean_excess_batch` | out: batch arrays | See the function's Rust documentation. | not applicable |
| `trait:Float:from_f64` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:to_f64` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:abs` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:min` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:max` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:sqrt` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:exp` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:exp_m1` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:ln` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:ln_1p` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:powf` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:ln_gamma` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:is_nan` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `trait:Float:is_finite` | out: arithmetic/conversion helper | See Float documentation. | not applicable |
| `rust:src/gev.rs:gev_pdf` | in scope | finite inputs; scale > 0; x any finite value | Z, S |
| `rust:src/gev.rs:gev_ln_pdf` | in scope | finite inputs; scale > 0; x any finite value | Z, S |
| `rust:src/gev.rs:gev_cdf` | in scope | finite inputs; scale > 0; x any finite value | Z, S |
| `rust:src/gev.rs:gev_sf` | in scope | finite inputs; scale > 0; x any finite value | Z, S |
| `rust:src/gev.rs:gev_quantile` | in scope | finite inputs; scale > 0; 0 <= p <= 1; finite endpoint only | Z, Q |
| `rust:src/gev_mle.rs:gev_fit_mle` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/gpd.rs:gpd_pdf` | in scope | finite inputs; scale > 0; x any finite value | Z, S, T |
| `rust:src/gpd.rs:gpd_ln_pdf` | in scope | finite inputs; scale > 0; x any finite value | Z, S, T |
| `rust:src/gpd.rs:gpd_cdf` | in scope | finite inputs; scale > 0; x any finite value | Z, S, T |
| `rust:src/gpd.rs:gpd_sf` | in scope | finite inputs; scale > 0; x any finite value | Z, S, T |
| `rust:src/gpd.rs:gpd_quantile` | in scope | finite inputs; scale > 0; 0 <= p <= 1; finite endpoint only | Z, Q |
| `rust:src/gpd_mle.rs:gpd_fit_mle` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/gpd_mle.rs:gpd_profile_log_likelihood` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/gpd_mle.rs:gpd_shape_profile_interval` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:gev_log_likelihood` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:gpd_log_likelihood` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:gev_r_largest_log_likelihood` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:point_process_log_likelihood` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:gev_score` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:gev_observed_information` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:gpd_score` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/likelihood.rs:gpd_observed_information` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/lmoments.rs:gev_l_moments` | in scope | finite inputs; scale > 0; shape < 1 | M: shape < 1; Z, G |
| `rust:src/lmoments.rs:gpd_l_moments` | in scope | finite inputs; scale > 0; shape < 1 | M: shape < 1 |
| `rust:src/lmoments.rs:gev_l_kurtosis` | in scope | finite shape < 1 | M: shape < 1; Z, K |
| `rust:src/lmoments.rs:gpd_l_kurtosis` | in scope | finite shape < 1 | M: shape < 1 |
| `rust:src/moments.rs:gev_mean` | in scope | finite inputs; scale > 0; shape < 1 | M: shape < 1; Z, G |
| `rust:src/moments.rs:gev_variance` | in scope | finite inputs; scale > 0; shape < 1/2 | M: shape < 1/2; Z, G |
| `rust:src/moments.rs:gpd_mean` | in scope | finite inputs; scale > 0; shape < 1 | M: shape < 1 |
| `rust:src/moments.rs:gpd_variance` | in scope | finite inputs; scale > 0; shape < 1/2 | M: shape < 1/2 |
| `rust:src/pwm_fit.rs:gev_fit_pwm` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/pwm_fit.rs:gpd_fit_pwm` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/return_level.rs:gev_return_level` | in scope | finite inputs; scale > 0; period > 1 | Z, R |
| `rust:src/return_level.rs:gpd_return_level` | in scope | finite inputs; scale > 0; period > 0; 0 < rate <= 1; period*rate >= 1 | Z, R |
| `rust:src/return_level.rs:gev_return_level_gradient` | in scope | finite inputs; scale > 0; period > 1 | Z, R, H (each gradient component) |
| `rust:src/return_level.rs:gev_return_level_variance` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/return_level.rs:gpd_return_level_gradient` | in scope | finite inputs; scale > 0; period > 0; 0 < rate <= 1; period*rate >= 1 | Z, R, H (each gradient component) |
| `rust:src/return_level.rs:gpd_return_level_variance` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/return_level.rs:gev_return_period` | in scope | finite inputs; scale > 0; positive survival and finite reciprocal | Z, S, T |
| `rust:src/return_level.rs:gpd_return_period` | in scope | finite inputs; scale > 0; 0 < rate <= 1; level >= threshold; positive survival and finite reciprocal | Z, S, T |
| `rust:src/return_level.rs:gev_return_level_interval` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/return_level.rs:gpd_return_level_interval` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/sample.rs:sample_l_moments` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/threshold.rs:runs_cluster_count` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/threshold.rs:runs_extremal_index` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/threshold.rs:intervals_extremal_index` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:gev_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:gpd_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:gev_r_largest_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:point_process_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:mean_excess_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/threshold.rs:mean_excess` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/threshold.rs:gpd_mean_excess` | in scope | finite inputs; scale > 0; shape < 1; level >= threshold; scale + shape*(level-threshold) > 0 | M: shape < 1; E |
| `rust:src/threshold.rs:hill_estimator` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/threshold.rs:moment_estimator` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/threshold.rs:pickands_estimator` | out: array or sample input | See the function's Rust documentation. | not applicable |

## Seam rule and measurement

For this audit a typical output std_dev is 0.01 in the output's unit (per component
for a record). A step no larger than 1% of that std_dev, 0.0001, is a corner;
a larger finite step is a jump. Smooth joins also count as corners under this rule.
This is an explicit example, not a promise about a caller's uncertainty. A step J
changes class at std_dev = 100*abs(J). Infinite steps cannot meet the corner bound.

Values below use location/threshold 1, scale 2, x/level 3, probability 0.5,
period 100 and rate 0.5 unless stated. Slopes are with respect to the named seam
coordinate, holding all other inputs fixed. Step means right limit minus left limit.
The generator uses mpmath at 50 decimal digits; tables show 14 significant digits.
These are branch formulas, not adjacent floating-point samples. IEEE rounding,
underflow to zero, and overflow/error boundaries depend on the input and float width.
They are not additional hard-coded regime switches in these scalar sources.

## Smooth zero branches (Z)

The log1p ratio switches at u=shape*(x-loc)/scale=0. The exponential ratio switches
at v=shape*L=0. Their extensions are smooth: log1p(u)/u has slopes -1/2 on both
sides and expm1(v)/v has slopes 1/2 on both sides; each step is zero (corner).
Thus x=loc and shape=0 do not introduce a mathematical corner. The following
shape derivatives quantify the shape-zero branch of the public formulas.

| Function at shape=0 | Step | Left slope | Right slope | Class |
|---|---|---|---|---|
| gev_pdf | 0.0 | -0.087081387007587 | -0.087081387007587 | corner |
| gev_ln_pdf | 0.0 | -0.68393972058572 | -0.68393972058572 | corner |
| gev_cdf | 0.0 | -0.12732319002179 | -0.12732319002179 | corner |
| gev_sf | 0.0 | 0.12732319002179 | 0.12732319002179 | corner |
| gev_quantile | 0.0 | 0.1343317209533 | 0.1343317209533 | corner |
| gev_return_level | 0.0 | 21.161372908613 | 21.161372908613 | corner |
| gev_return_period | 0.0 | -1.3439157728275 | -1.3439157728275 | corner |
| gpd_pdf | 0.0 | -0.091969860292861 | -0.091969860292861 | corner |
| gpd_ln_pdf | 0.0 | -0.5 | -0.5 | corner |
| gpd_cdf | 0.0 | -0.18393972058572 | -0.18393972058572 | corner |
| gpd_sf | 0.0 | 0.18393972058572 | 0.18393972058572 | corner |
| gpd_quantile | 0.0 | 0.4804530139182 | 0.4804530139182 | corner |
| gpd_return_level | 0.0 | 15.303923994999 | 15.303923994999 | corner |
| gpd_return_period | 0.0 | -2.718281828459 | -2.718281828459 | corner |
| gev_mean | 0.0 | 1.9781119906559 | 1.9781119906559 | corner |
| gev_variance | 0.0 | 17.212308914197 | 17.212308914
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 10173 bytes)
