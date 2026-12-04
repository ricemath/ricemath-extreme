# PLAN: ricemath-extreme

Status: 0.1 complete, not published.

All function rows and the validation report are implemented. The release dry run prepares version
0.1.0 and the owner checklist. Row keys below use their tails (the service adds `EXTREME-`).
Nothing is published. Plan source: the owner's `ricemathplan` directory (domains/stat-statistics-mc.md
row STAT-5; 08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Extreme value statistics for `f32` and `f64`:

- The GEV distribution (block maxima): density, log density, distribution function, survival function,
  quantile (seed).
- The GPD distribution (exceedances over a threshold): the same five functions.
- Return levels: the GEV level of a return period (in blocks) and the GPD m-observation level with a
  rate of exceedance.
- Moments: the GEV and GPD mean and variance (seed). L-moments: the sample L-moments of sorted data
  (seed) and the L-moments `l1`, `l2`, `l3`, `t3` of the GEV and GPD distributions.
- Fits: GEV and GPD by probability-weighted moments (PWM, the L-moment method); GPD (known threshold)
  and GEV by maximum likelihood with a small private Newton maximizer; the log-likelihood functions.
- Threshold tools: the sample mean excess (mean residual life) and the GPD mean excess.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency; lint standard v1 from the first commit.

Decisions of the seed session (2026-12-01), each one the owner can change:

1. Shape convention: `xi` of Coles (`shape > 0` heavy upper tail). scipy's `genextreme` uses `c = -xi`,
   its `genpareto` uses `c = xi`; every doc and the fixture header say so.
2. Data of a fit or of the sample L-moments are a caller slice. The PWM functions need the data sorted
   ascending and check it (`InvalidInput "data"`); the crate does not sort (no allocation, and a sort of
   the caller's slice would change it). The log-likelihood, the maximum likelihood fits and the mean
   excess take the data in any order.
3. The GPD fits take the threshold as a known input (the usual peaks-over-threshold use); the result
   `Params.loc` is the threshold. Threshold choice stays with the caller (the mean excess helps).
4. The support is the open set `1 + xi z > 0` (GPD: also `z >= 0`). At and beyond an end the density is
   0, the log density is `NoValue`, the distribution function is 0 or 1.
5. Every argument must be finite. A result above the largest finite value of the type is `NoValue`.
6. Not in 0.1 (later releases or other crates): confidence intervals (delta method and profile
   likelihood), covariates and non-stationary models, the r-largest order statistics model, the point
   process model, declustering and the extremal index, the Gumbel and the reversed Weibull as separate
   functions (they are the shape-0 and the shape < 0 cases), other estimators (Hill, moment, Pickands),
   random variate generation (the crate `ricemath-sampling`, STAT-3), units, the Python package (its own
   repository), calculator pages, other languages, the platform matrix.
7. Route X has no independent package for the distribution L-moments, the PWM fits and the GPD mean
   excess: those rows hold no `x` value. The route S of the generator (quantile integrals, U-statistic
   L-moments, a second root solver) takes that place.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations (`abs`, `min`, `max`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `powf`, `ln_gamma`, conversions `from_f64`, `to_f64`). All of them except `abs`, `min`, `max` go through `libm`. |
| C2 | Units: the crate is unit-neutral. `x`, `loc`, `scale`, a threshold, a level and a return level are in the unit of the data; probabilities, the shape, a return period (blocks or observations) and a rate have no unit. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (checked first, in the order of the signature), `NoValue { reason }` (valid inputs, no finite value), `NoConvergence { reason }` (an iteration limit). Rules: `x`, `loc`, `shape`, `threshold`, `level` finite; `scale` finite and greater than 0; `p` finite in `[0, 1]`; GEV `period` finite and greater than 1; GPD `period` finite and greater than 0, `rate` finite in `(0, 1]`; `data`: enough finite values (3 for the L-moments and the fits, 1 for the log-likelihood and the mean excess), sorted where design point 2 says, at least the threshold for the GPD fits. Helpers: `crate::error::{invalid, no_value, check_finite, check_positive, check_probability, check_params, check_data, check_sorted, value}`. |
| C4 | Result types: `Params<T> { loc, scale, shape }` (a fit) and `LMoments<T> { l1, l2, l3, t3 }`, plain `Copy` structs with public fields (`src/types.rs`). |
| C5 | The shape near 0. The formulas divide by the shape: `(1 + xi z)^(-1/xi)`, `(y^(-xi) - 1) / xi`, `(Gamma(1 - xi) - 1) / xi`, `(2^xi - 1) / xi`. The crate writes each one with a helper of `src/special.rs` whose limit at 0 is its own branch: `log1p_ratio(u) = ln_1p(u) / u`, `exprel(v) = exp_m1(v) / v`, `ln_gamma_1p_ratio(x) = ln Gamma(1 + x) / x` (zeta series for `|x| <= 1/4`), `gamma_variance_ratio(xi)` (the series of `ln Gamma(1 - 2 xi) - 2 ln Gamma(1 - xi)`, one sign, no cancellation); outside `|x| <= 1/4` libm `lgamma`. So `xi = 0` and `xi = 1e-12` give the Gumbel and exponential values to full accuracy; the textbook forms fail the fixture rows (`tests/replay_guard.rs` holds two such tests). |
| C6 | Samples: the unbiased probability-weighted moments as one weighted sum per L-moment (`crate::sample::pwm_weights`, `l_sums`); integer counts are carried as floats (no cast; exact below `2^24` values in `f32`). |
| C7 | Solvers, no allocation, written by the rows that first need them: `crate::solve::solve_monotone` (Illinois with bisection, PWM row) and `crate::newton::newton_max` (Newton with Gaussian elimination, step halving and a gradient step, GPD maximum likelihood row; the GEV row uses it). The rules are in the stub docs of `src/pwm_fit.rs` and `src/gpd_mle.rs`. |
| C8 | One public module per row (`gpd`, `return_level`, `lmoments`, `pwm_fit`, `likelihood`, `threshold`, `gpd_mle`, `gev_mle`), declared in the seed, and the private `solve`, `newton`. A stub holds only its doc (row, signatures, spec name, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C9 | Accuracy. Each fixture row holds its bound: `abs(y - o) <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale = abs(o) + sum over the numeric arguments a of abs(a do/da)` + (functions of a sample) `sum over the data of abs(x_i do/dx_i)`: the error that a relative change of one eps in each input causes (the condition of the problem). The log density adds `abs(ln scale)`; the log-likelihood adds the sum of the magnitudes of its terms and of their conditions; a maximum likelihood fit takes `dtheta/dx_i` from the implicit function theorem at the solution. `k`: 16 for the closed forms, 64 for the functions with the gamma function (128 for the GEV L-moments: the L-skewness passes 0 near `xi = -0.3`) and for the sums of a sample, 256 for the log-likelihoods and the PWM fits, 1024 for the maximum likelihood fits. The `k` values are not measured by a float mirror; the seed functions meet them (`docs/validation-report.json`, made by the report row, gives the largest error of each function). |
| C10 | Fixtures: `tests/fixtures/values.tsv` and `values_f32.tsv` for all 27 functions, columns `function variant a1 a2 a3 a4 a5 error o o_dec scale k x`, and `samples.tsv` (9 samples of 25 to 200 `f32` values drawn with numpy PCG64 from GEV and GPD distributions, and 4 bad samples). Grids: shape -2, -1, -0.5, -0.1, +-1e-6, +-1e-12, 0, 0.1, 0.5, 1, 3; (loc, scale) (0, 1), (10, 2.5), (1e6, 1) (GPD (20, 4)); z from -3 to 100 (GPD -0.5 to 1e4 with 1e-8) and the support ends (1e-6 inside and outside); p 0, 1e-300, 1e-10 to 1 - 1e-10, 1 - 2^-53, 1; moment shapes -2 to 2 with +-1e-4, +-1e-8, +-1e-15 and both sides of the switch 1/4; periods 1 + 2^-20 to 1e8; rates 1, 0.05, 1e-3; error rows for every argument. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are the
definitions of the GEV and GPD distributions, their moments and L-moments, the unbiased
probability-weighted moments, the PWM estimators and the likelihood. Each spec cites Coles (2001) and the
papers of Hosking with `read: none` and no locator. No code of another extreme value library was read or
copied (`PROVENANCE.md`); scipy was called for values only.

| Route | What | Where |
|---|---|---|
| O | The closed form of each function in mpmath at 60 digits; the sample L-moments in exact rational arithmetic; the PWM shape by 400 bisection steps; the maximum likelihood estimate by a damped Newton iteration on the score in mpmath (numeric derivatives at 50 digits, stop at a step below `1e-38`) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the derivative of the distribution or survival function (density, log density); one Newton step of the closed-form quantile function (distribution and survival functions: an inverse route); one Newton step of the distribution function (quantile, return levels); the quantile integrals `int Q(p) w(p) dp` (moments, distribution L-moments, GPD mean excess); the U-statistic forms of `l2` and `l3` in exact rationals (sample L-moments, PWM fits) and a second root solver; a second maximum likelihood solve from another start. The generator stops when O and S differ by more than `1e-20 scale` | the generator only |
| X | scipy 1.18.1 in float64: `genextreme` and `genpareto` (`pdf`, `logpdf`, `cdf`, `sf`, `ppf`, `isf`, `mean`, `var`, `fit`), `stats.lmoment`; numpy for the mean excess. A coarse check: a value farther than `1e-6 scale` from `o` is dropped | the `x` column |
| P | Properties in the test files: `cdf + sf = 1`, quantile round trips, `pdf = exp(ln_pdf)`, monotonic distribution functions, continuity at shape 0, location and scale rules, the reflection of a sample, `f32` agrees with `f64` | the test files |

Hard cases in the fixtures: the shapes `+-1e-12`, `+-1e-6` (distribution functions, quantiles, return
levels) and `+-1e-8`, `+-1e-15` (moments, L-moments), where the textbook forms lose their digits; the
location 1e6 with scale 1 (the difference `x - loc`); points `1e-6` inside the ends of the support; `p` at
`1e-300` and `1 - 2^-53`; the upper tail of the survival function (Gumbel `z = 100`); the two sides of the
series switch at `|shape| = 1/4`; samples whose PWM shape is near 0 (`gev_c`, `gpd_c`: about 6e-9 and
5e-9), a bounded sample (`gev_b`, `gpd_b`), a heavy tail with few values (`gev_d`, `gpd_d`) and a location
far from 0 (`gev_far`, loc 1e4, scale 0.5). Each `f32` row is computed at its own rounded inputs; a value
above the `f32` range is a `NoValue` row; a value below the smallest normal value is not written.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, the method constants or `tests/common/`. The
tolerances of the stub functions are set from the condition of the problem (design point C9), not from the
code of the row. If a row cannot meet a tolerance with a correct method, the author does not change the
fixture and writes in the commit message: the function, the fixture rows (variant, arguments), the largest
measured error in units of the fixture bound, and the method used. The owner then decides on a new
generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, helpers, `gev`, `moments`, `sample`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| GPD-DISTRIBUTION | `gpd`: 5 functions | - | done |
| RETURN-LEVELS | `return_level`: 2 functions | - | done |
| DISTRIBUTION-L-MOMENTS | `lmoments`: 2 functions | - | done |
| PWM-FITS | `pwm_fit`: 2 functions, and `solve` | - | done |
| LOG-LIKELIHOOD | `likelihood`: 2 functions | - | done |
| MEAN-EXCESS | `threshold`: 2 functions | - | done |
| GPD-MLE-AND-NEWTON | `gpd_mle`: 1 function, and `newton` | - | done |
| GEV-MLE | `gev_mle`: 1 function | PWM fits, GPD maximum likelihood | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for 31 functions in f64 and f32, stateless error codes, error details, generated header, C smoke test, no_std builds, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| WASM-1 to -5 | WebAssembly module `wasm/`, private JavaScript wrapper and declarations, fixture replay with native bits, gate-checked Node example, docs/wasm.md | C-LIBRARY-1 to -7 | done |
| PYTHON-1 to -4 | Python ctypes package, f64 and f32 calls, fixture and thread replay, checked example, docs/python.md | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file (and its own solver file) and spec file and creates its
own test file, so the seven rows without a dependency run in parallel without conflicts.

## Not measured or not done

- The tolerance factors `k` remain set by rule (design point C9). All 27 implemented functions meet
  their fixture bounds for f64 and f32; `docs/validation-report.json` records the measured worst errors.
  The fixture tests and `tests/replay_guard.rs` check replay and rejection of broken values. This is
  fixture coverage, not an exhaustive error bound over the input domain.
- The maximum likelihood fixtures come from five GEV and four GPD samples; scipy's `fit` values are a coarse
  route X (most are dropped by the `1e-6 scale` rule: the optimizer of scipy stops earlier).
- No comparison with Coles' worked examples or with an R package (not read; the R packages of the field
  are GPL). Nothing was downloaded.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The generator takes about 2 minutes with 8 processes (mpmath at 60 digits; the maximum likelihood
  oracle and the quadratures take the most time). The quadrature route S of the moments and of the
  distribution L-moments runs only at location 0 and scale 1 (the other rows enter affinely).
- Speed is not measured.
