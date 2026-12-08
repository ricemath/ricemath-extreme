# ricemath-extreme

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 19:03:32 UTC
Development branch: `dev-002`
Commits main..dev-002: 28
Commits to the 500 close: 472

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 113 | 1 | 1 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `EXTREME-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW`

Last cycle close: dev-001 → dev-002 at 2026-12-05 03:45:19 UTC
<!-- factory-progress:end -->

Extreme value statistics in Rust for engineers and scientists: generalized extreme value (GEV) block maxima and generalized Pareto (GPD) threshold exceedances, return levels in data units, Hosking probability-weighted moments (PWM, the L-moment method), and maximum likelihood fits.

## What you can compute

- [Compute GEV and GPD densities, probabilities, and quantiles](docs/guide/gev-gpd-probabilities-and-quantiles.md).
- [Compute return levels from return periods](docs/guide/return-levels-from-return-periods.md).
- [Compute means, variances, and sample or distribution L-moments](docs/guide/moments-and-l-moments.md).
- [Fit GEV and GPD parameters with PWM or maximum likelihood](docs/guide/fit-gev-gpd-parameters.md).
- [Compute mean excess to assess a threshold](docs/guide/mean-excess-for-threshold-selection.md).

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a page.
The function index below covers the implemented API.

## Install and compute a return level

Version 0.1.0 is prepared but not published; `publish = false` remains set.
Use a local checkout now, with `path` pointing to that checkout in your Cargo dependencies:

```toml
[dependencies]
ricemath-extreme = { version = "0.1.0", path = "../ricemath-extreme" }
```

Compute the level exceeded with probability `1 / period` per block.
If each block represents one year, the period counts years; the returned level keeps the data unit.
This example uses the public crate root and runs in [tests/doc_examples.rs](tests/doc_examples.rs).
In a function returning `Result<(), ricemath_extreme::Error>`:

```rust
use ricemath_extreme::{gev_return_level, gev_sf};
// Block maxima, in the same unit as loc and scale.
let period = 100.0_f64;
let loc = 10.0;
let scale = 2.0;
let shape = 0.1;
let level = gev_return_level(period, loc, scale, shape)?;
let exceedance = gev_sf(level, loc, scale, shape)?;
assert!((exceedance * period - 1.0).abs() < 1e-12);
assert!(level > loc);
```

## Find a function

Every function below is re-exported by [src/lib.rs](src/lib.rs).
All return `Result<_, Error>`. `U` denotes the caller's data unit; the crate performs no unit conversion.
`x`, `loc`, `scale`, `threshold`, `level`, and sample values have unit `U`.
`shape` (`xi`), probability `p`, and exceedance rate `rate` are dimensionless.
`period` is a dimensionless count of blocks or observations, as indicated.
`Params` contains `loc` and `scale` in `U`, and dimensionless `shape`.
`LMoments` contains `l1`, `l2`, `l3` in `U`, and dimensionless L-skewness `t3`.
Log densities use the numerical density in the chosen unit `1/U`; changing units changes their values.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `gev_cdf` | Cumulative probability (dimensionless) | x, loc, scale (U); shape (dimensionless) | GEV: Lower-tail probability. |
| `gev_fit_mle` | Params (U; shape dimensionless) | data (U) | GEV: Maximum likelihood; at least 3 values, any order. |
| `gev_fit_pwm` | Params (U; shape dimensionless) | sorted data (U) | GEV: Hosking PWM / L-moment method; at least 3 values. |
| `gev_l_moments` | LMoments (U; t3 dimensionless) | loc, scale (U); shape (dimensionless) | GEV: Finite only for shape < 1. |
| `gev_ln_pdf` | Log density (ln of density in 1/U) | x, loc, scale (U); shape (dimensionless) | GEV: NoValue outside support. |
| `gev_log_likelihood` | Sum of log densities (ln of densities in 1/U) | data, loc, scale (U); shape (dimensionless) | GEV: At least 1 value, any order; support required. |
| `gev_mean` | Mean (U) | loc, scale (U); shape (dimensionless) | GEV: Finite only for shape < 1. |
| `gev_pdf` | Density (1/U) | x, loc, scale (U); shape (dimensionless) | GEV: Zero outside support. |
| `gev_quantile` | Quantile (U) | p (dimensionless); loc, scale (U); shape (dimensionless) | GEV: Unbounded endpoints return NoValue. |
| `gev_return_level` | Return level (U) | period (blocks); loc, scale (U); shape (dimensionless) | Exceedance probability 1 / period; period > 1. |
| `gev_sf` | Survival probability (dimensionless) | x, loc, scale (U); shape (dimensionless) | GEV: Compute the upper tail directly. |
| `gev_variance` | Variance (U²) | loc, scale (U); shape (dimensionless) | GEV: Finite only for shape < 1/2. |
| `gpd_cdf` | Cumulative probability (dimensionless) | x, loc, scale (U); shape (dimensionless) | GPD: Lower-tail probability. |
| `gpd_fit_mle` | Params (U; shape dimensionless) | data (U); threshold (U) | GPD: Maximum likelihood; at least 3 values, any order. |
| `gpd_fit_pwm` | Params (U; shape dimensionless) | sorted data (U); threshold (U) | GPD: Hosking PWM / L-moment method; at least 3 values. |
| `gpd_l_moments` | LMoments (U; t3 dimensionless) | loc, scale (U); shape (dimensionless) | GPD: Finite only for shape < 1. |
| `gpd_ln_pdf` | Log density (ln of density in 1/U) | x, loc, scale (U); shape (dimensionless) | GPD: NoValue outside support. |
| `gpd_log_likelihood` | Sum of log densities (ln of densities in 1/U) | data, loc, scale (U); shape (dimensionless) | GPD: At least 1 value, any order; support required. |
| `gpd_mean` | Mean (U) | loc, scale (U); shape (dimensionless) | GPD: Finite only for shape < 1. |
| `gpd_mean_excess` | Conditional mean excess (U) | level, threshold, scale (U); shape (dimensionless) | Mean residual life; level >= threshold, shape < 1. |
| `gpd_pdf` | Density (1/U) | x, loc, scale (U); shape (dimensionless) | GPD: Zero outside support. |
| `gpd_quantile` | Quantile (U) | p (dimensionless); loc, scale (U); shape (dimensionless) | GPD: Unbounded endpoints return NoValue. |
| `gpd_return_level` | Return level (U) | period (observations), rate (dimensionless); threshold, scale (U); shape (dimensionless) | Requires period > 0, 0 < rate <= 1, period * rate >= 1. |
| `gpd_sf` | Survival probability (dimensionless) | x, loc, scale (U); shape (dimensionless) | GPD: Compute the upper tail directly. |
| `gpd_variance` | Variance (U²) | loc, scale (U); shape (dimensionless) | GPD: Finite only for shape < 1/2. |
| `mean_excess` | Sample mean excess (U) | data, threshold (U) | Mean of x - threshold for x > threshold; any order. |
| `sample_l_moments` | LMoments (U; t3 dimensionless) | sorted data (U) | Unbiased sample L-moments; at least 3 values. |

The shape follows Coles: `xi > 0` gives a heavy upper tail.
At `xi = 0`, the GEV is Gumbel and the GPD is exponential.
For scipy comparisons, `genextreme` uses `c = -xi` and `genpareto` uses `c = xi`.
For the GPD, `loc` is the known threshold; fitted `Params.loc` keeps that threshold.

## Check errors and input rules

Every numeric input must be finite. Scale must be positive; probabilities must lie in `[0, 1]`.
Inputs are checked in signature order. [Error](src/error.rs) is a non-exhaustive enum:

- `InvalidInput { name, reason }`: a non-finite argument, invalid scale or probability, invalid period or rate, too few observations, unsorted PWM/L-moment data, or GPD fit data below the threshold.
- `NoValue { reason }`: valid inputs with no finite result, including overflow, unbounded quantile endpoints, log densities or likelihood observations outside support, divergent moments, and degenerate fits or L-moments. Mean excess also returns this when no sample value exceeds the threshold, or the GPD conditioning level reaches its upper end. A GPD return level below its threshold (`period * rate < 1`) has no value.
- `NoConvergence { reason }`: an iterative solver reaches its step limit before meeting its stop rule.

With `z = (x - loc) / scale`, support requires `1 + xi * z > 0`; GPD also requires `z >= 0`.
Outside support, densities return zero, log densities return `NoValue`, and CDF/SF return the appropriate zero or one.
For constant data, sample L-moments and maximum likelihood fits return `NoValue`.
PWM fits require positive sample L-scale; GEV PWM also needs a shape root and GPD PWM needs shape < 1.
Threshold selection stays with the caller; mean excess is a diagnostic.

The sealed `Float` trait supports only `f32` and `f64`. Use a suffix such as `100.0_f32` or `100.0_f64` to select the type.
The crate allocates nothing and forbids unsafe code. All transcendental math goes through `libm`.
For `no_std`, set `default-features = false` on the dependency above. The default feature is `std`.

## Understand accuracy and validation

The [validation report](docs/validation-report.json) covers 27 functions: f64 has 5,909 value rows and 924 error rows; f32 has 5,728 value rows and 1,042 error rows, all expected errors matched.
Route O checks reference values from mpmath at 60 digits (sample L-moments use exact rational arithmetic); independent route S cross-checks the oracle.
Route X has 5,210 f64 and 5,026 f32 comparison rows from scipy/numpy float64; distribution L-moments, PWM fits, and GPD mean excess use route S instead.
Route P checks identities and properties in Rust tests; the report does not count these tests or route S calculations separately.
`worst` measures absolute oracle error divided by machine epsilon and the condition scale from [PLAN.md, C9](PLAN.md#design-points); each fixture sets its factor `k`.
These are measured fixture results, not exhaustive error bounds over the input domain; speed is not measured.

## C library

The C library `capi/` exposes the 31 functions listed in [docs/c-api.md](docs/c-api.md) to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
The C library is not published.

A pure Go port of every function is in `go/` (package `extreme`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A Perl binding in `perl/` calls the C library through FFI::Platypus; it is not on CPAN, see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
## JavaScript and WebAssembly

The private JavaScript wrapper calls the WebAssembly module from Node or a browser in f64 and f32.
It is not published; see [docs/wasm.md](docs/wasm.md) for build steps, usage rules and a gate-checked Node example.

## Python

The local `python/pyrmathextreme` package calls the C library through ctypes.
Its PyPI package name is `pyrmathextreme` (platform wheels with the C library inside).
It is not published; see [docs/python.md](docs/python.md) for setup, the API and a checked example.

## Citations and licence

The [specs](spec/) and [provenance record](PROVENANCE.md) record these sources.
The formulas were written from mathematical definitions; no source text was read for the seed.

- Coles, S. (2001), *An Introduction to Statistical Modeling of Extreme Values*. Springer. `read: none`; locator: `missing`.
- Hosking, J. R. M., Wallis, J. R. and Wood, E. F. (1985), *Estimation of the generalized extreme-value distribution by the method of probability-weighted moments*. Technometrics 27. `read: none`; locator: `missing`.
- Hosking, J. R. M. and Wallis, J. R. (1987), *Parameter and quantile estimation for the generalized Pareto distribution*. Technometrics 29. `read: none`; locator: `missing`.
- Hosking, J. R. M. (1990), *L-moments: analysis and estimation of distributions using linear combinations of order statistics*. J. R. Statist. Soc. B 52. `read: none`; locator: `missing`.
- mpmath 1.4.1, numpy 2.5.5, and scipy 1.18.1 (BSD-3-Clause): oracle and comparison values only; source code not read. Specs record scipy/numpy citations as `read: none`, with locator `route X values only; source not read`.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE) for third-party material.
Development cycle dev-002 starts from main commit 67343da1556b0de3d37c4072d55a870f57030c96.

Per-function rustdoc evaluation links describe f32/f64 arithmetic, units and provenance; the [scope ledger](docs/sverif/expansion.md) distinguishes implemented additions from exclusions.
