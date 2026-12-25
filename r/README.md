# ricemathextreme

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "how high must a dam be to hold the 100-year flood?".

`ricemathextreme` brings this library to R.
You need no knowledge of Rust to use it.
It has no other R package as a dependency.

## Install

You need R 4.0 or later and a C compiler (Rtools on Windows).
Build the C library first, then install the package from the source folder:

```sh
cargo build --release -p ricemath-extreme-capi
R CMD INSTALL r
```

Then load the package:

```r
library(ricemathextreme)
```

## Quick start

This program gets a result.
It calculates the 100-block return level of a GEV distribution.
If each block is one year, this is the 100-year level.
It then checks the result: the chance to pass this level is 1 in 100.

```r
library(ricemathextreme)

level <- gev_return_level(period = 100, loc = 10, scale = 2, shape = 0.1)
cat(sprintf("return level: %.6f\n", level))
cat(sprintf("exceedance probability: %.6f\n", gev_sf(level, loc = 10, scale = 2, shape = 0.1)))
```

Output:

```text
return level: 21.681952
exceedance probability: 0.010000
```

## Errors

A call that the library rejects stops with an error of class `ricemath_extreme_error`.
The R session goes on.
The message names the function and tells you what is wrong.
The error has the fields `status`, `kind`, `parameter` and `reason`.
The scale of a curve must be above 0, so this call fails:

```r
library(ricemathextreme)

result <- tryCatch(
  gev_cdf(12, loc = 10, scale = -2, shape = 0.1),
  ricemath_extreme_error = function(e) conditionMessage(e)
)
print(result)
```

Output:

```text
[1] "gev_cdf: scale must be finite and greater than 0"
```

If an input is not a number of the right size, the call stops with a plain R error before it reaches the library.

## Functions

The shape follows Coles: a positive shape gives a heavy upper tail.
Data, levels, locations, scales and thresholds have the unit of your data.
Probability, shape and rate have no unit.
GEV periods count blocks. GPD periods count observations.
A GEV curve describes block maxima (the largest value of each block of time).
A GPD curve describes the excesses above a high threshold.

Each function also has an `_f32` form, for example `gev_cdf_f32`.
It has the same arguments. It rounds the inputs and calculates in f32.

### `gev_pdf`

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

- **Call:** `gev_pdf(x, loc, scale, shape)`. The form `gev_pdf_f32` takes the same arguments and calculates in f32.

### `gev_ln_pdf`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:** `gev_ln_pdf(x, loc, scale, shape)`. The form `gev_ln_pdf_f32` takes the same arguments and calculates in f32.

### `gev_cdf`

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

- **Call:** `gev_cdf(x, loc, scale, shape)`. The form `gev_cdf_f32` takes the same arguments and calculates in f32.

### `gev_sf`

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

- **Call:** `gev_sf(x, loc, scale, shape)`. The form `gev_sf_f32` takes the same arguments and calculates in f32.

### `gev_quantile`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:** `gev_quantile(p, loc, scale, shape)`. The form `gev_quantile_f32` takes the same arguments and calculates in f32.

### `gpd_pdf`

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

- **Call:** `gpd_pdf(x, loc, scale, shape)`. The form `gpd_pdf_f32` takes the same arguments and calculates in f32.

### `gpd_ln_pdf`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:** `gpd_ln_pdf(x, loc, scale, shape)`. The form `gpd_ln_pdf_f32` takes the same arguments and calculates in f32.

### `gpd_cdf`

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

- **Call:** `gpd_cdf(x, loc, scale, shape)`. The form `gpd_cdf_f32` takes the same arguments and calculates in f32.

### `gpd_sf`

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

- **Call:** `gpd_sf(x, loc, scale, shape)`. The form `gpd_sf_f32` takes the same arguments and calculates in f32.

### `gpd_quantile`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:** `gpd_quantile(p, loc, scale, shape)`. The form `gpd_quantile_f32` takes the same arguments and calculates in f32.

### `gev_mean`

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

- **Call:** `gev_mean(loc, scale, shape)`. The form `gev_mean_f32` takes the same arguments and calculates in f32.

### `gev_variance`

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

- **Call:** `gev_variance(loc, scale, shape)`. The form `gev_variance_f32` takes the same arguments and calculates in f32.

### `gpd_mean`

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

- **Call:** `gpd_mean(loc, scale, shape)`. The form `gpd_mean_f32` takes the same arguments and calculates in f32.

### `gpd_variance`

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

- **Call:** `gpd_variance(loc, scale, shape)`. The form `gpd_variance_f32` takes the same arguments and calculates in f32.

### `gev_l_moments`

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

- **Call:** `gev_l_moments(loc, scale, shape)`. The form `gev_l_moments_f32` takes the same arguments and calculates in f32.

### `gpd_l_moments`

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

- **Call:** `gpd_l_moments(loc, scale, shape)`. The form `gpd_l_moments_f32` takes the same arguments and calculates in f32.

### `sample_l_moments`

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

- **Call:** `sample_l_moments(data)`. The form `sample_l_moments_f32` takes the same arguments and calculates in f32.

### `gev_fit_pwm`

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

- **Call:** `gev_fit_pwm(data)`. The form `gev_fit_pwm_f32` takes the same arguments and calculates in f32.

### `gpd_fit_pwm`

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

- **Call:** `gpd_fit_pwm(data, threshold)`. The form `gpd_fit_pwm_f32` takes the same arguments and calculates in f32.

### `gev_fit_mle`

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

- **Call:** `gev_fit_mle(data)`. The form `gev_fit_mle_f32` takes the same arguments and calculates in f32.

### `gpd_fit_mle`

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

- **Call:** `gpd_fit_mle(data, threshold)`. The form `gpd_fit_mle_f32` takes the same arguments and calculates in f32.

### `gev_log_likelihood`

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

- **Call:** `gev_log_likelihood(data, loc, scale, shape)`. The form `gev_log_likelihood_f32` takes the same arguments and calculates in f32.

### `gpd_log_likelihood`

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

- **Call:** `gpd_log_likelihood(data, threshold, scale, shape)`. The form `gpd_log_likelihood_f32` takes the same arguments and calculates in f32.

### `gev_return_level`

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

- **Call:** `gev_return_level(period, loc, scale, shape)`. The form `gev_return_level_f32` takes the same arguments and calculates in f32.

### `gpd_return_level`

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

- **Call:** `gpd_return_level(period, rate, threshold, scale, shape)`. The form `gpd_return_level_f32` takes the same arguments and calculates in f32.

### `mean_excess`

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

- **Call:** `mean_excess(data, threshold)`. The form `mean_excess_f32` takes the same arguments and calculates in f32.

### `gpd_mean_excess`

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

- **Call:** `gpd_mean_excess(level, threshold, scale, shape)`. The form `gpd_mean_excess_f32` takes the same arguments and calculates in f32.

## Uncertain inputs

This section is for readers who want to carry a measurement error through a call.
A plain call such as `gev_quantile(0.99, 10, 2, 0.1)` does not change: the same value, the same type and the same bits as before.
Any scalar argument may also be an object of the S3 class `uncertain`.
The package finds the class by its name and reads the nominal value and the deviation with the functions `nominal()` and `std_dev()` (or the attributes of the same names).
It adds no package to `Imports`.
The result is built with your own arithmetic operators.

```r
plain <- gev_quantile(0.99, 10, 2, 0.1)
measured <- gev_quantile(0.99, my_uncertain(10, 0.5), 2, 0.1)  # my_uncertain: your own constructor
```

The nominal value of `measured` equals `plain`.
If you define `covariance(a, b)`, two results from the same inputs keep their link, so `a - a` has a deviation of 0.
A result near a limit signals a warning of class `near_limit` that names the input.
A bad deviation stops with an error of class `ricemath_extreme_error`, with `parameter` set to `std_dev`.
Functions with several fields, such as `gev_l_moments`, return an object where an unavailable field is `NA` and the reason is printed.
Sample arrays do not accept uncertain values and stop with an error of class `ricemath_type_error`.

## Release notes

First release of the R package. It offers every function of the library, each in a double form and an `_f32` form.

## Source

The source is in the folder [r](https://github.com/ricemath/ricemath-extreme/tree/main/r).

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-extreme/issues).


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
