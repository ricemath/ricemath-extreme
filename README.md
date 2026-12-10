# ricemath-extreme

This crate calculates extreme value statistics in Rust.
It is for engineers and scientists who study rare high values, such as floods, wind speeds or loads.
It gives the generalized extreme value (GEV) distribution for block maxima.
It gives the generalized Pareto distribution (GPD) for threshold exceedances.
It also gives return levels in data units, Hosking probability-weighted moments (PWM, the L-moment method) and maximum likelihood fits.

- `no_std`: the default feature is `std`, and you can disable it.
- No allocation: the crate allocates nothing.
- No unsafe code: the crate forbids unsafe code.
- `f32` and `f64`: the sealed `Float` trait supports only these two types.
- All transcendental math goes through `libm`.

## Install

```sh
cargo add ricemath-extreme
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-extreme = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example calculates the level that a block maximum exceeds with probability `1 / period`.
If each block is one year, the period counts years.
The level keeps the unit of the data.
The example uses the public crate root and runs in [tests/doc_examples.rs](tests/doc_examples.rs).
Put it in a function that returns `Result<(), ricemath_extreme::Error>`:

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

## What you can calculate

- [Compute GEV and GPD densities, probabilities, and quantiles](docs/guide/gev-gpd-probabilities-and-quantiles.md).
- [Compute return levels from return periods](docs/guide/return-levels-from-return-periods.md).
- [Compute means, variances, and sample or distribution L-moments](docs/guide/moments-and-l-moments.md).
- [Fit GEV and GPD parameters with PWM or maximum likelihood](docs/guide/fit-gev-gpd-parameters.md).
- [Compute mean excess to assess a threshold](docs/guide/mean-excess-for-threshold-selection.md).

To choose a page, use the [guide index and “Which function do I need?” map](docs/guide/index.md).
The function table below shows the full API.

## Find a function

[src/lib.rs](src/lib.rs) re-exports every function below.
All functions return `Result<_, Error>`.
`U` is the data unit of the caller. The crate does no unit conversion.
`x`, `loc`, `scale`, `threshold`, `level` and sample values have the unit `U`.
`shape` (`xi`), the probability `p` and the exceedance rate `rate` are dimensionless.
`period` is a dimensionless count of blocks or of observations, as the table shows.
`Params` contains `loc` and `scale` in `U`, and a dimensionless `shape`.
`LMoments` contains `l1`, `l2` and `l3` in `U`, and the dimensionless L-skewness `t3`.
Log densities use the density in the unit `1/U`. If you change the unit, their values change.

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
For the GPD, `loc` is the known threshold. The fitted `Params.loc` keeps that threshold.

## Check errors and input rules

Every numeric input must be finite. Scale must be positive. Probabilities must be in `[0, 1]`.
The functions check inputs in signature order. [Error](src/error.rs) is a non-exhaustive enum:

- `InvalidInput { name, reason }`: a non-finite argument, an incorrect scale or probability, an incorrect period or rate, too few observations, unsorted PWM or L-moment data, or GPD fit data below the threshold.
- `NoValue { reason }`: the inputs are valid, but no finite result exists. Examples are overflow, unbounded quantile endpoints, log densities or likelihood observations outside support, divergent moments, and degenerate fits or L-moments. Mean excess also returns this when no sample value is above the threshold, or when the GPD conditioning level reaches its upper end. A GPD return level below its threshold (`period * rate < 1`) has no value.
- `NoConvergence { reason }`: an iterative solver reaches its step limit before it meets its stop rule.

With `z = (x - loc) / scale`, support requires `1 + xi * z > 0`. The GPD also requires `z >= 0`.
Outside support, densities return zero and log densities return `NoValue`. CDF and SF return zero or one, as applicable.
For constant data, sample L-moments and maximum likelihood fits return `NoValue`.
PWM fits require a positive sample L-scale. GEV PWM also needs a shape root, and GPD PWM needs shape < 1.
The caller selects the threshold. Mean excess is only a diagnostic.

Use a suffix such as `100.0_f32` or `100.0_f64` to select the number type.

## Understand accuracy and validation

The [validation report](docs/validation-report.json) covers 27 functions.
For f64, it has 5,909 value rows and 924 error rows. For f32, it has 5,728 value rows and 1,042 error rows. All expected errors match.
Route O checks reference values from mpmath at 60 digits. Sample L-moments use exact rational arithmetic.
An independent route S cross-checks the oracle.
Route X has 5,210 f64 and 5,026 f32 comparison rows from scipy and numpy float64.
Distribution L-moments, PWM fits and GPD mean excess use route S instead.
Route P checks identities and properties in Rust tests. The report does not count these tests or the route S calculations separately.
`worst` is the absolute oracle error divided by machine epsilon and the condition scale from [PLAN.md, C9](PLAN.md#design-points). Each fixture sets its factor `k`.
These are measured fixture results, not error bounds over the full input domain. Speed is not measured.

Per-function rustdoc evaluation links describe f32 and f64 arithmetic, units and provenance.
The [scope ledger](docs/sverif/expansion.md) shows which additions are implemented and which are excluded.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`python/pyrmathextreme`, through ctypes).
Its PyPI package name is `pyrmathextreme` (platform wheels with the C library inside).
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains the C library for C (`capi/`, 31 functions with the bits of the Rust result, `unsafe` only at the C boundary).
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

Status: complete, not yet published.

The repository of this crate also contains a binding over a WebAssembly module for JavaScript, in f64 and f32.
Install from npm: `npm install @ricemath/extreme`.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `extreme`, standard library only).
Install: `go get ricemath.com/extreme@latest`. Documentation: https://pkg.go.dev/ricemath.com/extreme
Status: complete, not yet published.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl, through FFI::Platypus.
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel, as an Office add-in.
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows, as an XLL add-in.
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through a MEX gateway.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) and the [provenance record](PROVENANCE.md) record these sources.
The formulas come from mathematical definitions. No source text was read for the seed.

- Coles, S. (2001), *An Introduction to Statistical Modeling of Extreme Values*. Springer. `read: none`; locator: `missing`.
- Hosking, J. R. M., Wallis, J. R. and Wood, E. F. (1985), *Estimation of the generalized extreme-value distribution by the method of probability-weighted moments*. Technometrics 27. `read: none`; locator: `missing`.
- Hosking, J. R. M. and Wallis, J. R. (1987), *Parameter and quantile estimation for the generalized Pareto distribution*. Technometrics 29. `read: none`; locator: `missing`.
- Hosking, J. R. M. (1990), *L-moments: analysis and estimation of distributions using linear combinations of order statistics*. J. R. Statist. Soc. B 52. `read: none`; locator: `missing`.
- mpmath 1.4.1, numpy 2.5.5, and scipy 1.18.1 (BSD-3-Clause): oracle and comparison values only; source code not read. Specs record scipy/numpy citations as `read: none`, with locator `route X values only; source not read`.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE) for third-party material.
