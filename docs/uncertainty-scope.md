# Plain functions and uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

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
| `rust:src/generated/batch.rs:gpd_mean_batch_ratio` | out: batch arrays | See the function's Rust documentation. | not applicable |
| `rust:src/generated/batch.rs:gpd_variance_batch_ratio` | out: batch arrays | See the function's Rust documentation. | not applicable |
| `rust:src/generated/batch.rs:gpd_mean_excess_batch_ratio` | out: batch arrays | See the function's Rust documentation. | not applicable |
| `rust:src/generated/gev.rs:gev_pdf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gev.rs:gev_ln_pdf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gev.rs:gev_cdf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gev.rs:gev_sf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gev.rs:gev_quantile_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gev_mle.rs:gev_fit_mle_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/gpd.rs:gpd_pdf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gpd.rs:gpd_ln_pdf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gpd.rs:gpd_cdf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gpd.rs:gpd_sf_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gpd.rs:gpd_quantile_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/gpd_mle.rs:gpd_fit_mle_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/gpd_mle.rs:gpd_profile_log_likelihood_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/gpd_mle.rs:gpd_shape_profile_interval_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:gev_log_likelihood_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:gpd_log_likelihood_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:gev_r_largest_log_likelihood_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:point_process_log_likelihood_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:gev_score_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:gev_observed_information_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:gpd_score_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/likelihood.rs:gpd_observed_information_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/lmoments.rs:gev_l_moments_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/lmoments.rs:gpd_l_moments_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/lmoments.rs:gev_l_kurtosis_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/lmoments.rs:gpd_l_kurtosis_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/moments.rs:gev_mean_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/moments.rs:gev_variance_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/moments.rs:gpd_mean_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/moments.rs:gpd_variance_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/pwm_fit.rs:gev_fit_pwm_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/pwm_fit.rs:gpd_fit_pwm_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/return_level.rs:gev_return_level_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/return_level.rs:gpd_return_level_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/return_level.rs:gev_return_level_gradient_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/return_level.rs:gev_return_level_variance_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/return_level.rs:gpd_return_level_gradient_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/return_level.rs:gpd_return_level_variance_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/return_level.rs:gev_return_period_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/return_level.rs:gpd_return_period_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/return_level.rs:gev_return_level_interval_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/return_level.rs:gpd_return_level_interval_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/sample.rs:sample_l_moments_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/threshold.rs:runs_cluster_count_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/threshold.rs:runs_extremal_index_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/threshold.rs:intervals_extremal_index_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/threshold.rs:mean_excess_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/threshold.rs:gpd_mean_excess_ratio` | out: kernel selection helper | not applicable | not applicable |
| `rust:src/generated/threshold.rs:hill_estimator_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/threshold.rs:moment_estimator_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/generated/threshold.rs:pickands_estimator_ratio` | out: array or sample input | See the function's Rust documentation. | not applicable |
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
| `rust:src/rest_u.rs:gev_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:gpd_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:gev_r_largest_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:point_process_log_likelihood_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
| `rust:src/rest_u.rs:mean_excess_u` | out: array or sample input | See the function's Rust documentation. | not applicable |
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
| gev_variance | 0.0 | 17.212308914197 | 17.212308914197 | corner |

For gev_l_moments, l1 uses gev_mean above. At zero the standard l2 is ln(2),
t3 is 2*ln(3)/ln(2)-3 and l3=l2*t3; all four shape branches have zero step
and identical left/right derivatives. Their derivatives at scale 2 follow below.

| Component at shape=0 | Step | Left slope | Right slope | Class |
|---|---|---|---|---|
| l2 | 0.0 | 1.2806438353213 | 1.2806438353213 | corner |
| l3 | 0.0 | 1.1085113063516 | 1.1085113063516 | corner |
| t3 | 0.0 | 0.64264699170229 | 0.64264699170229 | corner |

## Series and closed formulas (G, H, K)

G is abs(shape)=1/4 in the GEV mean, variance and L-moments. L1 shares the mean
row; t3 does not use gamma and has zero step and equal slopes. GEV variance's
log-gamma(-2*shape) call occurs only outside this interval, so there is no extra
switch at abs(shape)=1/8. The series through degree 60 uses stored f64 Euler/zeta values.
H is abs(u)=1/2 in the gradient's 18-term delta_h series,
where u=-shape*ln(-ln(1-1/period))
for GEV and u=shape*ln(period*rate) for GPD. Multiply the H step and slopes by
scale*L^2 for the shape-gradient component (and apply du/dinput to its slopes).
K is shape=-1 in GEV L-kurtosis's 24-term numerator. The positive switch at +1
is outside its valid domain. H/K use exact coefficients here; f32/f64 coefficient
rounding adds roundoff beyond these truncation steps. G uses the stored coefficients.

| Seam and output | Step | Left slope | Right slope | Class |
|---|---|---|---|---|
| G: gev_mean, shape=-0.25 | 1.4411376179125e-17 | 1.3458051656866 | 1.3458051656866 | corner |
| G: gev_variance, shape=-0.25 | -8.619634933136e-17 | -4.5410220421286e+55 | 5.0482608789487 | corner |
| G: gev_l_moments.l2, shape=-0.25 | -2.292901611226e-18 | 0.6507101968874 | 0.6507101968874 | corner |
| G: gev_l_moments.l3, shape=-0.25 | -4.3491724075013e-20 | 0.66583034462799 | 0.66583034462799 | corner |
| G: gev_mean, shape=0.25 | -2.2299827583541e-20 | 3.4317219902653 | 3.4317219902653 | corner |
| G: gev_variance, shape=0.25 | 3.8418590782311e-16 | 98.101904962034 | 2.681685458349e+56 | corner |
| G: gev_l_moments.l2, shape=0.25 | -4.2192860421398e-21 | 2.6755229020002 | 2.6755229020002 | corner |
| G: gev_l_moments.l3, shape=0.25 | -1.4389338585373e-21 | 2.2624502438384 | 2.2624502438384 | corner |
| H: delta_h, u=-0.5 | -2.9062045226789e-23 | 0.23020284747153 | 0.23020284747153 | corner |
| H: delta_h, u=0.5 | 3.0556154065324e-23 | 0.48721270700128 | 0.48721270700128 | corner |
| K: gev_l_kurtosis, shape=-1 | -2.1404858682629e-21 | -0.18501253161201 | -0.18501253161201 | corner |
| Z: gev_l_kurtosis, shape=0 | 0.0 | 0.25250094428828 | 0.25250094428828 | corner |

## Support, threshold and endpoints (S, T, Q)

S is 1+shape*z=0. For GEV shape>0 the lower support join is flat: density, cdf
and sf have step 0 and slopes 0 on both sides (corner). Log density returns an
error outside either support end. For an upper end let a=-1/shape>0 and d=end-x.
Both families' interior density is asymptotic to C*d^(a-1), C>0. Its outside
value/slope are zero. For a>1 its step is zero; its interior slope is zero for
a>2, finite negative for a=2, and negative infinity for 1<a<2. For a=1 the
density drops by 1/scale (jump at typical std_dev); for a<1 it diverges (jump).
CDF/sf have zero step; their interior slopes are +/-density and their exterior
slopes are zero. Thus they have finite slope corners at a=1 and infinite slope
corners at a<1 under the stated value-step rule. GEV sf used by return_period
has the same support seam, but a zero survival gives an error after reciprocal.

T is the GPD threshold x=loc. The density has step 1/scale; its right slope is
-(1+shape)/scale^2 and its left slope is 0. CDF/sf have zero step and slopes
0 and +/-1/scale. Log density has an error on the left, not a finite step.
For gpd_return_period the threshold value is 1/rate and the right level slope is
1/(rate*scale), both 2 and 1 respectively at rate .5 and scale 2. The left side
is an invalid-input error, so no two-sided numerical step exists.

The next numbers evaluate these limits at scale 2, with shape stated per row.

| Seam and output | Step | Left slope | Right slope | Class |
|---|---|---|---|---|
| T: gpd_pdf, shape=0, x=1 | 0.5 | 0.0 | -0.25 | jump |
| T: gpd_cdf, shape=0, x=1 | 0.0 | 0.0 | 0.5 | corner |
| T: gpd_sf, shape=0, x=1 | 0.0 | 0.0 | -0.5 | corner |
| S: gpd_pdf, shape=-1/2, x=5 | 0.0 | -0.125 | 0.0 | corner |
| S: gpd_pdf, shape=-1, x=3 | -0.5 | 0.0 | 0.0 | jump |
| S: gev_pdf, shape=-1/2, x=5 | 0.0 | -0.125 | 0.0 | corner |
| S: gev_pdf, shape=-1, x=3 | -0.5 | 0.25 | 0.0 | jump |

Q is p=0 or 1. At finite GEV endpoints the value step is zero, but there is
no valid exterior derivative; infinite endpoints give errors. Interior quantile
slope is 1/pdf(Q(p)). GPD at p=0 has value loc and right slope scale; at p=1
with shape<0 it has value loc-scale/shape and left slope 0 for shape<-1, scale
for shape=-1, and infinity for -1<shape<0. These are domain boundaries, not
two-sided corners or jumps. GEV also has v=0 at p=exp(-1), a smooth interior join.

| Interior quantile seam | Step | Left slope | Right slope | Class |
|---|---|---|---|---|
| gev_quantile p=exp(-1), shape=0 | 0.0 | 5.4365636569181 | 5.4365636569181 | corner |

GEV return levels also have L=0 at period=1/(1-exp(-1)). The level is loc,
with zero step and equal period slopes scale*exp(1)/period^2 (corner).
The gradient is [1,0,0], with zero step and equal period slopes
[0,exp(1)/period^2,0] on both sides (corner for every component).

| Return-level interior seam | Step | Left slope | Right slope | Class |
|---|---|---|---|---|
| gev_return_level L=0, shape=0 | 0.0 | 2.172322539261 | 2.172322539261 | corner |

## Domain seams (M, R, E)

M is shape=1 for means, L-moments and L-kurtosis and shape=1/2 for variances.
The source returns an error on or above the limit; there is no right value or slope.
Means/variances and unnormalised L-moments diverge on approach; the L-kurtosis
ratios have a finite limit but remain undefined at shape=1 by the API contract.
R is period=1 for GEV (error at and below), and period*rate=1 for GPD (error below).
At the valid GPD boundary the level is threshold and its right period slope is
scale*rate (1 for scale 2, rate .5); the gradient tends to [scale/rate,0,0]=[4,0,0].
Each has no numerical left slope. The GEV gradient's constant component is 1
and the other components use exprel/delta_h; at shape=0 they are smooth.
For scale 2, period 100, rate .5 the gradient shape-seam values and slopes are:

| Gradient component at shape=0 | Step | Left slope | Right slope | Class |
|---|---|---|---|---|
| gev gradient[0] | 0.0 | 0.0 | 0.0 | corner |
| gev gradient[1] | 0.0 | 10.580686454307 | 10.580686454307 | corner |
| gev gradient[2] | 0.0 | 64.896982148725 | 64.896982148725 | corner |
| gpd gradient[0] | 0.0 | 15.648092021713 | 15.648092021713 | corner |
| gpd gradient[1] | 0.0 | 7.6519619974995 | 7.6519619974995 | corner |
| gpd gradient[2] | 0.0 | 39.912868494507 | 39.912868494507 | corner |

E is level=threshold (invalid below) and scale+shape*(level-threshold)=0
(error at and above the finite upper end). The mean-excess value approaches 0
at an upper end with interior slope shape/(1-shape); exterior slope is undefined.
At the threshold it equals scale/(1-shape), with the same interior level slope.
At shape=0 and scale 2 these values are 2 and slope 0. E has no finite two-sided
step to classify because one side is an error. Scale=0, nonfinite inputs, invalid
rate, and unrepresentable intermediate/result values are also domain boundaries.

No scalar source has a table-row lookup or a clamp. The only scalar approximations
with regime switches are G, H and K; slice fits and their private solvers are excluded.

## Release notes

Added the plain-call inventory and seam audit for later uncertainty support.

## Technical notes

Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` (version 1).
Definitions and branch conditions were read directly from the linked source paths,
including the private helpers in `src/special.rs`. No outside formula text was read.
mpmath 1.3.0; precision 50 digits.
The bit snapshot generator is separate from this mathematical audit.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.
