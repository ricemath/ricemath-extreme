# ricemath-extreme

Extreme value statistics in Rust for `f32` and `f64`: the generalized extreme value (GEV) and the
generalized Pareto (GPD) distributions (density, log density, distribution function, survival function,
quantile), return levels, the mean and the variance, sample and distribution L-moments, fits by
probability-weighted moments and by maximum likelihood, the log-likelihood and the mean excess.
`no_std`, no allocation, no unsafe code, results bit-identical on every platform (all transcendental math
through `libm`).

## Status: 0.1 complete, not published

All 27 functions are implemented and checked by the gate. Release 0.1.0 is prepared for the owner’s
release review; the crate retains `publish = false`. See the
[owner release checklist](docs/release-checklist-0.1.md) for the remaining publication steps.

The shape `xi` follows Coles (`xi > 0`: heavy upper tail; `xi = 0`: Gumbel and exponential). scipy's
`genextreme` uses `c = -xi`; its `genpareto` uses `c = xi`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against scipy in float64 where scipy has the function, and by properties (`cdf + sf = 1`, quantile
round trips, continuity at shape 0, location and scale rules). Each tolerance comes from the condition of
the problem and is tight enough that the textbook forms fail for a shape near 0. There is no comparison
with another extreme value package or with printed examples yet.

```rust
use ricemath_extreme::{gev_cdf, gev_quantile};

// The 100-block return level of a GEV(loc 10, scale 2, shape 0.1) maximum.
let level = gev_quantile(0.99_f64, 10.0, 2.0, 0.1).unwrap();
let p = gev_cdf(level, 10.0, 2.0, 0.1).unwrap();
```

The crate is unit-neutral: `x`, `loc`, `scale`, a threshold and a return level are in the unit of the
data; probabilities, the shape, a return period and a rate have no unit.

## Functions

Measured agreement from [the validation report](docs/validation-report.json): each error is the
largest `abs(result - oracle) / (eps * scale)` over the fixture value rows for that type.
`eps` is the machine epsilon; `scale` is the condition scale defined in design point C9 of
[PLAN.md](PLAN.md), rather than the distribution scale parameter. These are measured fixture
errors, not bounds for every input. Ranges below reproduce each spec’s `range_note`.
For fits and L-moments, the maximum covers every returned field.

| Function | What it gives | Stated range (spec range_note) | f64 error / (eps * scale) | f32 error / (eps * scale) |
|---|---|---|---:|---:|
| `gev_cdf` | GEV distribution function | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support 1 + xi z > 0 (outside: pdf 0, cdf 0 or 1, ln_pdf NoValue); fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, loc 0, 10, 1e6, z -3 to 100 and the support ends; p 0, 1e-300 to 1 - 2^-53, 1 | 6.48e-01 | 5.18e-01 |
| `gev_fit_mle` | GEV maximum likelihood parameter estimates | data at least 3 finite values, any order; all values equal: NoValue; fixtures: samples gev_a to gev_far | 7.97e-01 | 6.73e-01 |
| `gev_fit_pwm` | GEV PWM parameter estimates | data at least 3 finite values sorted ascending (GPD: each value >= threshold); threshold finite; NoValue when l2 = 0, no root, or GPD shape >= 1; fixtures: samples gev_* and gpd_* with gev_c and gpd_c at a shape near 0 | 1.53e+00 | 1.48e+00 |
| `gev_l_moments` | GEV L-moments l1, l2, l3 and t3 | loc, shape finite; scale finite > 0; shape >= 1: NoValue; fixtures: as the moments, one row per field | 3.24e+01 | 8.51e+00 |
| `gev_ln_pdf` | GEV log density | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support 1 + xi z > 0 (outside: pdf 0, cdf 0 or 1, ln_pdf NoValue); fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, loc 0, 10, 1e6, z -3 to 100 and the support ends; p 0, 1e-300 to 1 - 2^-53, 1 | 6.76e-01 | 8.73e-01 |
| `gev_log_likelihood` | GEV sample log-likelihood | data: at least 1 finite value, any order; parameters as the distribution functions; an observation outside the support: NoValue; fixtures: 4 parameter sets per sample | 3.47e-01 | 3.11e-01 |
| `gev_mean` | GEV mean | loc, shape finite; scale finite > 0; NoValue for shape >= 1 (mean) and shape >= 1/2 (variance); fixtures: shape -2 to 2 with +-1e-4, +-1e-8, +-1e-15, 0 and both sides of the switch 1/4 | 7.76e-01 | 4.99e-01 |
| `gev_pdf` | GEV density | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support 1 + xi z > 0 (outside: pdf 0, cdf 0 or 1, ln_pdf NoValue); fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, loc 0, 10, 1e6, z -3 to 100 and the support ends; p 0, 1e-300 to 1 - 2^-53, 1 | 1.78e+00 | 2.08e+00 |
| `gev_quantile` | GEV quantile | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support 1 + xi z > 0 (outside: pdf 0, cdf 0 or 1, ln_pdf NoValue); fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, loc 0, 10, 1e6, z -3 to 100 and the support ends; p 0, 1e-300 to 1 - 2^-53, 1 | 4.89e-01 | 3.54e-01 |
| `gev_return_level` | GEV return level in blocks | period finite > 1 (GEV) or > 0 (GPD); rate finite in (0, 1]; threshold, loc, shape finite; scale finite > 0; GPD period rate < 1: NoValue; fixtures: periods 1 + 2^-20 to 1e8, rates 1, 0.05, 1e-3 | 5.58e-01 | 3.95e-01 |
| `gev_sf` | GEV survival probability | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support 1 + xi z > 0 (outside: pdf 0, cdf 0 or 1, ln_pdf NoValue); fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, loc 0, 10, 1e6, z -3 to 100 and the support ends; p 0, 1e-300 to 1 - 2^-53, 1 | 7.15e-01 | 3.47e-01 |
| `gev_variance` | GEV variance | loc, shape finite; scale finite > 0; NoValue for shape >= 1 (mean) and shape >= 1/2 (variance); fixtures: shape -2 to 2 with +-1e-4, +-1e-8, +-1e-15, 0 and both sides of the switch 1/4 | 6.80e-01 | 4.43e-01 |
| `gpd_cdf` | GPD distribution function | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support z >= 0 and 1 + xi z > 0; fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, z -0.5 to 1e4 with 1e-8 and the upper end | 4.59e-01 | 3.80e-01 |
| `gpd_fit_mle` | GPD maximum likelihood parameter estimates | threshold finite; data at least 3 finite values >= threshold, any order; all exceedances equal: NoValue; fixtures: samples gpd_a to gpd_d | 1.53e-01 | 3.36e-01 |
| `gpd_fit_pwm` | GPD PWM parameter estimates | data at least 3 finite values sorted ascending (GPD: each value >= threshold); threshold finite; NoValue when l2 = 0, no root, or GPD shape >= 1; fixtures: samples gev_* and gpd_* with gev_c and gpd_c at a shape near 0 | 2.30e-01 | 1.28e+00 |
| `gpd_l_moments` | GPD L-moments l1, l2, l3 and t3 | loc, shape finite; scale finite > 0; shape >= 1: NoValue; fixtures: as the moments, one row per field | 9.77e-01 | 4.72e-01 |
| `gpd_ln_pdf` | GPD log density | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support z >= 0 and 1 + xi z > 0; fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, z -0.5 to 1e4 with 1e-8 and the upper end | 8.11e-01 | 4.30e-01 |
| `gpd_log_likelihood` | GPD sample log-likelihood | data: at least 1 finite value, any order; parameters as the distribution functions; an observation outside the support: NoValue; fixtures: 4 parameter sets per sample | 6.37e-01 | 1.19e+00 |
| `gpd_mean` | GPD mean | loc, shape finite; scale finite > 0; NoValue for shape >= 1 (mean) and shape >= 1/2 (variance); fixtures: shape -2 to 2 with +-1e-4, +-1e-8, +-1e-15, 0 and both sides of the switch 1/4 | 4.00e-01 | 1.83e-01 |
| `gpd_mean_excess` | GPD conditional mean excess above a level | data at least 1 finite value, any order; threshold, level finite, level >= threshold; scale finite > 0; no value above the threshold, shape >= 1, or a level at or above the upper end: NoValue | 5.00e-01 | 1.98e-01 |
| `gpd_pdf` | GPD density | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support z >= 0 and 1 + xi z > 0; fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, z -0.5 to 1e4 with 1e-8 and the upper end | 1.22e+00 | 1.27e+00 |
| `gpd_quantile` | GPD quantile | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support z >= 0 and 1 + xi z > 0; fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, z -0.5 to 1e4 with 1e-8 and the upper end | 2.59e-01 | 2.22e-01 |
| `gpd_return_level` | GPD return level in observations with exceedance rate | period finite > 1 (GEV) or > 0 (GPD); rate finite in (0, 1]; threshold, loc, shape finite; scale finite > 0; GPD period rate < 1: NoValue; fixtures: periods 1 + 2^-20 to 1e8, rates 1, 0.05, 1e-3 | 7.84e-01 | 3.44e-01 |
| `gpd_sf` | GPD survival probability | x, loc, shape finite; scale finite > 0; p finite in [0, 1]; support z >= 0 and 1 + xi z > 0; fixtures: shape -2 to 3 with +-1e-6, +-1e-12 and 0, z -0.5 to 1e4 with 1e-8 and the upper end | 4.88e-01 | 3.14e-01 |
| `gpd_variance` | GPD variance | loc, shape finite; scale finite > 0; NoValue for shape >= 1 (mean) and shape >= 1/2 (variance); fixtures: shape -2 to 2 with +-1e-4, +-1e-8, +-1e-15, 0 and both sides of the switch 1/4 | 5.65e-01 | 4.72e-01 |
| `mean_excess` | Sample mean excess above a threshold | data at least 1 finite value, any order; threshold, level finite, level >= threshold; scale finite > 0; no value above the threshold, shape >= 1, or a level at or above the upper end: NoValue | 0.00e+00 | 6.80e-01 |
| `sample_l_moments` | Sample L-moments l1, l2, l3 and t3 | data: at least 3 finite values sorted ascending (else InvalidInput data); all values equal: NoValue; fixtures: 9 samples of 25 to 200 f32 values in tests/fixtures/samples.tsv | 1.53e+00 | 8.19e-01 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
