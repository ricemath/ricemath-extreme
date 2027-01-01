# ricemath-extreme for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

## What the library does

Some events are rare but large: a flood, a storm gust, a day of heavy rain.
This library fits a curve to your measured data.
Then it uses the curve to give you numbers about the rare events, such as the 100-year flood.
The Fortran module `ricemath_extreme` calls the C library through `iso_c_binding`.

[Source folder](https://github.com/ricemath/ricemath-extreme/tree/main/fortran)

## Install

You need a Fortran compiler (gfortran), the Fortran package manager `fpm`, and Rust with `cargo`.
First get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-extreme
cd ricemath-extreme
cargo build --release -p ricemath-extreme-capi
```

Then tell the compiler and the system where the C library is, and run the example:

```sh
export LIBRARY_PATH="$PWD/target/release"
export LD_LIBRARY_PATH="$PWD/target/release"
cd fortran
fpm run --example quickstart
```

To use the module in your own `fpm` project, add this to your `fpm.toml`.
Give the path to your copy of the `fortran` folder, and keep the two variables above set.

```toml
[dependencies]
ricemath-extreme = { path = "../ricemath-extreme/fortran" }
```

## Example

This program calculates the level that one block in 100 passes.
If each block is one year, this is the 100-year level.
It checks the result: the chance to pass this level is 1 in 100.
Then it makes a mistake on purpose, to show an error.

<!-- source of fortran/example/quickstart.f90 -->
```fortran
program quickstart
  use ricemath_extreme
  implicit none
  real(c_double) :: level, chance
  type(error_detail) :: detail
  integer :: status

  ! The level that one block in 100 passes, then the chance to pass it.
  call gev_return_level(100.0_c_double, 10.0_c_double, 2.0_c_double, 0.1_c_double, level, status)
  if (status /= rm_ok) error stop 'return level failed'
  call gev_sf(level, 10.0_c_double, 2.0_c_double, 0.1_c_double, chance, status)
  if (status /= rm_ok) error stop 'exceedance probability failed'
  print '(a,f0.6)', 'return level: ', level
  print '(a,f8.6)', 'exceedance probability: ', chance

  ! A scale below 0 is an error. The program goes on.
  call gev_cdf(12.0_c_double, 10.0_c_double, -2.0_c_double, 0.1_c_double, chance, status, detail)
  print '(2a)', 'error: ', error_kind_name(status)
  print '(3a)', error_field(detail), ' ', error_reason(detail)
end program quickstart
```

Output:

<!-- expected output of fortran/example/quickstart.f90 -->
```text
return level: 21.681952
exceedance probability: 0.010000
error: invalid_input
scale must be finite and greater than 0
```

## How to read an error

Each subroutine has a `status` output. It is `rm_ok` (0) when the call works.
When a call fails, the program goes on. It does not stop.
The number outputs of a failed call are NaN, and a count is 0.
Always check `status` before you use a result.

- `error_kind(status)` gives the kind: `rm_invalid_input`, `rm_no_value`, `rm_no_convergence`,
  `rm_null_pointer`, `rm_panic` or `rm_unknown_error`.
- `error_kind_name(status)` gives the kind as text.
- Add a `type(error_detail)` variable as the last argument to learn more.
  `error_field(detail)` names the input that is wrong. `error_reason(detail)` says why.

## Functions

The shape follows Coles: a positive shape gives a heavy upper tail.
Data, levels, locations, scales and thresholds have the unit of your data.
Probability, shape and rate have no unit.
GEV periods count blocks. GPD periods count observations.

Numbers have the kind `c_double`. A sample is a one-dimensional array `data`.
The counts `r`, `run` and `k` are default integers.
Each function also has an `_f32` form with the kind `c_float`, for example `gev_cdf_f32`.
A function with several results fills a type: `params` has `loc`, `scale` and `shape`;
`l_moments` has `l1`, `l2`, `l3` and `t3`.

### `gev_pdf`

`call gev_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

### `gev_ln_pdf`

`call gev_ln_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### `gev_cdf`

`call gev_cdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gev_sf`

`call gev_sf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gev_quantile`

`call gev_quantile(p, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

### `gpd_pdf`

`call gpd_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gpd_ln_pdf`

`call gpd_ln_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### `gpd_cdf`

`call gpd_cdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gpd_sf`

`call gpd_sf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gpd_quantile`

`call gpd_quantile(p, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

### `gev_mean`

`call gev_mean(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### `gev_variance`

`call gev_variance(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### `gpd_mean`

`call gpd_mean(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### `gpd_variance`

`call gpd_variance(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### `gev_l_moments`

`call gev_l_moments(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### `gpd_l_moments`

`call gpd_l_moments(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### `sample_l_moments`

`call sample_l_moments(data, out, status [, detail])`

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

### `gev_fit_pwm`

`call gev_fit_pwm(data, out, status [, detail])`

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

### `gpd_fit_pwm`

`call gpd_fit_pwm(data, threshold, out, status [, detail])`

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

### `gev_fit_mle`

`call gev_fit_mle(data, out, status [, detail])`

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

### `gpd_fit_mle`

`call gpd_fit_mle(data, threshold, out, status [, detail])`

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

### `gev_log_likelihood`

`call gev_log_likelihood(data, loc, scale, shape, out, status [, detail])`

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

### `gpd_log_likelihood`

`call gpd_log_likelihood(data, threshold, scale, shape, out, status [, detail])`

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

### `gev_return_level`

`call gev_return_level(period, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

### `gpd_return_level`

`call gpd_return_level(period, rate, threshold, scale, shape, out, status [, detail])`

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**Inputs:**
- `period` (number of observations): finite, above 0.
- `rate` (no unit): the share of observations above the threshold. Finite, above 0, at most 1.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold.

### `mean_excess`

`call mean_excess(data, threshold, out, status [, detail])`

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

### `gpd_mean_excess`

`call gpd_mean_excess(level, threshold, scale, shape, out, status [, detail])`

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**Inputs:**
- `level` (data unit): finite, at least the threshold.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The average excess (data unit).

**It fails when:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`.

## More functions

In this table, `cov` is a 3 by 3 covariance matrix in the order loc (or rate), scale, shape.
A score or interval is a one-dimensional array of 2 or 3 numbers.
An information matrix is a 2 by 2 or 3 by 3 array.

| Call | What you get |
| --- | --- |
| `call gev_return_level_gradient(period, loc, scale, shape, out_loc, out_scale, out_shape, status [, detail])` | The GEV return level gradient in unitless, unitless and data units, respectively. |
| `call gev_return_level_variance(period, loc, scale, shape, cov, out, status [, detail])` | The GEV return level variance in squared data units. |
| `call gpd_return_level_gradient(period, rate, threshold, scale, shape, out_rate, out_scale, out_shape, status [, detail])` | The GPD return level gradient in data units, unitless and data units, respectively. |
| `call gpd_return_level_variance(period, rate, threshold, scale, shape, cov, out, status [, detail])` | The GPD return level variance in squared data units. |
| `call gev_r_largest_log_likelihood(data, r, loc, scale, shape, out, status [, detail])` | The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values. |
| `call point_process_log_likelihood(data, threshold, blocks, loc, scale, shape, out, status [, detail])` | The point process log-likelihood of exceedances in log inverse data units. |
| `call gev_score(data, loc, scale, shape, out, status [, detail])` | The GEV score, 3 values in loc, scale, shape order. |
| `call gev_observed_information(data, loc, scale, shape, out, status [, detail])` | The GEV observed information, 9 values row by row in loc, scale, shape order. |
| `call gpd_score(data, threshold, scale, shape, out, status [, detail])` | The GPD score, 2 values in scale, shape order. |
| `call gpd_observed_information(data, threshold, scale, shape, out, status [, detail])` | The GPD observed information, 4 values row by row in scale, shape order. |
| `call gpd_profile_log_likelihood(data, threshold, shape, out, status [, detail])` | The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood. |
| `call gpd_shape_profile_interval(data, threshold, critical, out, status [, detail])` | The GPD shape profile interval, 2 values: lower and upper shape. |
| `call gev_l_kurtosis(shape, out, status [, detail])` | The L-kurtosis of a GEV curve (no unit). The shape must be below 1. |
| `call gpd_l_kurtosis(shape, out, status [, detail])` | The L-kurtosis of a GPD curve (no unit). The shape must be below 1. |
| `call gev_return_period(level, loc, scale, shape, out, status [, detail])` | The number of blocks between block maxima that pass a level. |
| `call gpd_return_period(level, rate, threshold, scale, shape, out, status [, detail])` | The number of observations between values that pass a level. |
| `call gev_return_level_interval(period, loc, scale, shape, cov, z, out, status [, detail])` | The lower and upper end of an interval around a GEV return level. |
| `call gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z, out, status [, detail])` | The lower and upper end of an interval around a GPD return level. |
| `call runs_cluster_count(data, threshold, run, out, status [, detail])` | The number of clusters above the threshold, by the runs method. |
| `call runs_extremal_index(data, threshold, run, out, status [, detail])` | The extremal index (how much large values cluster), by the runs method. |
| `call intervals_extremal_index(data, threshold, out, status [, detail])` | The extremal index, from the times between large values. |
| `call hill_estimator(data, k, out, status [, detail])` | The Hill estimate of the tail shape from the k largest values. |
| `call moment_estimator(data, k, out, status [, detail])` | The moment estimate of the tail shape from the k largest values. |
| `call pickands_estimator(data, k, out, status [, detail])` | The Pickands estimate of the tail shape from the k largest values. |

`library_version()` gives the version of the C library.

## Uncertainty

Plain calls, as shown above, are the first way to use the module.
This section is for inputs that you measured, each with a standard deviation.
The procedures `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile`, `gev_mean`, `gev_variance`, `gev_return_level` and the same names that start with `gpd_` (and `gpd_mean_excess`) are generic names.
Each generic name has two forms: the plain form you already know, and a measured form.
The `_f32` names work in the same way with `measured_f32` and `measured_out_f32`.
The measured form of the C library (the `_u` and `_propagate` calls) is this second form.

- Give each input as `measured(value, std_dev)`, in the same order as the plain call.
  A `measured(value)` has no deviation: it is an exact input.
- The output is a `measured_out`: `value`, `std_dev`, and the note components `note_kind`, `note_position` and `note_input`.
- The optional argument `gradient=` gets the derivative of the output for each input.
- The optional argument `correlation=` is a square matrix with one row for each input. Without it, the inputs are not linked.
- A standard deviation that is not finite, or below 0, gives `status` equal to `rm_invalid_std_dev`, and `error_field(detail)` is `std_dev`.
- `note_text(out)` gives the note in words. A call near a limit of an input still succeeds: `status` is 0, you get the full result, and the note names the input. An output that is not available (a nearby seam is a jump) has NaN values and a note with the reason. A call with one output that is not available returns an error.

Plain calls do not change: their arguments, results, errors and speed are the same as before.

<!-- source of fortran/example/uncertainty.f90 -->
```fortran
program uncertainty
  use ricemath_extreme
  implicit none
  type(measured_out) :: level
  type(error_detail) :: detail
  real(c_double) :: gradient(4), plain
  integer :: status

  ! The plain call, as before.
  call gev_return_level(100.0_c_double, 10.0_c_double, 2.0_c_double, 0.1_c_double, plain, status)

  ! The same call with a standard deviation for each input, in the same order.
  call gev_return_level(measured(100.0_c_double), measured(10.0_c_double, 0.5_c_double), &
                        measured(2.0_c_double, 0.2_c_double), measured(0.1_c_double, 0.02_c_double), &
                        level, status, detail, gradient=gradient)
  if (status /= rm_ok) error stop 'return level failed'
  print '(a,f0.6)', 'plain: ', plain
  print '(a,f0.6)', 'measured value: ', level%value
  print '(a,f0.6)', 'standard deviation: ', level%std_dev
  print '(2a)', 'note: ', note_text(level)

  ! A scale of 1 with a deviation of 0.6 is close to its limit of 0. The call still succeeds.
  call gev_cdf(measured(1.0_c_double), measured(0.0_c_double), &
               measured(1.0_c_double, 0.6_c_double), measured(0.1_c_double), level, status)
  print '(a,i0)', 'status: ', status
  print '(2a)', 'note: ', note_text(level)
end program uncertainty
```

Output:

<!-- expected output of fortran/example/uncertainty.f90 -->
```text
plain: 21.681952
measured value: 21.681952
standard deviation: 1.396165
note: no issue
status: 0
note: near_limit: scale
```

<!-- BEGIN GENERATED number forms: fortran/tools/gen.py -->
## Number types

The plain and `_f32` procedures use `real(c_double)` and `real(c_float)`.
The following C functions are not in this module: the forms of this language come with its own task.

- `rm_extreme_gev_return_level_ratio`
- `rm_extreme_gev_return_level_i64`
- `rm_extreme_gpd_return_level_ratio`
- `rm_extreme_gpd_return_level_i64`
- `rm_extreme_gpd_mean_excess_ratio`
- `rm_extreme_gpd_mean_excess_i64`
- `rm_extreme_gev_pdf_ratio`
- `rm_extreme_gev_pdf_i64`
- `rm_extreme_gev_ln_pdf_ratio`
- `rm_extreme_gev_ln_pdf_i64`
- `rm_extreme_gev_cdf_ratio`
- `rm_extreme_gev_cdf_i64`
- `rm_extreme_gev_sf_ratio`
- `rm_extreme_gev_sf_i64`
- `rm_extreme_gev_quantile_ratio`
- `rm_extreme_gev_quantile_i64`
- `rm_extreme_gpd_pdf_ratio`
- `rm_extreme_gpd_pdf_i64`
- `rm_extreme_gpd_ln_pdf_ratio`
- `rm_extreme_gpd_ln_pdf_i64`
- `rm_extreme_gpd_cdf_ratio`
- `rm_extreme_gpd_cdf_i64`
- `rm_extreme_gpd_sf_ratio`
- `rm_extreme_gpd_sf_i64`
- `rm_extreme_gpd_quantile_ratio`
- `rm_extreme_gpd_quantile_i64`
- `rm_extreme_gev_mean_ratio`
- `rm_extreme_gev_mean_i64`
- `rm_extreme_gev_variance_ratio`
- `rm_extreme_gev_variance_i64`
- `rm_extreme_gpd_mean_ratio`
- `rm_extreme_gpd_mean_i64`
- `rm_extreme_gpd_variance_ratio`
- `rm_extreme_gpd_variance_i64`
- `rm_extreme_gev_l_kurtosis_ratio`
- `rm_extreme_gev_l_kurtosis_i64`
- `rm_extreme_gpd_l_kurtosis_ratio`
- `rm_extreme_gpd_l_kurtosis_i64`
- `rm_extreme_gev_return_period_ratio`
- `rm_extreme_gev_return_period_i64`
- `rm_extreme_gpd_return_period_ratio`
- `rm_extreme_gpd_return_period_i64`
<!-- END GENERATED number forms -->

## Release notes

### Next

- Measured forms of the generic procedures, with optional correlation, gradient and note text.

### 0.1.1

- First Fortran module. It has every function of the C library, in f64 and f32.


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
