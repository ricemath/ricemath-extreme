# ricemath-extreme

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Ada: a native Ada 2022 port in `ada/`, not in the Alire index yet; build it from the source. Some Ada calls (the GEV and GPD, moments, return level and threshold packages) need the C library; the Ada page names them and the link line. See [the Ada page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md).

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

`ricemath-extreme` is a Rust crate. It calculates extreme value statistics for engineers and scientists who study rare high values, such as floods, wind speeds or loads.

- It gives the generalized extreme value (GEV) distribution for block maxima.
- It gives the generalized Pareto distribution (GPD) for threshold exceedances.
- It gives return levels in data units.
- It gives Hosking probability-weighted moments (PWM, the L-moment method) and maximum likelihood fits.
- `no_std`: the default feature is `std`, and you can disable it.
- No allocation: the crate allocates nothing.
- The default build forbids unsafe code. The optional SIMD kernels use checked intrinsics.
- `f32` and `f64`: the sealed `Float` trait supports only these two types.
- All transcendental math goes through `libm`.

## Install

See [worked examples](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/examples.md) for planning cases with return levels and rainfall thresholds.

Run this command in your project:

```sh
cargo add ricemath-extreme
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-extreme = "0.1"
```

- The crate needs Rust 1.85 or later (edition 2024).
- The crate has no code for one platform only. It builds for each target that Rust supports, also for targets without the standard library.
- For `no_std`, set `default-features = false` on the dependency.
- The crate depends on `libm` for transcendental functions and `ricemath-core` for shared measured-number types.

Import the functions from the crate root:

```rust
use ricemath_extreme::{gev_return_level, gev_sf};
```

### Optional SIMD batches

Enable the feature in your dependency:

```toml
ricemath-extreme = { version = "0.1", features = ["simd"] }
```

The `simd` feature is off by default.
It selects vector kernels for `batch::gpd_mean_batch`, `batch::gpd_variance_batch` and
`batch::gpd_mean_excess_batch` on supported processors.
These functions use AVX2 on x86-64 with `std`, or NEON on ARM64. On x86-64 the f32 variance batch uses the scalar kernel, because AVX2 was not faster there; the other kernels were faster than the plain loop in the measurements of `docs/benchmarks.md`.
Other targets use the scalar kernel. Without `std`, x86-64 uses the scalar kernel.
Each result has the same bits as its scalar function. Lane errors are also the same.
The feature does not change scalar calls.
See [the measured timings and repeat command](https://github.com/ricemath/ricemath-extreme/blob/main/docs/benchmarks.md).

### Use the library from other languages

- Python: `pip install pyrmathextreme` (PyPI). See [the Python page](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md).
- JavaScript and TypeScript: `npm install @ricemath/extreme` (npm). See [the JavaScript page](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md).
- Go: install with `go get ricemath.com/extreme@v0.1.2`. To build from a checkout, run `cargo build --release -p ricemath-extreme-capi` and then `cd go && go test ./cgo/`. See [the Go page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/go.md).
- C: no package. Build from a checkout with `cargo build --release -p ricemath-extreme-capi`. See [the C page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md).
- Perl: install with `cpanm Math::RiceMath::Extreme`. See [the Perl page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md).
- MATLAB and Octave: no package. Build from a checkout. See [the MATLAB page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md).
- Excel: no package. Build from a checkout. See [the Excel page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md).

## Quick start

Put each example in a function that returns `Result<(), ricemath_extreme::Error>`, and call it from `main`.
The `?` sign passes an error to the caller.

This example calculates the level that a block maximum exceeds with probability `1 / period`.
If each block is one year, the period counts years.
The level keeps the unit of the data.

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
println!("100-block return level: {level:.4}");
println!("exceedance probability: {exceedance:.4}");
```

```text
100-block return level: 21.6820
exceedance probability: 0.0100
```

This example shows an error. The period must be above 1, so the call gives `Error::InvalidInput`.

```rust
use ricemath_extreme::{Error, gev_return_level};
// A return period of 0.5 blocks has no meaning: the period must be
// above 1.
match gev_return_level(0.5_f64, 10.0, 2.0, 0.1) {
    Ok(level) => println!("return level: {level}"),
    Err(Error::InvalidInput { name, reason }) => {
        println!("bad input {name}: {reason}");
    }
    Err(error) => return Err(error.into()),
}
```

```text
bad input period: must be finite and greater than 1
```

## Functions

The [bibliography](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/bibliography.md) names the source of each function.

### Guides by task

- [Compute GEV and GPD densities, probabilities, and quantiles](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/gev-gpd-probabilities-and-quantiles.md).
- [Compute return levels from return periods](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/return-levels-from-return-periods.md).
- [Compute means, variances, and sample or distribution L-moments](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/moments-and-l-moments.md).
- [Fit GEV and GPD parameters with PWM or maximum likelihood](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/fit-gev-gpd-parameters.md).
- [Compute mean excess to assess a threshold](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/mean-excess-for-threshold-selection.md).

To choose a page, use the [guide index and "Which function do I need?" map](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/index.md).

### Index of functions

[src/lib.rs](https://github.com/ricemath/ricemath-extreme/blob/main/src/lib.rs) re-exports every function below.
All functions return `Result<_, Error>`.
`U` is the data unit of the caller. The crate does no unit conversion.
`x`, `loc`, `scale`, `threshold`, `level` and sample values have the unit `U`.
`shape` (`xi`), the probability `p` and the exceedance rate `rate` are dimensionless.
`period` is a dimensionless count of blocks or of observations, as the table shows.
`Params` contains `loc` and `scale` in `U`, and a dimensionless `shape`.
`LMoments` contains `l1`, `l2` and `l3` in `U`, and the dimensionless L-skewness `t3`.
Log densities use the density in the unit `1/U`. If you change the unit, their values change.

- [`gev_cdf`](#gev_cdf): returns Cumulative probability (dimensionless); inputs x, loc, scale (U); shape (dimensionless). GEV: Lower-tail probability.
- [`gev_fit_mle`](#gev_fit_mle): returns Params (U; shape dimensionless); inputs data (U). GEV: Maximum likelihood; at least 3 values, any order.
- [`gev_fit_pwm`](#gev_fit_pwm): returns Params (U; shape dimensionless); inputs sorted data (U). GEV: Hosking PWM / L-moment method; at least 3 values.
- [`gev_l_moments`](#gev_l_moments): returns LMoments (U; t3 dimensionless); inputs loc, scale (U); shape (dimensionless). GEV: Finite only for shape < 1.
- [`gev_ln_pdf`](#gev_ln_pdf): returns Log density (ln of density in 1/U); inputs x, loc, scale (U); shape (dimensionless). GEV: NoValue outside support.
- [`gev_log_likelihood`](#gev_log_likelihood): returns Sum of log densities (ln of densities in 1/U); inputs data, loc, scale (U); shape (dimensionless). GEV: At least 1 value, any order; support required.
- [`gev_mean`](#gev_mean): returns Mean (U); inputs loc, scale (U); shape (dimensionless). GEV: Finite only for shape < 1.
- [`gev_pdf`](#gev_pdf): returns Density (1/U); inputs x, loc, scale (U); shape (dimensionless). GEV: Zero outside support.
- [`gev_quantile`](#gev_quantile): returns Quantile (U); inputs p (dimensionless); loc, scale (U); shape (dimensionless). GEV: Unbounded endpoints return NoValue.
- [`gev_return_level`](#gev_return_level): returns Return level (U); inputs period (blocks); loc, scale (U); shape (dimensionless). Exceedance probability 1 / period; period > 1.
- [`gev_sf`](#gev_sf): returns Survival probability (dimensionless); inputs x, loc, scale (U); shape (dimensionless). GEV: Compute the upper tail directly.
- [`gev_variance`](#gev_variance): returns Variance (U²); inputs loc, scale (U); shape (dimensionless). GEV: Finite only for shape < 1/2.
- [`gpd_cdf`](#gpd_cdf): returns Cumulative probability (dimensionless); inputs x, loc, scale (U); shape (dimensionless). GPD: Lower-tail probability.
- [`gpd_fit_mle`](#gpd_fit_mle): returns Params (U; shape dimensionless); inputs data (U); threshold (U). GPD: Maximum likelihood; at least 3 values, any order.
- [`gpd_fit_pwm`](#gpd_fit_pwm): returns Params (U; shape dimensionless); inputs sorted data (U); threshold (U). GPD: Hosking PWM / L-moment method; at least 3 values.
- [`gpd_l_moments`](#gpd_l_moments): returns LMoments (U; t3 dimensionless); inputs loc, scale (U); shape (dimensionless). GPD: Finite only for shape < 1.
- [`gpd_ln_pdf`](#gpd_ln_pdf): returns Log density (ln of density in 1/U); inputs x, loc, scale (U); shape (dimensionless). GPD: NoValue outside support.
- [`gpd_log_likelihood`](#gpd_log_likelihood): returns Sum of log densities (ln of densities in 1/U); inputs data, loc, scale (U); shape (dimensionless). GPD: At least 1 value, any order; support required.
- [`gpd_mean`](#gpd_mean): returns Mean (U); inputs loc, scale (U); shape (dimensionless). GPD: Finite only for shape < 1.
- [`gpd_mean_excess`](#gpd_mean_excess): returns Conditional mean excess (U); inputs level, threshold, scale (U); shape (dimensionless). Mean residual life; level >= threshold, shape < 1.
- [`gpd_pdf`](#gpd_pdf): returns Density (1/U); inputs x, loc, scale (U); shape (dimensionless). GPD: Zero outside support.
- [`gpd_quantile`](#gpd_quantile): returns Quantile (U); inputs p (dimensionless); loc, scale (U); shape (dimensionless). GPD: Unbounded endpoints return NoValue.
- [`gpd_return_level`](#gpd_return_level): returns Return level (U); inputs period (observations), rate (dimensionless); threshold, scale (U); shape (dimensionless). Requires period > 0, 0 < rate <= 1, period * rate >= 1.
- [`gpd_sf`](#gpd_sf): returns Survival probability (dimensionless); inputs x, loc, scale (U); shape (dimensionless). GPD: Compute the upper tail directly.
- [`gpd_variance`](#gpd_variance): returns Variance (U²); inputs loc, scale (U); shape (dimensionless). GPD: Finite only for shape < 1/2.
- [`mean_excess`](#mean_excess): returns Sample mean excess (U); inputs data, threshold (U). Mean of x - threshold for x > threshold; any order.
- [`sample_l_moments`](#sample_l_moments): returns LMoments (U; t3 dimensionless); inputs sorted data (U). Unbiased sample L-moments; at least 3 values.

The shape follows Coles: `xi > 0` gives a heavy upper tail.
At `xi = 0`, the GEV is Gumbel and the GPD is exponential.
For scipy comparisons, `genextreme` uses `c = -xi` and `genpareto` uses `c = xi`.
For the GPD, `loc` is the known threshold. The fitted `Params.loc` keeps that threshold.

### Words to know

- **Extreme value:** a very large (or very small) value in your data, such as the highest river level of a year.
- **Block maximum:** the largest value in a block of time, for example the highest level in one year.
- **Distribution:** a rule that tells how likely each value is. You can draw it as a curve.
- **GEV (generalised extreme value) distribution:** a curve for block maxima. It has three numbers: location, scale and shape.
- **GPD (generalised Pareto distribution):** a curve for the excesses above a high threshold. It has a threshold, a scale and a shape.
- **Location (`loc`):** where the curve sits on the number line. It uses the unit of your data.
- **Scale:** how wide the curve is. It uses the unit of your data and must be above 0.
- **Shape:** how heavy the tail is. A shape above 0 means very large values can happen. A shape below 0 means there is a top limit. A shape of 0 is the middle case.
- **Tail:** the far end of the curve, where the rare large values are.
- **Threshold:** a high value. For the GPD, only the data above it count.
- **Excess:** how far a value is above the threshold.
- **Density (PDF):** how tightly the probability is packed near a value.
- **Cumulative probability (CDF):** the chance that a value is at most `x`.
- **Survival probability (SF):** the chance that a value is above `x`. It is 1 minus the cumulative probability.
- **Quantile:** the value that has a given cumulative probability.
- **Return period:** the average time between events that pass a level. A 100-year level is passed once in 100 years, on average.
- **Return level:** the level that goes with a return period.
- **Rate:** the share of your observations that are above the threshold. It is above 0 and at most 1.
- **Log-likelihood:** a score of how well a curve fits your data. A higher score is a better fit.
- **L-moments:** a few numbers that sum up a sample. Odd large values disturb them less than they disturb the usual moments.
- **PWM (probability-weighted moments):** a way to fit a curve from the L-moments.
- **Maximum likelihood:** a way to fit a curve by looking for the numbers with the best log-likelihood score.
- **Mean excess:** the average of the excesses above a threshold. You use it to choose a threshold.
- **Sorted data:** values in ascending order, smallest first.

### `gev_pdf`

- **In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_pdf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when the result is too large for the number type. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_pdf;
let density = gev_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
println!("{density:.6}");
```

```text
0.119182
```

- **Method:** Evaluates the GEV density formula.

### `gev_ln_pdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_ln_pdf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The log of the density (no unit).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `x` is outside the range of the curve, because the density is 0 there. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_ln_pdf;
let score = gev_ln_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
println!("{score:.6}");
```

```text
-2.127102
```

- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### `gev_cdf`

- **In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_cdf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** A probability from 0 to 1.

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.

- **Example:**

```rust
use ricemath_extreme::gev_cdf;
let probability = gev_cdf(12.0_f64, 10.0, 2.0, 0.1)?;
println!("{probability:.6}");
```

```text
0.680081
```

- **Method:** Evaluates the GEV cumulative formula.

### `gev_sf`

- **In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_sf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** A probability from 0 to 1.

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.

- **Example:**

```rust
use ricemath_extreme::gev_sf;
let probability = gev_sf(18.0_f64, 10.0, 2.0, 0.1)?;
println!("{probability:.6}");
```

```text
0.033981
```

- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### `gev_quantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_quantile<T: Float>(
    p: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `p`: type `T`; unit: none. The cumulative probability. Limits: From 0 to 1, with 0 and 1 allowed.
- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The value (data unit) that a block maximum stays below with probability `p`.

- **Errors:**

- `Error::InvalidInput`: `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_quantile;
let value = gev_quantile(0.5_f64, 10.0, 2.0, 0.1)?;
println!("{value:.6}");
```

```text
10.746625
```

- **Method:** Inverts the GEV cumulative formula.

### `gpd_pdf`

- **In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_pdf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.

- **Example:**

```rust
use ricemath_extreme::gpd_pdf;
let density = gpd_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
println!("{density:.6}");
```

```text
0.175247
```

- **Method:** Evaluates the GPD density formula.

### `gpd_ln_pdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_ln_pdf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The log of the density (no unit).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `x` is outside the range of the curve, because the density is 0 there. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_ln_pdf;
let score = gpd_ln_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
println!("{score:.6}");
```

```text
-1.741559
```

- **Method:** Takes the log of the GPD density in one step.

### `gpd_cdf`

- **In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_cdf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.

- **Example:**

```rust
use ricemath_extreme::gpd_cdf;
let probability = gpd_cdf(12.0_f64, 10.0, 2.0, 0.1)?;
println!("{probability:.6}");
```

```text
0.614457
```

- **Method:** Evaluates the GPD cumulative formula.

### `gpd_sf`

- **In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_sf<T: Float>(
    x: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `x`: type `T`; unit: data unit. The value to look at. Limits: Finite.
- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.

- **Example:**

```rust
use ricemath_extreme::gpd_sf;
let probability = gpd_sf(18.0_f64, 10.0, 2.0, 0.1)?;
println!("{probability:.6}");
```

```text
0.034572
```

- **Method:** Evaluates the GPD survival formula.

### `gpd_quantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_quantile<T: Float>(
    p: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `p`: type `T`; unit: none. The cumulative probability. Limits: From 0 to 1, with 0 and 1 allowed.
- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The value (data unit) that an excess stays below with probability `p`.

- **Errors:**

- `Error::InvalidInput`: `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `p` is 1 and the curve has no top limit (shape of 0 or above). The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_quantile;
let value = gpd_quantile(0.9_f64, 10.0, 2.0, 0.1)?;
println!("{value:.6}");
```

```text
15.178508
```

- **Method:** Inverts the GPD cumulative formula.

### `gev_mean`

- **In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_mean<T: Float>(
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite, below 1.

- **Result:** The mean (data unit).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `shape` is 1 or above, because the mean is then infinite. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_mean;
let mean = gev_mean(10.0_f64, 2.0, 0.1)?;
println!("{mean:.6}");
```

```text
11.372574
```

- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### `gev_variance`

- **In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_variance<T: Float>(
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite, below 1/2.

- **Result:** The variance (data unit squared).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `shape` is 1/2 or above, because the variance is then infinite. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_variance;
let variance = gev_variance(10.0_f64, 2.0, 0.1)?;
println!("{variance:.6}");
```

```text
8.904964
```

- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### `gpd_mean`

- **In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_mean<T: Float>(
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite, below 1.

- **Result:** The mean (data unit).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `shape` is 1 or above, because the mean is then infinite. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_mean;
let mean = gpd_mean(10.0_f64, 2.0, 0.1)?;
println!("{mean:.6}");
```

```text
12.222222
```

- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### `gpd_variance`

- **In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_variance<T: Float>(
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite, below 1/2.

- **Result:** The variance (data unit squared).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `shape` is 1/2 or above, because the variance is then infinite. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_variance;
let variance = gpd_variance(10.0_f64, 2.0, 0.1)?;
println!("{variance:.6}");
```

```text
6.172840
```

- **Method:** Evaluates the closed formula for the GPD variance.

### `gev_l_moments`

- **In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_l_moments<T: Float>(
    loc: T,
    scale: T,
    shape: T,
) -> Result<LMoments<T>, Error>
```

- **Inputs:**

- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite, below 1.

- **Result:** The four L-moment fields, in data units except `t3`.

`LMoments<T>` has four public fields:

- `l1`: type `T`; unit: data unit. The first L-moment, which is the mean.
- `l2`: type `T`; unit: data unit. The second L-moment, which is the L-scale. It is above 0.
- `l3`: type `T`; unit: data unit. The third L-moment.
- `t3`: type `T`; unit: none. The L-skewness, between -1 and 1.

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `shape` is 1 or above, because the L-moments are then infinite. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_l_moments;
let moments = gev_l_moments(10.0_f64, 2.0, 0.1)?;
println!(
    "l1={:.4} l2={:.4} l3={:.4} t3={:.4}",
    moments.l1, moments.l2, moments.l3, moments.t3
);
```

```text
l1=11.3726 l2=1.5340 l3=0.3618 t3=0.2358
```

- **Method:** Evaluates the closed formulas for the GEV L-moments.

### `gpd_l_moments`

- **In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_l_moments<T: Float>(
    loc: T,
    scale: T,
    shape: T,
) -> Result<LMoments<T>, Error>
```

- **Inputs:**

- `loc`: type `T`; unit: data unit. The threshold. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite, below 1.

- **Result:** The four L-moment fields, in data units except `t3`.

The fields of `LMoments<T>` are in the section of [`gev_l_moments`](#gev_l_moments).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, or `scale` is 0 or below. Correct the input that the error names.
- `Error::NoValue`: the call fails when `shape` is 1 or above, because the L-moments are then infinite. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_l_moments;
let moments = gpd_l_moments(10.0_f64, 2.0, 0.1)?;
println!(
    "l1={:.4} l2={:.4} l3={:.4} t3={:.4}",
    moments.l1, moments.l2, moments.l3, moments.t3
);
```

```text
l1=12.2222 l2=1.1696 l3=0.4436 t3=0.3793
```

- **Method:** Evaluates the closed formulas for the GPD L-moments.

### `sample_l_moments`

- **In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn sample_l_moments<T: Float>(
    data: &[T],
) -> Result<LMoments<T>, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your sample, in ascending order. Limits: At least 3 values, all finite.

- **Result:** The four L-moment fields.

The fields of `LMoments<T>` are in the section of [`gev_l_moments`](#gev_l_moments).

- **Errors:**

- `Error::InvalidInput`: `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. Correct the input that the error names.
- `Error::NoValue`: the call fails when all values are equal. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::sample_l_moments;
// Yearly maximum river levels in metres, in ascending order.
let data = [
    8.1_f64, 9.0, 9.4, 9.9, 10.3, 10.8, 11.2, 11.9, 12.7, 13.8, 15.6,
    18.9,
];
let moments = sample_l_moments(&data)?;
println!(
    "l1={:.4} l2={:.4} l3={:.4} t3={:.4}",
    moments.l1, moments.l2, moments.l3, moments.t3
);
```

```text
l1=11.8000 l2=1.7288 l3=0.4927 t3=0.2850
```

- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### `gev_fit_pwm`

- **In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_fit_pwm<T: Float>(data: &[T]) -> Result<Params<T>, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your block maxima, in ascending order. Limits: At least 3 values, all finite.

- **Result:** The fitted `loc`, `scale` and `shape`.

`Params<T>` has three public fields:

- `loc`: type `T`; unit: data unit. The location. For a GPD it is the threshold.
- `scale`: type `T`; unit: data unit. The scale. It is above 0.
- `shape`: type `T`; unit: none. The shape `xi`.

- **Errors:**

- `Error::InvalidInput`: `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. Correct the input that the error names.
- `Error::NoValue`: the call fails when the spread of the data is 0, or when the fit has no solution. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_fit_pwm;
// Yearly maximum river levels in metres, in ascending order.
let data = [
    8.1_f64, 9.0, 9.4, 9.9, 10.3, 10.8, 11.2, 11.9, 12.7, 13.8, 15.6,
    18.9,
];
let fit = gev_fit_pwm(&data)?;
println!(
    "loc={:.4} scale={:.4} shape={:.4}",
    fit.loc, fit.scale, fit.shape
);
```

```text
loc=10.1850 scale=2.0718 shape=0.1715
```

- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### `gpd_fit_pwm`

- **In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_fit_pwm<T: Float>(
    data: &[T],
    threshold: T,
) -> Result<Params<T>, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your values, in ascending order. Limits: At least 3 values, all finite and all at least the threshold.
- `threshold`: type `T`; unit: data unit. The high value that you chose. Limits: Finite.

- **Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

The fields of `Params<T>` are in the section of [`gev_fit_pwm`](#gev_fit_pwm).

- **Errors:**

- `Error::InvalidInput`: `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. Correct the input that the error names.
- `Error::NoValue`: the call fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_fit_pwm;
// Rainfall in mm that passed the threshold of 10 mm, in ascending
// order.
let data = [10.4_f64, 10.9, 11.5, 12.2, 13.1, 14.3, 16.0, 19.2];
let fit = gpd_fit_pwm(&data, 10.0)?;
println!(
    "loc={:.4} scale={:.4} shape={:.4}",
    fit.loc, fit.scale, fit.shape
);
```

```text
loc=10.0000 scale=3.4643 shape=-0.0041
```

- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### `gev_fit_mle`

- **In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_fit_mle<T: Float>(data: &[T]) -> Result<Params<T>, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your block maxima, in any order. Limits: At least 3 values, all finite, not all equal.

- **Result:** The fitted `loc`, `scale` and `shape`.

The fields of `Params<T>` are in the section of [`gev_fit_pwm`](#gev_fit_pwm).

- **Errors:**

- `Error::InvalidInput`: `data` has fewer than 3 values or has a value that is not finite. Correct the input that the error names.
- `Error::NoValue`: the call fails when all values are equal. Use other data.
- `Error::NoConvergence`: the call fails when the search does not converge. Use a PWM fit, or use other data.

- **Example:**

```rust
use ricemath_extreme::gev_fit_mle;
// Yearly maximum river levels in metres, in any order.
let data = [
    11.2_f64, 9.0, 18.9, 10.3, 8.1, 12.7, 9.9, 15.6, 10.8, 9.4, 13.8,
    11.9,
];
let fit = gev_fit_mle(&data)?;
println!(
    "loc={:.4} scale={:.4} shape={:.4}",
    fit.loc, fit.scale, fit.shape
);
```

```text
loc=10.3078 scale=1.9512 shape=0.1723
```

- **Method:** Maximum likelihood, with a numerical search.

### `gpd_fit_mle`

- **In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_fit_mle<T: Float>(
    data: &[T],
    threshold: T,
) -> Result<Params<T>, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your values, in any order. Limits: At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold`: type `T`; unit: data unit. The high value that you chose. Limits: Finite.

- **Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

The fields of `Params<T>` are in the section of [`gev_fit_pwm`](#gev_fit_pwm).

- **Errors:**

- `Error::InvalidInput`: `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. Correct the input that the error names.
- `Error::NoValue`: the call fails when all values are equal. Use other data.
- `Error::NoConvergence`: the call fails when the search does not converge. Use a PWM fit, or use other data.

- **Example:**

```rust
use ricemath_extreme::gpd_fit_mle;
// Rainfall in mm that passed the threshold of 10 mm, in any order.
let data = [12.2_f64, 10.4, 16.0, 11.5, 19.2, 10.9, 14.3, 13.1];
let fit = gpd_fit_mle(&data, 10.0)?;
println!(
    "loc={:.4} scale={:.4} shape={:.4}",
    fit.loc, fit.scale, fit.shape
);
```

```text
loc=10.0000 scale=5.1308 shape=-0.4417
```

- **Method:** Maximum likelihood, with a numerical search.

### `gev_log_likelihood`

- **In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_log_likelihood<T: Float>(
    data: &[T],
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your block maxima, in any order. Limits: At least 1 value, all finite.
- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The score (no unit).

- **Errors:**

- `Error::InvalidInput`: `data` is empty or has a value that is not finite, or a curve number is not valid. Correct the input that the error names.
- `Error::NoValue`: the call fails when a value is outside the range of the curve. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_log_likelihood;
let data = [
    11.2_f64, 9.0, 18.9, 10.3, 8.1, 12.7, 9.9, 15.6, 10.8, 9.4, 13.8,
    11.9,
];
let score = gev_log_likelihood(&data, 10.0, 2.0, 0.1)?;
println!("{score:.4}");
```

```text
-28.4285
```

- **Method:** Adds up the log density of each value.

### `gpd_log_likelihood`

- **In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_log_likelihood<T: Float>(
    data: &[T],
    threshold: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your values, in any order. Limits: At least 1 value, all finite and all inside the range of the curve.
- `threshold`: type `T`; unit: data unit. The high value that you chose. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The score (no unit).

- **Errors:**

- `Error::InvalidInput`: `data` is empty or has a value that is not finite, or a curve number is not valid. Correct the input that the error names.
- `Error::NoValue`: the call fails when a value is below the threshold or beyond the top limit of the curve. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_log_likelihood;
let data = [12.2_f64, 10.4, 16.0, 11.5, 19.2, 10.9, 14.3, 13.1];
let score = gpd_log_likelihood(&data, 10.0, 2.0, 0.1)?;
println!("{score:.4}");
```

```text
-18.9668
```

- **Method:** Adds up the log density of each value.

### `gev_return_level`

- **In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gev_return_level<T: Float>(
    period: T,
    loc: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `period`: type `T`; unit: number of blocks, such as years. The return period, as a count of blocks. Limits: Finite, above 1.
- `loc`: type `T`; unit: data unit. Where the curve sits. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The return level (data unit).

- **Errors:**

- `Error::InvalidInput`: `period` is not finite or is 1 or below, or a curve number is not valid. Correct the input that the error names.
- `Error::NoValue`: the call fails when the result is too large for the number type. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gev_return_level;
let level = gev_return_level(100.0_f64, 10.0, 2.0, 0.1)?;
println!("{level:.4}");
```

```text
21.6820
```

- **Method:** Takes the quantile at `1 - 1 / period`.

### `gpd_return_level`

- **In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_return_level<T: Float>(
    period: T,
    rate: T,
    threshold: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `period`: type `T`; unit: number of observations. The return period, as a count of observations. Limits: Finite, above 0.
- `rate`: type `T`; unit: none. The share of observations above the threshold. Limits: Finite, above 0, at most 1.
- `threshold`: type `T`; unit: data unit. The high value that you chose. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite.

- **Result:** The return level (data unit).

- **Errors:**

- `Error::InvalidInput`: An input is not valid. Correct the input that the error names.
- `Error::NoValue`: the call fails when `period` times `rate` is below 1, because the level would be below the threshold. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_return_level;
// 365 observations per year, 5 % of them above the threshold: a
// 100-year level.
let level = gpd_return_level(36500.0_f64, 0.05, 10.0, 2.0, 0.1)?;
println!("{level:.4}");
```

```text
32.3795
```

- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### `mean_excess`

- **In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn mean_excess<T: Float>(
    data: &[T],
    threshold: T,
) -> Result<T, Error>
```

- **Inputs:**

- `data`: type `&[T]`; unit: data unit. Your values, in any order. Limits: At least 1 value, all finite.
- `threshold`: type `T`; unit: data unit. The high value that you chose. Limits: Finite.

- **Result:** The average excess (data unit).

- **Errors:**

- `Error::InvalidInput`: `data` is empty or has a value that is not finite, or `threshold` is not finite. Correct the input that the error names.
- `Error::NoValue`: the call fails when no value is above the threshold. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::mean_excess;
let data = [12.2_f64, 10.4, 16.0, 11.5, 19.2, 10.9, 14.3, 13.1];
let excess = mean_excess(&data, 12.0)?;
println!("{excess:.4}");
```

```text
2.9600
```

- **Method:** Averages `x - threshold` over the values above the threshold.

### `gpd_mean_excess`

- **In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.
- **Call:** the Rust signature. `T` is `f32` or `f64`.

```rust
pub fn gpd_mean_excess<T: Float>(
    level: T,
    threshold: T,
    scale: T,
    shape: T,
) -> Result<T, Error>
```

- **Inputs:**

- `level`: type `T`; unit: data unit. The level above which the excess is measured. Limits: Finite, at least the threshold.
- `threshold`: type `T`; unit: data unit. The high value that you chose. Limits: Finite.
- `scale`: type `T`; unit: data unit. How wide the curve is. Limits: Finite, above 0.
- `shape`: type `T`; unit: none. How heavy the tail is. Limits: Finite, below 1.

- **Result:** The average excess (data unit).

- **Errors:**

- `Error::InvalidInput`: An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. Correct the input that the error names.
- `Error::NoValue`: the call fails when `shape` is 1 or above, or when the curve has no values above `level`. The inputs are valid, but no finite result exists. Use other inputs.

- **Example:**

```rust
use ricemath_extreme::gpd_mean_excess;
let excess = gpd_mean_excess(14.0_f64, 10.0, 2.0, 0.1)?;
println!("{excess:.4}");
```

```text
2.6667
```

- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.


Measured sample forms (f64, independent inputs; caller workspace):

- `gev_log_likelihood_u`: result and standard deviation use the plain function's units; see [measured sample methods](https://github.com/ricemath/ricemath-extreme/blob/main/docs/methods/uncertain-rest.md#gev_log_likelihood_u).
- `gpd_log_likelihood_u`: result and standard deviation use the plain function's units; see [measured sample methods](https://github.com/ricemath/ricemath-extreme/blob/main/docs/methods/uncertain-rest.md#gpd_log_likelihood_u).
- `gev_r_largest_log_likelihood_u`: result and standard deviation use the plain function's units; see [measured sample methods](https://github.com/ricemath/ricemath-extreme/blob/main/docs/methods/uncertain-rest.md#gev_r_largest_log_likelihood_u).
- `point_process_log_likelihood_u`: result and standard deviation use the plain function's units; see [measured sample methods](https://github.com/ricemath/ricemath-extreme/blob/main/docs/methods/uncertain-rest.md#point_process_log_likelihood_u).
- `mean_excess_u`: result and standard deviation use the plain function's units; see [measured sample methods](https://github.com/ricemath/ricemath-extreme/blob/main/docs/methods/uncertain-rest.md#mean_excess_u).

## Errors

Every numeric input must be finite. Scale must be positive. Probabilities must be in `[0, 1]`.
The functions check inputs in signature order. [Error](https://github.com/ricemath/ricemath-extreme/blob/main/src/error.rs) is a non-exhaustive enum:

- `InvalidInput { name, reason }`: a non-finite argument, an incorrect scale or probability, an incorrect period or rate, too few observations, unsorted PWM or L-moment data, or GPD fit data below the threshold. Correct the input that `name` shows.
- `NoValue { reason }`: the inputs are valid, but no finite result exists. Examples are overflow, unbounded quantile endpoints, log densities or likelihood observations outside support, divergent moments, and degenerate fits or L-moments. Mean excess also returns this when no sample value is above the threshold, or when the GPD conditioning level reaches its upper end. A GPD return level below its threshold (`period * rate < 1`) has no value.
- `NoConvergence { reason }`: an iterative solver reaches its step limit before it meets its stop rule.

With `z = (x - loc) / scale`, support requires `1 + xi * z > 0`. The GPD also requires `z >= 0`.
Outside support, densities return zero and log densities return `NoValue`. CDF and SF return zero or one, as applicable.
For constant data, sample L-moments and maximum likelihood fits return `NoValue`.
PWM fits require a positive sample L-scale. GEV PWM also needs a shape root, and GPD PWM needs shape < 1.
The caller selects the threshold. Mean excess is only a diagnostic.

## Number types

The plain function `gpd_mean` takes `f64` inputs; `gpd_mean(10.0, 2.0, 0.5)` returns `14.0`.
Its generic Rust form also accepts `f32`: `gpd_mean(10.0_f32, 2.0, 0.5)` returns `14.0_f32`.
The `_u` form takes measured numbers: `gpd_mean_u(m(10.0, 0.0), m(2.0, 0.0), m(0.5, 0.0))` has value `14.0`.
The `_ratio` form takes integers and exact ratios: `gpd_mean_ratio(10, 2, (1, 2))` returns exact `14/1`.
Generated `_f32` forms calculate in `f64` and round once. A ratio result is exact when its list says `exact`; otherwise it gives the plain function result after one rounding to `f64`.
A 64-bit integer that `f64` cannot hold is an error. See `docs/number-forms.tsv` for the complete form list.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-extreme/blob/main/docs/validation-report.json) covers 27 functions.
For each function, the authors compared the results of the crate with reference values from independent software. The reference values come from mpmath at 60 digits, and from scipy and numpy.
Sample L-moments were compared with exact fractions.
- `f64`: 5,918 value rows and 933 error rows. 5,219 rows were compared with scipy and numpy.
- `f32`: 5,737 value rows and 1,051 error rows. 5,035 rows were compared with scipy and numpy.
- All expected errors match: each bad input gives the expected error kind.

The error of one row is the absolute difference from the reference value. The report divides it by the machine epsilon (the smallest relative step of the number type) and by a scale for how hard the input is.
The largest result is 32.4 for `f64` (`gev_l_moments`) and 65.6 for `f32` (`gev_fit_mle`).
Each function has its own limit for this number. The tests keep every row below its limit.
These are results for the tested inputs. They are not error bounds for all inputs. The report does not measure speed.

The rustdoc of each function describes f32 and f64 arithmetic, units and sources.
The [scope ledger](https://github.com/ricemath/ricemath-extreme/blob/main/docs/sverif/expansion.md) shows which additions the crate has and which it leaves out.

## Sources

The formulas come from the mathematical definitions of the GEV and GPD distributions. No source text was read to write the code.

- Shape and tail: Coles, *An Introduction to Statistical Modeling of Extreme Values* (2001).
- PWM fits and L-moments: three papers of Hosking, and of Hosking with Wallis and Wood (1985, 1987, 1990).
- Reference values: mpmath, numpy and scipy gave values for the comparison. Their source code was not read.

[PROVENANCE.md](https://github.com/ricemath/ricemath-extreme/blob/main/PROVENANCE.md) gives each source, its licence and what was read. The [specs](https://github.com/ricemath/ricemath-extreme/blob/main/spec) give the formulas.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-extreme/blob/main/Cargo.toml). See [NOTICE](https://github.com/ricemath/ricemath-extreme/blob/main/NOTICE) for third-party material.

## Numbers with an uncertainty

The `Measured` type is shared by the ricemath libraries: it is the type `Measured` of the crate `ricemath-core` (`num_core::measured`), so a measured value of one library goes into a `_u` function of another.

Use this section only if you know how sure each input is. The plain call above does not change. The uncertain call takes one `Measured` number (value, `std_dev`) for each input, in the same order. The value of the result is the same.

```rust
use ricemath_extreme::gev_return_level;
let level = gev_return_level(100.0_f64, 10.0, 2.0, 0.1)?;
println!("plain: {level:.4}");
```

```text
plain: 21.6820
```

```rust
use ricemath_extreme::{gev_return_level_u, uncertain::Measured};
let m = |v: f64, sd: f64| Measured::new(v, sd).unwrap();
let r = gev_return_level_u(m(100.0, 0.0), m(10.0, 0.5),
    m(2.0, 0.1), m(0.1, 0.02))?;
println!("uncertain: {:.4} +/- {:.4}", r.value, r.std_dev);
```

```text
uncertain: 21.6820 +/- 0.9622
```

See the [guide](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and correlated inputs.

## Release notes

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch`: `gpd_mean_batch`, `gpd_variance_batch` and `gpd_mean_excess_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the scalar function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- No change to the other functions or their results.

### 0.1.1 (2026-12-08)

Maintenance release. The functions stay the same as in 0.1.0.

### 0.1.0 (2026-12-08)

First release of the crate `ricemath-extreme`. It needs only the `libm` crate and works without the standard library.

- GEV curve: `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile`.
- GPD curve: `gpd_pdf`, `gpd_ln_pdf`, `gpd_cdf`, `gpd_sf`, `gpd_quantile`.
- Means and variances: `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance`.
- L-moments: `gev_l_moments`, `gpd_l_moments`, `sample_l_moments`.
- Fits with probability-weighted moments: `gev_fit_pwm`, `gpd_fit_pwm`.
- Fits with maximum likelihood: `gev_fit_mle`, `gpd_fit_mle`.
- Log-likelihood scores: `gev_log_likelihood`, `gpd_log_likelihood`.
- Return levels: `gev_return_level`, `gpd_return_level`.
- Mean excess for the choice of a threshold: `mean_excess`, `gpd_mean_excess`.
- All functions work with `f32` and `f64` numbers.
- Bad input gives an `Error` that names the input and the reason.
- Values for a shape near 0 stay exact.
- The README gives the range of each function and the measured agreement with independent reference values.

The [full list of release notes](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md) has the notes of all languages.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-extreme/issues).


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
