# ricemath-extreme, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)

`ricemath-extreme` is a library for rare, large events: a flood, a storm gust, a day of heavy rain. You have seen only a few of them in your records, but you must plan for them. The library fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. For example, you give it 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

In MATLAB and Octave you call the library as `ricemath.extreme.<function>`. Each call runs the Rust code of the library through one MEX file (a compiled MATLAB or Octave function).

## Install

The library is in no package registry yet: there is no File Exchange or Octave Forge release. You build it from a checkout of the repository.

- **Supported:** Octave 8 or newer, and MATLAB with the `-R2018a` MEX interface. The commands below target Linux. For other systems, change the library names and system libraries.
- **You need:** Rust, a C compiler, and Octave with `mkoctfile` (or MATLAB with a configured C compiler).

Build the Rust C library once, from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-capi
mkdir -p target/matlab
```

**Octave:** build the MEX file, then install the package outside the checkout.

```sh
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_extreme_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_extreme_mex.mex
```

In Octave, from the same folder:

```text
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd, 'target/matlab/ricemath_extreme_mex.mex'));
pkg('install', '-local', archive);
```

The import line in Octave is `pkg load ricemath-extreme`. To use the checkout without the package, run `addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), fullfile(pwd, 'target/matlab'))`.

**MATLAB:** build a separate MEX file for MATLAB. Octave archives are for Octave only.

```text
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_extreme_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_extreme_mex');
```

Then use the same `addpath` line as for the checkout. There is no import line: you call the full name `ricemath.extreme.<function>`.

## Quick start

The first program gets a result. It is the script [matlab/examples/example.m](https://github.com/ricemath/ricemath-extreme/blob/main/matlab/examples/example.m). Its last lines show an error.

```matlab
% EXAMPLE Compute typical extreme-value statistics and inspect an error.
%   Copyright (c) 2026 Kevin J. Rice
level = ricemath.extreme.gev_return_level(100, 10, 2, 0.1);
fprintf('gev_return_level: %.12g\n', level);
probability = ricemath.extreme.gev_cdf(level, 10, 2, 0.1);
fprintf('gev_cdf: %.12g\n', probability);
moments = ricemath.extreme.gpd_l_moments(0, 2, 0.1);
fprintf('gpd_l_moments: %.12g %.12g %.12g %.12g\n', ...
        moments.l1, moments.l2, moments.l3, moments.t3);
excess = ricemath.extreme.mean_excess([1, 2, 4, 6], 2);
fprintf('mean_excess: %.12g\n', excess);
mean_value = ricemath.extreme.gpd_mean(single(0), 2, 0.1);
fprintf('gpd_mean (single): %.12g\n', mean_value);
[value, err] = ricemath.extreme.gev_cdf(0, 0, -1, 0);
fprintf('error: %.12g %s %s: %s\n', err.status, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
gev_return_level: 21.6819524759
gev_cdf: 0.99
gpd_l_moments: 2.22222222222 1.16959064327 0.443637830208 0.379310344828
mean_excess: 3
gpd_mean (single): 2.22222232819
error: 769 invalid_input scale: must be finite and greater than 0
```

The second program catches an error with `try` and `catch`, and prints its identifier.

```matlab
try
  ricemath.extreme.gev_cdf(0, 0, -1, 0);
catch caught
  fprintf('%s\n', caught.identifier);
end
```

<!-- expected output of the catch example -->
```text
ricemath:extreme:invalid_input
```

## Functions

The table is the index. Each name links to its section. All functions live in the package `ricemath.extreme`.

Rules for all calls:

- Call `r = ricemath.extreme.<name>(...)` or `[r, err] = ricemath.extreme.<name>(...)`.
- An input is a real, full array. It is `double`, unless an input is `single`. Then all inputs and results are `single`.
- Calls with scalars and arrays work element by element. Array inputs must all have the same shape. A scalar expands to that shape.
- A sample call takes a row or column `data` vector and scalar parameters. The library finds the length.
- `Params` means a scalar struct with `loc`, `scale` and `shape`. `LMoments` means a scalar struct with `l1`, `l2`, `l3` and `t3`.
- `cov` is a vector of 9 numbers, row by row. Use `reshape(C.', 1, 9)` to flatten a 3 by 3 matrix. The order is `loc, scale, shape` for GEV and `rate, scale, shape` for GPD.
- Shape is the `xi` of Coles: a positive shape means a heavy upper tail. In scipy, `genextreme` uses `c = -xi` and `genpareto` uses `c = xi`.
- Locations, scales, thresholds and levels share the unit of your data. Shape, rate and probability have no unit. GEV periods count blocks. GPD periods count observations.
- Fits and tail estimators need ascending data. The runs and intervals estimators need data in time order. A fitted GPD `loc` is the threshold.
- Scores and observed information use the order `loc, scale, shape` for GEV and `scale, shape` for GPD. `gev_r_largest_log_likelihood` takes flattened blocks of `r` values.

| Function | What it gives |
|---|---|
| [`gev_cdf`](#gev_cdf) | Tells you the chance that a block maximum is at most a value. |
| [`gev_fit_mle`](#gev_fit_mle) | Finds the GEV curve that gets the best likelihood score on your block maxima. |
| [`gev_fit_pwm`](#gev_fit_pwm) | Finds the GEV curve that suits your block maxima. |
| [`gev_l_kurtosis`](#gev_l_kurtosis) | Tells you how heavy the tails of a GEV curve are, as one number that has no unit. |
| [`gev_l_moments`](#gev_l_moments) | Tells you the L-moments of a GEV curve. |
| [`gev_ln_pdf`](#gev_ln_pdf) | Gives the natural logarithm of the density at a value. |
| [`gev_log_likelihood`](#gev_log_likelihood) | Scores how well a GEV curve fits your block maxima. |
| [`gev_mean`](#gev_mean) | Tells you the average value of a GEV curve. |
| [`gev_observed_information`](#gev_observed_information) | Tells you how sharp the peak of the GEV likelihood is at the given numbers. |
| [`gev_pdf`](#gev_pdf) | Tells you how tightly the probability packs near a value. |
| [`gev_quantile`](#gev_quantile) | Tells you which value has a given cumulative probability. |
| [`gev_r_largest_log_likelihood`](#gev_r_largest_log_likelihood) | Gives the log-likelihood of a GEV curve when you have the `r` largest values of each block, not only the largest. |
| [`gev_return_level`](#gev_return_level) | Tells you how high a level is that a block maximum passes once in a given number of blocks. |
| [`gev_return_level_gradient`](#gev_return_level_gradient) | Tells you how much a GEV return level changes when `loc`, `scale` or `shape` changes a little. |
| [`gev_return_level_interval`](#gev_return_level_interval) | Gives a lower and an upper limit for a GEV return level. |
| [`gev_return_level_variance`](#gev_return_level_variance) | Tells you how uncertain a GEV return level is, from the covariance of the fitted numbers. |
| [`gev_return_period`](#gev_return_period) | Tells you how many blocks pass, on average, between two values above a GEV level. |
| [`gev_score`](#gev_score) | Gives the slope of the GEV log-likelihood for `loc`, `scale` and `shape`. |
| [`gev_sf`](#gev_sf) | Tells you the chance that a block maximum is above a value. |
| [`gev_variance`](#gev_variance) | Tells you how much a GEV curve spreads. |
| [`gpd_cdf`](#gpd_cdf) | Tells you the chance that a value above the threshold is at most `x`. |
| [`gpd_fit_mle`](#gpd_fit_mle) | Finds the GPD curve that gets the best likelihood score on the values above a threshold. |
| [`gpd_fit_pwm`](#gpd_fit_pwm) | Finds the GPD curve that suits the values above a threshold. |
| [`gpd_l_kurtosis`](#gpd_l_kurtosis) | Tells you how heavy the tails of a GPD curve are, as one number that has no unit. |
| [`gpd_l_moments`](#gpd_l_moments) | Tells you the L-moments of a GPD curve. |
| [`gpd_ln_pdf`](#gpd_ln_pdf) | Gives the natural logarithm of the density at a value. |
| [`gpd_log_likelihood`](#gpd_log_likelihood) | Scores how well a GPD curve fits your values above a threshold. |
| [`gpd_mean`](#gpd_mean) | Tells you the average value of a GPD curve. |
| [`gpd_mean_excess`](#gpd_mean_excess) | Tells you the average distance above a level for a GPD curve. |
| [`gpd_observed_information`](#gpd_observed_information) | Tells you how sharp the peak of the GPD likelihood is at the given numbers. |
| [`gpd_pdf`](#gpd_pdf) | Tells you how tightly the probability packs near a value above the threshold. |
| [`gpd_profile_log_likelihood`](#gpd_profile_log_likelihood) | Gives the best log-likelihood for one fixed `shape`, with the best `scale` for that shape. |
| [`gpd_quantile`](#gpd_quantile) | Tells you which value has a given cumulative probability. |
| [`gpd_return_level`](#gpd_return_level) | Tells you how high a level is that your data pass once in a given number of observations. |
| [`gpd_return_level_gradient`](#gpd_return_level_gradient) | Tells you how much a GPD return level changes when `rate`, `scale` or `shape` changes a little. |
| [`gpd_return_level_interval`](#gpd_return_level_interval) | Gives a lower and an upper limit for a GPD return level. |
| [`gpd_return_level_variance`](#gpd_return_level_variance) | Tells you how uncertain a GPD return level is, from the covariance of the fitted numbers. |
| [`gpd_return_period`](#gpd_return_period) | Tells you how many observations pass, on average, between two values above a GPD level. |
| [`gpd_score`](#gpd_score) | Gives the slope of the GPD log-likelihood for `scale` and `shape`. |
| [`gpd_sf`](#gpd_sf) | Tells you the chance that a value above the threshold is also above `x`. |
| [`gpd_shape_profile_interval`](#gpd_shape_profile_interval) | Gives a lower and an upper limit for `shape` from the profile likelihood. |
| [`gpd_variance`](#gpd_variance) | Tells you how much a GPD curve spreads. |
| [`hill_estimator`](#hill_estimator) | Estimates how heavy the upper tail is, from the `k` largest values. |
| [`intervals_extremal_index`](#intervals_extremal_index) | Tells you how much the extreme values come in clusters. |
| [`mean_excess`](#mean_excess) | Tells you the average distance of your values above a threshold. |
| [`moment_estimator`](#moment_estimator) | Estimates the `shape` of the upper tail from the `k` largest values. |
| [`pickands_estimator`](#pickands_estimator) | Estimates the `shape` of the upper tail from three order values that depend on `k`. |
| [`point_process_log_likelihood`](#point_process_log_likelihood) | Gives the log-likelihood of the point-process model of the values above a threshold. |
| [`runs_cluster_count`](#runs_cluster_count) | Counts the clusters of values above a threshold. |
| [`runs_extremal_index`](#runs_extremal_index) | Tells you how much the extreme values come in clusters, with the runs rule. |
| [`sample_l_moments`](#sample_l_moments) | Tells you the L-moments of your own data. |
| [`version`](#version) | Gives the version of the library as text. |

### `gev_cdf`

- **In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.
- **Call:** `r = ricemath.extreme.gev_cdf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_cdf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. A probability from 0 to 1.
- **Errors:** An input is not finite, or `scale` is 0 or below. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_cdf(12, 10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.68008105497
  ```
- **Method:** Evaluates the GEV cumulative formula.

### `gev_fit_mle`

- **In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.
- **Call:** `r = ricemath.extreme.gev_fit_mle(data)`, or `[r, err] = ricemath.extreme.gev_fit_mle(data)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your block maxima, in any order | At least 3 values, all finite, not all equal. |

- **Result:** A scalar struct. The fitted `loc`, `scale` and `shape`.
  Fields: `loc`, `scale`, `shape`.
- **Errors:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [20.1 22.4 23 24.8 26.3 27.9 31.2 35.6];
  result = ricemath.extreme.gev_fit_mle(data);
  fprintf('loc: %.12g\n', result.loc);
  fprintf('scale: %.12g\n', result.scale);
  fprintf('shape: %.12g\n', result.shape);
  ```

  <!-- expected output of the example above -->
  ```text
  loc: 24.1317476409
  scale: 3.67721312296
  shape: 0.0369537995461
  ```
- **Method:** Maximum likelihood, with a numerical search.

### `gev_fit_pwm`

- **In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.
- **Call:** `r = ricemath.extreme.gev_fit_pwm(data)`, or `[r, err] = ricemath.extreme.gev_fit_pwm(data)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your block maxima, in ascending order | At least 3 values, all finite. |

- **Result:** A scalar struct. The fitted `loc`, `scale` and `shape`.
  Fields: `loc`, `scale`, `shape`.
- **Errors:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [20.1 22.4 23 24.8 26.3 27.9 31.2 35.6];
  result = ricemath.extreme.gev_fit_pwm(data);
  fprintf('loc: %.12g\n', result.loc);
  fprintf('scale: %.12g\n', result.scale);
  fprintf('shape: %.12g\n', result.shape);
  ```

  <!-- expected output of the example above -->
  ```text
  loc: 23.7884589289
  scale: 4.09782189377
  shape: 0.0602691088562
  ```
- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### `gev_l_kurtosis`

- **In plain words:** Tells you how heavy the tails of a GEV curve are, as one number that has no unit. Use it to compare a curve with a sample.
- **Call:** `r = ricemath.extreme.gev_l_kurtosis(shape)`, or `[r, err] = ricemath.extreme.gev_l_kurtosis(shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The L-kurtosis (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_l_kurtosis(0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.179743451242
  ```
- **Method:** Evaluates the closed formula of the GEV L-kurtosis.

### `gev_l_moments`

- **In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `r = ricemath.extreme.gev_l_moments(loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_l_moments(loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** A scalar struct. The four L-moment fields, in data units except `t3`.
  Fields: `l1`, `l2`, `l3`, `t3`.
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_l_moments(10, 2, 0.1);
  fprintf('l1: %.12g\n', result.l1);
  fprintf('l2: %.12g\n', result.l2);
  fprintf('l3: %.12g\n', result.l3);
  fprintf('t3: %.12g\n', result.t3);
  ```

  <!-- expected output of the example above -->
  ```text
  l1: 11.3725740424
  l2: 1.53398364234
  l3: 0.361751343147
  t3: 0.235824772288
  ```
- **Method:** Evaluates the closed formulas for the GEV L-moments.

### `gev_ln_pdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `r = ricemath.extreme.gev_ln_pdf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_ln_pdf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The log of the density (no unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_ln_pdf(12, 10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  -2.12710244784
  ```
- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### `gev_log_likelihood`

- **In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.
- **Call:** `r = ricemath.extreme.gev_log_likelihood(data, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_log_likelihood(data, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your block maxima, in any order | At least 1 value, all finite. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The score (no unit).
- **Errors:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [20.1 22.4 23 24.8 26.3 27.9 31.2 35.6];
  result = ricemath.extreme.gev_log_likelihood(data, 25, 4, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  -23.5159230427
  ```
- **Method:** Adds up the log density of each value.

### `gev_mean`

- **In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.
- **Call:** `r = ricemath.extreme.gev_mean(loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_mean(loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The mean (data unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_mean(10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  11.3725740424
  ```
- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### `gev_observed_information`

- **In plain words:** Tells you how sharp the peak of the GEV likelihood is at the given numbers. A sharp peak means the data fix the numbers well.
- **Call:** `r = ricemath.extreme.gev_observed_information(data, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_observed_information(data, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A column vector. A column of 9 numbers: the 3 by 3 matrix, row by row.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [20.1 22.4 23 24.8 26.3 27.9 31.2 35.6];
  result = ricemath.extreme.gev_observed_information(data, 25, 4, 0.1);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Takes the second derivatives of the negative log-likelihood.

### `gev_pdf`

- **In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.
- **Call:** `r = ricemath.extreme.gev_pdf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_pdf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The density, in 1 / (data unit). It is 0 beyond the end of the curve.
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_pdf(12, 10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.11918213046
  ```
- **Method:** Evaluates the GEV density formula.

### `gev_quantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `r = ricemath.extreme.gev_quantile(p, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_quantile(p, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | real scalar or array | no unit | the cumulative probability | From 0 to 1, with 0 and 1 allowed. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The value (data unit) that a block maximum stays below with probability `p`.
- **Errors:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_quantile(0.99, 10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  21.6819524759
  ```
- **Method:** Inverts the GEV cumulative formula.

### `gev_r_largest_log_likelihood`

- **In plain words:** Gives the log-likelihood of a GEV curve when you have the `r` largest values of each block, not only the largest.
- **Call:** `r = ricemath.extreme.gev_r_largest_log_likelihood(data, r, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_r_largest_log_likelihood(data, r, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | Flattened blocks of `r` values, all finite. |
  | `r` | whole number | count | the number of largest values in each block | At least 1. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The log-likelihood (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [20.1 22.4 23 24.8 26.3 27.9 31.2 35.6];
  result = ricemath.extreme.gev_r_largest_log_likelihood(data, 2, 25, 4, 0.1);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Sums the r-largest likelihood of each block.

### `gev_return_level`

- **In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".
- **Call:** `r = ricemath.extreme.gev_return_level(period, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_return_level(period, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | number of blocks, such as years | finite, above 1 | Finite, above 1. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The return level (data unit).
- **Errors:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_return_level(100, 10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  21.6819524759
  ```
- **Method:** Takes the quantile at `1 - 1 / period`.

### `gev_return_level_gradient`

- **In plain words:** Tells you how much a GEV return level changes when `loc`, `scale` or `shape` changes a little.
- **Call:** `r = ricemath.extreme.gev_return_level_gradient(period, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_return_level_gradient(period, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | blocks (GEV) or observations (GPD) | the return period | Finite, above 1. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A scalar struct. A struct with the fields `loc`, `scale` and `shape`.
  Fields: `loc`, `scale`, `shape`.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_return_level_gradient(100, 10, 2, 0.1);
  fprintf('loc: %.12g\n', result.loc);
  fprintf('scale: %.12g\n', result.scale);
  fprintf('shape: %.12g\n', result.shape);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Takes the partial derivatives of the return level.

### `gev_return_level_interval`

- **In plain words:** Gives a lower and an upper limit for a GEV return level. The true level is probably between them.
- **Call:** `r = ricemath.extreme.gev_return_level_interval(period, loc, scale, shape, cov, z)`, or `[r, err] = ricemath.extreme.gev_return_level_interval(period, loc, scale, shape, cov, z)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | blocks (GEV) or observations (GPD) | the return period | Finite, above 1. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |
  | `cov` | real vector, 9 elements | see meaning | the covariance of the fit, row by row | Symmetric, in the order of the fit numbers. |
  | `z` | real scalar | no unit | the normal quantile for the interval, such as 1.96 | Finite, above 0. |

- **Result:** A column vector. A column: `lower`, `upper` (data unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_return_level_interval(100, 10, 2, 0.1, [0.01 0 0 0 0.01 0 0 0 0.01], 1.96);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Uses the delta-method variance and the normal quantile `z`.

### `gev_return_level_variance`

- **In plain words:** Tells you how uncertain a GEV return level is, from the covariance of the fitted numbers.
- **Call:** `r = ricemath.extreme.gev_return_level_variance(period, loc, scale, shape, cov)`, or `[r, err] = ricemath.extreme.gev_return_level_variance(period, loc, scale, shape, cov)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | blocks (GEV) or observations (GPD) | the return period | Finite, above 1. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |
  | `cov` | real vector, 9 elements | see meaning | the covariance of the fit, row by row | Symmetric, in the order of the fit numbers. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The variance of the return level (data unit squared).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_return_level_variance(100, 10, 2, 0.1, [0.01 0 0 0 0.01 0 0 0 0.01]);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Applies the delta method with the gradient and `cov`.

### `gev_return_period`

- **In plain words:** Tells you how many blocks pass, on average, between two values above a GEV level. It is the opposite of the return level.
- **Call:** `r = ricemath.extreme.gev_return_period(level, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_return_period(level, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | real scalar or array | data unit | the level to look at | Finite. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The return period (number of blocks).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_return_period(20, 10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  58.1664841827
  ```
- **Method:** Inverts the GEV return-level formula.

### `gev_score`

- **In plain words:** Gives the slope of the GEV log-likelihood for `loc`, `scale` and `shape`. The slope is 0 at the best fit.
- **Call:** `r = ricemath.extreme.gev_score(data, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_score(data, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A column vector. A column: `loc`, `scale`, `shape`.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [20.1 22.4 23 24.8 26.3 27.9 31.2 35.6];
  result = ricemath.extreme.gev_score(data, 25, 4, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  -0.489884761357
  0.0761890218155
  -1.27016476461
  ```
- **Method:** Takes the first derivatives of the log-likelihood.

### `gev_sf`

- **In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.
- **Call:** `r = ricemath.extreme.gev_sf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_sf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. A probability from 0 to 1.
- **Errors:** An input is not finite, or `scale` is 0 or below. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_sf(12, 10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.31991894503
  ```
- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### `gev_variance`

- **In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.
- **Call:** `r = ricemath.extreme.gev_variance(loc, scale, shape)`, or `[r, err] = ricemath.extreme.gev_variance(loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite, below 1/2. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The variance (data unit squared).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gev_variance(10, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  8.90496429283
  ```
- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### `gpd_cdf`

- **In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.
- **Call:** `r = ricemath.extreme.gpd_cdf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_cdf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.
- **Errors:** An input is not finite, or `scale` is 0 or below. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_cdf(3, 0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.752815293878
  ```
- **Method:** Evaluates the GPD cumulative formula.

### `gpd_fit_mle`

- **In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.
- **Call:** `r = ricemath.extreme.gpd_fit_mle(data, threshold)`, or `[r, err] = ricemath.extreme.gpd_fit_mle(data, threshold)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your values, in any order | At least 3 values, all finite and all at least the threshold, not all equal. |
  | `threshold` | real scalar | data unit | the high value that you chose | Finite. |

- **Result:** A scalar struct. The fitted `loc` (equal to the threshold), `scale` and `shape`.
  Fields: `loc`, `scale`, `shape`.
- **Errors:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.gpd_fit_mle(data, 2);
  fprintf('loc: %.12g\n', result.loc);
  fprintf('scale: %.12g\n', result.scale);
  fprintf('shape: %.12g\n', result.shape);
  ```

  <!-- expected output of the example above -->
  ```text
  loc: 2
  scale: 5.53713579474
  shape: -0.414054351163
  ```
- **Method:** Maximum likelihood, with a numerical search.

### `gpd_fit_pwm`

- **In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.
- **Call:** `r = ricemath.extreme.gpd_fit_pwm(data, threshold)`, or `[r, err] = ricemath.extreme.gpd_fit_pwm(data, threshold)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your values, in ascending order | At least 3 values, all finite and all at least the threshold. |
  | `threshold` | real scalar | data unit | the high value that you chose | Finite. |

- **Result:** A scalar struct. The fitted `loc` (equal to the threshold), `scale` and `shape`.
  Fields: `loc`, `scale`, `shape`.
- **Errors:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.gpd_fit_pwm(data, 2);
  fprintf('loc: %.12g\n', result.loc);
  fprintf('scale: %.12g\n', result.scale);
  fprintf('shape: %.12g\n', result.shape);
  ```

  <!-- expected output of the example above -->
  ```text
  loc: 2
  scale: 4.02537634409
  shape: -0.0537634408602
  ```
- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### `gpd_l_kurtosis`

- **In plain words:** Tells you how heavy the tails of a GPD curve are, as one number that has no unit. Use it to compare a curve with a sample.
- **Call:** `r = ricemath.extreme.gpd_l_kurtosis(shape)`, or `[r, err] = ricemath.extreme.gpd_l_kurtosis(shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The L-kurtosis (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_l_kurtosis(0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.20424403183
  ```
- **Method:** Evaluates the closed formula of the GPD L-kurtosis.

### `gpd_l_moments`

- **In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `r = ricemath.extreme.gpd_l_moments(loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_l_moments(loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** A scalar struct. The four L-moment fields, in data units except `t3`.
  Fields: `l1`, `l2`, `l3`, `t3`.
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_l_moments(0, 2, 0.1);
  fprintf('l1: %.12g\n', result.l1);
  fprintf('l2: %.12g\n', result.l2);
  fprintf('l3: %.12g\n', result.l3);
  fprintf('t3: %.12g\n', result.t3);
  ```

  <!-- expected output of the example above -->
  ```text
  l1: 2.22222222222
  l2: 1.16959064327
  l3: 0.443637830208
  t3: 0.379310344828
  ```
- **Method:** Evaluates the closed formulas for the GPD L-moments.

### `gpd_ln_pdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `r = ricemath.extreme.gpd_ln_pdf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_ln_pdf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The log of the density (no unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_ln_pdf(3, 0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  -2.23052854669
  ```
- **Method:** Takes the log of the GPD density in one step.

### `gpd_log_likelihood`

- **In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.
- **Call:** `r = ricemath.extreme.gpd_log_likelihood(data, threshold, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_log_likelihood(data, threshold, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your values, in any order | At least 1 value, all finite and all inside the range of the curve. |
  | `threshold` | real scalar | data unit | the high value that you chose | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The score (no unit).
- **Errors:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.gpd_log_likelihood(data, 2, 3, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  -23.7352357685
  ```
- **Method:** Adds up the log density of each value.

### `gpd_mean`

- **In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.
- **Call:** `r = ricemath.extreme.gpd_mean(loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_mean(loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The mean (data unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_mean(0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  2.22222222222
  ```
- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### `gpd_mean_excess`

- **In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.
- **Call:** `r = ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | real scalar or array | data unit | finite, at least the threshold | Finite. |
  | `threshold` | real scalar | data unit | finite | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The average excess (data unit).
- **Errors:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_mean_excess(5, 2, 3, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  3.66666666667
  ```
- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

### `gpd_observed_information`

- **In plain words:** Tells you how sharp the peak of the GPD likelihood is at the given numbers. A sharp peak means the data fix the numbers well.
- **Call:** `r = ricemath.extreme.gpd_observed_information(data, threshold, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_observed_information(data, threshold, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A column vector. A column of 4 numbers: the 2 by 2 matrix (`scale`, `shape`), row by row.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.gpd_observed_information(data, 2, 3, 0.1);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Takes the second derivatives of the negative log-likelihood.

### `gpd_pdf`

- **In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.
- **Call:** `r = ricemath.extreme.gpd_pdf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_pdf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.
- **Errors:** An input is not finite, or `scale` is 0 or below. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_pdf(3, 0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.107471611357
  ```
- **Method:** Evaluates the GPD density formula.

### `gpd_profile_log_likelihood`

- **In plain words:** Gives the best log-likelihood for one fixed `shape`, with the best `scale` for that shape. Use it to draw a profile.
- **Call:** `r = ricemath.extreme.gpd_profile_log_likelihood(data, threshold, shape)`, or `[r, err] = ricemath.extreme.gpd_profile_log_likelihood(data, threshold, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A column vector. A column: `scale`, `log_likelihood`.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.gpd_profile_log_likelihood(data, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Solves for the best `scale` at the fixed `shape`.

### `gpd_quantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `r = ricemath.extreme.gpd_quantile(p, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_quantile(p, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | real scalar or array | no unit | the cumulative probability | From 0 to 1, with 0 and 1 allowed. |
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The value (data unit) that an excess stays below with probability `p`.
- **Errors:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above). The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_quantile(0.99, 0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  11.6978638492
  ```
- **Method:** Inverts the GPD cumulative formula.

### `gpd_return_level`

- **In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.
- **Call:** `r = ricemath.extreme.gpd_return_level(period, rate, threshold, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_return_level(period, rate, threshold, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | number of observations | finite, above 0 | Finite, above 1. |
  | `rate` | real scalar or array | no unit | the share of observations above the threshold | Finite, above 0, at most 1. |
  | `threshold` | real scalar | data unit | finite | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The return level (data unit).
- **Errors:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_return_level(100, 0.1, 2, 3, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  9.76776235383
  ```
- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### `gpd_return_level_gradient`

- **In plain words:** Tells you how much a GPD return level changes when `rate`, `scale` or `shape` changes a little.
- **Call:** `r = ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | blocks (GEV) or observations (GPD) | the return period | Finite, above 1. |
  | `rate` | real scalar or array | no unit | the share of observations above the threshold | Finite, from 0 to 1. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A scalar struct. A struct with the fields `rate`, `scale` and `shape`.
  Fields: `rate`, `scale`, `shape`.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_return_level_gradient(100, 0.1, 2, 2, 0.1);
  fprintf('rate: %.12g\n', result.rate);
  fprintf('scale: %.12g\n', result.scale);
  fprintf('shape: %.12g\n', result.shape);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Takes the partial derivatives of the return level.

### `gpd_return_level_interval`

- **In plain words:** Gives a lower and an upper limit for a GPD return level. The true level is probably between them.
- **Call:** `r = ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)`, or `[r, err] = ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | blocks (GEV) or observations (GPD) | the return period | Finite, above 1. |
  | `rate` | real scalar or array | no unit | the share of observations above the threshold | Finite, from 0 to 1. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |
  | `cov` | real vector, 9 elements | see meaning | the covariance of the fit, row by row | Symmetric, in the order of the fit numbers. |
  | `z` | real scalar | no unit | the normal quantile for the interval, such as 1.96 | Finite, above 0. |

- **Result:** A column vector. A column: `lower`, `upper` (data unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_return_level_interval(100, 0.1, 2, 2, 0.1, [0.01 0 0 0 0.01 0 0 0 0.01], 1.96);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Uses the delta-method variance and the normal quantile `z`.

### `gpd_return_level_variance`

- **In plain words:** Tells you how uncertain a GPD return level is, from the covariance of the fitted numbers.
- **Call:** `r = ricemath.extreme.gpd_return_level_variance(period, rate, threshold, scale, shape, cov)`, or `[r, err] = ricemath.extreme.gpd_return_level_variance(period, rate, threshold, scale, shape, cov)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | real scalar or array | blocks (GEV) or observations (GPD) | the return period | Finite, above 1. |
  | `rate` | real scalar or array | no unit | the share of observations above the threshold | Finite, from 0 to 1. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |
  | `cov` | real vector, 9 elements | see meaning | the covariance of the fit, row by row | Symmetric, in the order of the fit numbers. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The variance of the return level (data unit squared).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_return_level_variance(100, 0.1, 2, 2, 0.1, [0.01 0 0 0 0.01 0 0 0 0.01]);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Applies the delta method with the gradient and `cov`.

### `gpd_return_period`

- **In plain words:** Tells you how many observations pass, on average, between two values above a GPD level. It is the opposite of the return level.
- **Call:** `r = ricemath.extreme.gpd_return_period(level, rate, threshold, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_return_period(level, rate, threshold, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | real scalar or array | data unit | the level to look at | Finite. |
  | `rate` | real scalar or array | no unit | the share of observations above the threshold | Finite, from 0 to 1. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The return period (number of observations).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_return_period(30, 0.1, 2, 3, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  7295.70707208
  ```
- **Method:** Inverts the GPD return-level formula.

### `gpd_score`

- **In plain words:** Gives the slope of the GPD log-likelihood for `scale` and `shape`. The slope is 0 at the best fit.
- **Call:** `r = ricemath.extreme.gpd_score(data, threshold, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_score(data, threshold, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A column vector. A column: `scale`, `shape`.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.gpd_score(data, 2, 3, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.555759477946
  -0.771758140242
  ```
- **Method:** Takes the first derivatives of the log-likelihood.

### `gpd_sf`

- **In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.
- **Call:** `r = ricemath.extreme.gpd_sf(x, loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_sf(x, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar or array | data unit | the value to look at | Finite. |
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.
- **Errors:** An input is not finite, or `scale` is 0 or below. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_sf(3, 0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.247184706122
  ```
- **Method:** Evaluates the GPD survival formula.

### `gpd_shape_profile_interval`

- **In plain words:** Gives a lower and an upper limit for `shape` from the profile likelihood.
- **Call:** `r = ricemath.extreme.gpd_shape_profile_interval(data, threshold, critical)`, or `[r, err] = ricemath.extreme.gpd_shape_profile_interval(data, threshold, critical)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `critical` | real scalar | no unit | the drop of the profile that sets the interval | Finite, above 0. |

- **Result:** A column vector. A column: `lower`, `upper` (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.gpd_shape_profile_interval(data, 2, 3.84);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Finds the two shapes where the profile drops by `critical` below its top.

### `gpd_variance`

- **In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.
- **Call:** `r = ricemath.extreme.gpd_variance(loc, scale, shape)`, or `[r, err] = ricemath.extreme.gpd_variance(loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | real scalar or array | data unit | the threshold | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite, below 1/2. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The variance (data unit squared).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.gpd_variance(0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  6.17283950617
  ```
- **Method:** Evaluates the closed formula for the GPD variance.

### `hill_estimator`

- **In plain words:** Estimates how heavy the upper tail is, from the `k` largest values. It is for tails that have no top limit.
- **Call:** `r = ricemath.extreme.hill_estimator(data, k)`, or `[r, err] = ricemath.extreme.hill_estimator(data, k)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `k` | whole number | count | the number of largest values | At least 1, below the length of `data`. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The estimate (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.hill_estimator(data, 3);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.437217397622
  ```
- **Method:** Averages the log of the ratios of the `k` largest values (Hill estimator).

### `intervals_extremal_index`

- **In plain words:** Tells you how much the extreme values come in clusters. 1 means no clusters. A smaller number means longer clusters.
- **Call:** `r = ricemath.extreme.intervals_extremal_index(data, threshold)`, or `[r, err] = ricemath.extreme.intervals_extremal_index(data, threshold)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The extremal index (no unit), between 0 and 1.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.intervals_extremal_index(data, 5);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  1
  ```
- **Method:** Uses the intervals estimator on the gaps between exceedances.

### `mean_excess`

- **In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.
- **Call:** `r = ricemath.extreme.mean_excess(data, threshold)`, or `[r, err] = ricemath.extreme.mean_excess(data, threshold)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your values, in any order | At least 1 value, all finite. |
  | `threshold` | real scalar | data unit | finite | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The average excess (data unit).
- **Errors:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.mean_excess(data, 4);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  3.63333333333
  ```
- **Method:** Averages `x - threshold` over the values above the threshold.

### `moment_estimator`

- **In plain words:** Estimates the `shape` of the upper tail from the `k` largest values. It works for any sign of the shape.
- **Call:** `r = ricemath.extreme.moment_estimator(data, k)`, or `[r, err] = ricemath.extreme.moment_estimator(data, k)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `k` | whole number | count | the number of largest values | At least 1, below the length of `data`. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The estimate (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.moment_estimator(data, 3);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  -1.73412349451
  ```
- **Method:** Uses the first two moments of the log excesses (moment estimator).

### `pickands_estimator`

- **In plain words:** Estimates the `shape` of the upper tail from three order values that depend on `k`.
- **Call:** `r = ricemath.extreme.pickands_estimator(data, k)`, or `[r, err] = ricemath.extreme.pickands_estimator(data, k)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `k` | whole number | count | the number of largest values | At least 1, and 4 times `k` is at most the length of `data`. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The estimate (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.pickands_estimator(data, 2);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.0473057147784
  ```
- **Method:** Uses the Pickands ratio of order-value gaps.

### `point_process_log_likelihood`

- **In plain words:** Gives the log-likelihood of the point-process model of the values above a threshold.
- **Call:** `r = ricemath.extreme.point_process_log_likelihood(data, threshold, blocks, loc, scale, shape)`, or `[r, err] = ricemath.extreme.point_process_log_likelihood(data, threshold, blocks, loc, scale, shape)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `blocks` | real scalar | number of blocks | the length of the record in blocks | Finite, above 0. |
  | `loc` | real scalar or array | data unit | where the curve sits | Finite. |
  | `scale` | real scalar or array | data unit | how wide the curve is | Finite, above 0. |
  | `shape` | real scalar or array | no unit | how heavy the tail is | Finite. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The log-likelihood (no unit).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.point_process_log_likelihood(data, 2, 1, 0, 2, 0.1);
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Sums the Poisson rate and the density terms of the exceedances.

### `runs_cluster_count`

- **In plain words:** Counts the clusters of values above a threshold. A run of `run` values below the threshold ends a cluster.
- **Call:** `r = ricemath.extreme.runs_cluster_count(data, threshold, run)`, or `[r, err] = ricemath.extreme.runs_cluster_count(data, threshold, run)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `run` | whole number | count | the run length that ends a cluster | At least 1. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The number of clusters (a whole number, in the selected precision).
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.runs_cluster_count(data, 5, 1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  1
  ```
- **Method:** Scans the data once with the runs rule.

### `runs_extremal_index`

- **In plain words:** Tells you how much the extreme values come in clusters, with the runs rule. 1 means no clusters.
- **Call:** `r = ricemath.extreme.runs_extremal_index(data, threshold, run)`, or `[r, err] = ricemath.extreme.runs_extremal_index(data, threshold, run)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample | At least 1 value, all finite. Ascending for fits and tail estimators; time order for runs and intervals. |
  | `threshold` | real scalar | data unit | the high value | Finite. |
  | `run` | whole number | count | the run length that ends a cluster | At least 1. |

- **Result:** A `double` scalar, or an array of the input shape for array inputs. The extremal index (no unit), between 0 and 1.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [2.4 2.9 3.3 3.8 4.6 5.1 6.3 7.9 9.4 12.5];
  result = ricemath.extreme.runs_extremal_index(data, 5, 1);
  fprintf('%.12g\n', result);
  ```

  <!-- expected output of the example above -->
  ```text
  0.2
  ```
- **Method:** Counts the clusters that a run of `run` values below the threshold separates.

### `sample_l_moments`

- **In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.
- **Call:** `r = ricemath.extreme.sample_l_moments(data)`, or `[r, err] = ricemath.extreme.sample_l_moments(data)` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | real vector | data unit | your sample, in ascending order | At least 3 values, all finite. |

- **Result:** A scalar struct. The four L-moment fields.
  Fields: `l1`, `l2`, `l3`, `t3`.
- **Errors:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  data = [20.1 22.4 23 24.8 26.3 27.9 31.2 35.6];
  result = ricemath.extreme.sample_l_moments(data);
  fprintf('l1: %.12g\n', result.l1);
  fprintf('l2: %.12g\n', result.l2);
  fprintf('l3: %.12g\n', result.l3);
  fprintf('t3: %.12g\n', result.t3);
  ```

  <!-- expected output of the example above -->
  ```text
  l1: 26.4125
  l2: 3.0125
  l3: 0.630357142857
  t3: 0.209247184351
  ```
- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### `version`

- **In plain words:** Gives the version of the library as text.
- **Call:** `r = ricemath.extreme.version()`, or `[r, err] = ricemath.extreme.version()` to get the error as a value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | none | none | none | This call takes no input. | none |

- **Result:** A character row vector.
- **Errors:** An input is not finite, has the wrong length, or breaks a limit in the table. The error identifier is `ricemath:extreme:invalid_input` (or `no_value` or `no_convergence` where the cause says so). Catch it with `try` and `catch`, or read `err` when you ask for two outputs. Correct the input that `err.field` names. A wrong argument count or class always raises an error.
- **Example:**

  ```matlab
  result = ricemath.extreme.version();
  fprintf('%.12g\n', result);
  ```

  Run this call in MATLAB or Octave to see the result.
- **Method:** Returns the version string of the C library.

## Errors

A C error is an invalid input, a value that does not exist, or a solver that did not converge. With one output, the call raises an error with the identifier `ricemath:extreme:<kind_name>`. The kinds are `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic` and `unknown_error`.

With two outputs, `[r, err] = ...` gives `r = []` and a struct `err` for a C error. On success `err` is `[]`. The struct has these fields:

- `status`: the status number.
- `kind_name`: the kind, for example `invalid_input`.
- `message`: the full text.
- `field`: the name of the input at fault.
- `reason`: why the input is not valid.
- `position`: the zero-based C argument position, when it is set. Sample lengths count as arguments.
- `expected`, `found`, `index`, `expected_value` and `found_value`: only when the C error sets them.

A wrong argument count, class or shape raises an error in both forms. Catch an error with `try ... catch caught ... end` and read `caught.identifier`. See [the C API](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) for the status numbers.

## Number types

- Inputs are real, full arrays. They are cast to `double`. If any input is `single`, all inputs and all results are `single`.
- Integer and logical inputs are converted. A count, such as `k`, `r` or `run`, must be a whole number that fits a `size_t`.
- `runs_cluster_count` gives a count in the selected precision.
- Single precision rounds the inputs first, then computes in single precision.

## Differences between MATLAB and Octave

- Install: Octave installs a package with `pkg install` and loads it with `pkg load`. MATLAB uses `addpath` with a separate MEX file.
- Build: Octave uses `mkoctfile --mex`. MATLAB uses `mex -R2018a`.
- A MEX file for Octave does not load in MATLAB, and the reverse.
- The functions, the inputs, the results and the error identifiers are the same.

## Accuracy

The library calls the same Rust code for each language and keeps its result bits. The Rust code uses the `libm` library for exp, log and the other functions, so the results are the same on each platform. We compared the MATLAB and Octave results with the Rust results for the stored reference cases, in double and single precision. We compared the raw bits, the status codes, the details and the messages. They are equal. This shows that the cases work. It does not prove a bound for all inputs. For the error of the numbers against independent reference values, see [the README of the library](https://github.com/ricemath/ricemath-extreme/blob/main/README.md). For help to choose and read the results, see [the guides](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/index.md).

## Measured inputs

Twenty-five functions also take measured inputs through the same names: the density, log density, CDF, survival function and quantile of both families, the four moments, the two L-kurtosis functions, the L-moments, the return levels and periods, `gpd_mean_excess` and the two return level gradients. The functions that fit data, and the sample functions, do not.

Put a scalar struct with the fields `value` and `std_dev` where a number goes. Plain numbers and structs can be mixed in the original argument order. A plain number is exact. The measured inputs are independent of each other. A struct array is rejected.

Plain call and measured call side by side:

```matlab
plain = ricemath.extreme.gev_return_level(100, 10, 2, 0.1);
measured = ricemath.extreme.gev_return_level(100, struct('value', 10, 'std_dev', 0.5), 2, struct('value', 0.1, 'std_dev', 0.02));
printf('%.6f %.6f %.6f\n', plain, measured.value, measured.std_dev);
```

The plain call is unchanged: it takes numbers, returns an array of the same class and gives the same bits as before. The measured call returns a struct with `value`, `std_dev` and `gradient`. `value` equals the plain result for the same nominal inputs. `gradient` is a row vector with the derivative of the output with respect to each input, in the argument order. The `std_dev` of a call whose structs all have `std_dev` 0 is 0. A measured call takes scalars only, and it computes in double precision.

The two inputs `loc` and `shape` above are treated as independent. If your inputs are correlated, for example the parameters of one fit, use the gradient with your own covariance matrix. The variance of the output is `g * C * g'`, with `g` the gradient row and `C` the covariance of the inputs. A plain number counts as exact and has a row and a column of zeros.

```matlab
% Covariance of (period, loc, scale, shape). Period is exact.
cov_in = [0 0 0 0; 0 0.25 0.05 0; 0 0.05 0.04 0; 0 0 0 0.0004];
r = ricemath.extreme.gev_return_level(100, struct('value', 10, 'std_dev', 0.5), struct('value', 2, 'std_dev', 0.2), struct('value', 0.1, 'std_dev', 0.02));
printf('std_dev with correlation: %.6f\n', sqrt(r.gradient * cov_in * r.gradient'));
```

Notes on the result:

- `near_limit`: when the nominal value of an input is valid but its value plus or minus 2 standard deviations leaves the range of that input, you get the full result and a warning with the identifier `ricemath:extreme:near_limit` that names the input.
- Near a seam where the formula changes, for example shape 0, the call uses the complete side combination that gives the largest deviation. When the runtime step is at most 0.01 of the nominal value, it warns `near_limit` and returns the value plus the step, with the gradient scaled to match.
- Near a jump above that size, the affected outputs are `NaN`, the result has an `unavailable` struct from the output name to its reason, and the other outputs stay valid. The L-moments and the gradient functions return one such struct per output name (`l1`, `l2`, `l3` or `loc`/`rate`, `scale`, `shape`). A call with no available output raises an error.
- A `std_dev` that is negative, infinite or NaN raises `ricemath:extreme:invalid_input` and the message names `std_dev`. A nominal value outside the range and every other core error give the same errors as a plain call.
- A RiceMath Uncertain handle stored in a plain `double` cannot be recognized: the call sees only a number and treats it as exact. Pass structs, or use the gradient with your own covariance as shown above.

## Release notes

No version of this binding is released. It is not in a package registry, and it has no version number of its own. Build it from a checkout, as the Install section shows. The newest changes of the library are in [CHANGELOG.md](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-extreme/issues).

## Technical notes

The notes below are for people who build or change the binding.

- The functions call the C exports of the Rust C library. The table below lists the double export of each function. The single export adds `_f32`. Output pointers, C detail pointers and sample lengths are implicit in MATLAB.
- The wrappers in `matlab/generated` come from `tools/matlab/gen_mex.py`. Never edit them. `python3 -I tools/matlab/gen_mex.py --check` finds a change.
- The package builder stages the wrappers, the static-linked MEX, an INDEX from `tools/matlab/gen_mex.py --list`, and both licences. It cleans the staging on failure. It checks the version against `Cargo.toml`.
- Tests isolate the package prefix and list files in a disposable Octave process. A normal local install uses the package folder of the user.
- The gate has no MATLAB licence. The MATLAB build and `checkcode` are owner steps (D54).
- `run_tests` finds each `matlab/tests/test_*.m` and runs its `%!test` blocks. `test_docs.m` checks the example source, the output with line diagnostics, every example of this page, and the API coverage. `tests/matlab_page.rs` replays the examples through the Rust code. `test_pkg.m` builds, installs, loads and calls the package, then uninstalls it. Each of these tests must finish within one minute.
- The gate runs `nice -n 10 tools/gate.sh`. It checks `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab`, the gateway C lint (GCC, clang-tidy, cppcheck), the MEX build and the replay of the stored cases. Success ends with `GATE GREEN`.
- Lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
- Single conversion rounds before the computation. The replay checks bits in both precisions against native Rust.

| C export (double) | MATLAB call |
|---|---|
| `rm_extreme_gev_cdf` | `ricemath.extreme.gev_cdf(x, loc, scale, shape)` |
| `rm_extreme_gev_fit_mle` | `ricemath.extreme.gev_fit_mle(data)` |
| `rm_extreme_gev_fit_pwm` | `ricemath.extreme.gev_fit_pwm(data)` |
| `rm_extreme_gev_l_kurtosis` | `ricemath.extreme.gev_l_kurtosis(shape)` |
| `rm_extreme_gev_l_moments` | `ricemath.extreme.gev_l_moments(loc, scale, shape)` |
| `rm_extreme_gev_ln_pdf` | `ricemath.extreme.gev_ln_pdf(x, loc, scale, shape)` |
| `rm_extreme_gev_log_likelihood` | `ricemath.extreme.gev_log_likelihood(data, loc, scale, shape)` |
| `rm_extreme_gev_mean` | `ricemath.extreme.gev_mean(loc, scale, shape)` |
| `rm_extreme_gev_observed_information` | `ricemath.extreme.gev_observed_information(data, loc, scale, shape)` |
| `rm_extreme_gev_pdf` | `ricemath.extreme.gev_pdf(x, loc, scale, shape)` |
| `rm_extreme_gev_quantile` | `ricemath.extreme.gev_quantile(p, loc, scale, shape)` |
| `rm_extreme_gev_r_largest_log_likelihood` | `ricemath.extreme.gev_r_largest_log_likelihood(data, r, loc, scale, shape)` |
| `rm_extreme_gev_return_level` | `ricemath.extreme.gev_return_level(period, loc, scale, shape)` |
| `rm_extreme_gev_return_level_gradient` | `ricemath.extreme.gev_return_level_gradient(period, loc, scale, shape)` |
| `rm_extreme_gev_return_level_interval` | `ricemath.extreme.gev_return_level_interval(period, loc, scale, shape, cov, z)` |
| `rm_extreme_gev_return_level_variance` | `ricemath.extreme.gev_return_level_variance(period, loc, scale, shape, cov)` |
| `rm_extreme_gev_return_period` | `ricemath.extreme.gev_return_period(level, loc, scale, shape)` |
| `rm_extreme_gev_score` | `ricemath.extreme.gev_score(data, loc, scale, shape)` |
| `rm_extreme_gev_sf` | `ricemath.extreme.gev_sf(x, loc, scale, shape)` |
| `rm_extreme_gev_variance` | `ricemath.extreme.gev_variance(loc, scale, shape)` |
| `rm_extreme_gpd_cdf` | `ricemath.extreme.gpd_cdf(x, loc, scale, shape)` |
| `rm_extreme_gpd_fit_mle` | `ricemath.extreme.gpd_fit_mle(data, threshold)` |
| `rm_extreme_gpd_fit_pwm` | `ricemath.extreme.gpd_fit_pwm(data, threshold)` |
| `rm_extreme_gpd_l_kurtosis` | `ricemath.extreme.gpd_l_kurtosis(shape)` |
| `rm_extreme_gpd_l_moments` | `ricemath.extreme.gpd_l_moments(loc, scale, shape)` |
| `rm_extreme_gpd_ln_pdf` | `ricemath.extreme.gpd_ln_pdf(x, loc, scale, shape)` |
| `rm_extreme_gpd_log_likelihood` | `ricemath.extreme.gpd_log_likelihood(data, threshold, scale, shape)` |
| `rm_extreme_gpd_mean` | `ricemath.extreme.gpd_mean(loc, scale, shape)` |
| `rm_extreme_gpd_mean_excess` | `ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)` |
| `rm_extreme_gpd_observed_information` | `ricemath.extreme.gpd_observed_information(data, threshold, scale, shape)` |
| `rm_extreme_gpd_pdf` | `ricemath.extreme.gpd_pdf(x, loc, scale, shape)` |
| `rm_extreme_gpd_profile_log_likelihood` | `ricemath.extreme.gpd_profile_log_likelihood(data, threshold, shape)` |
| `rm_extreme_gpd_quantile` | `ricemath.extreme.gpd_quantile(p, loc, scale, shape)` |
| `rm_extreme_gpd_return_level` | `ricemath.extreme.gpd_return_level(period, rate, threshold, scale, shape)` |
| `rm_extreme_gpd_return_level_gradient` | `ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)` |
| `rm_extreme_gpd_return_level_interval` | `ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)` |
| `rm_extreme_gpd_return_level_variance` | `ricemath.extreme.gpd_return_level_variance(period, rate, threshold, scale, shape, cov)` |
| `rm_extreme_gpd_return_period` | `ricemath.extreme.gpd_return_period(level, rate, threshold, scale, shape)` |
| `rm_extreme_gpd_score` | `ricemath.extreme.gpd_score(data, threshold, scale, shape)` |
| `rm_extreme_gpd_sf` | `ricemath.extreme.gpd_sf(x, loc, scale, shape)` |
| `rm_extreme_gpd_shape_profile_interval` | `ricemath.extreme.gpd_shape_profile_interval(data, threshold, critical)` |
| `rm_extreme_gpd_variance` | `ricemath.extreme.gpd_variance(loc, scale, shape)` |
| `rm_extreme_hill_estimator` | `ricemath.extreme.hill_estimator(data, k)` |
| `rm_extreme_intervals_extremal_index` | `ricemath.extreme.intervals_extremal_index(data, threshold)` |
| `rm_extreme_mean_excess` | `ricemath.extreme.mean_excess(data, threshold)` |
| `rm_extreme_moment_estimator` | `ricemath.extreme.moment_estimator(data, k)` |
| `rm_extreme_pickands_estimator` | `ricemath.extreme.pickands_estimator(data, k)` |
| `rm_extreme_point_process_log_likelihood` | `ricemath.extreme.point_process_log_likelihood(data, threshold, blocks, loc, scale, shape)` |
| `rm_extreme_runs_cluster_count` | `ricemath.extreme.runs_cluster_count(data, threshold, run)` |
| `rm_extreme_runs_extremal_index` | `ricemath.extreme.runs_extremal_index(data, threshold, run)` |
| `rm_extreme_sample_l_moments` | `ricemath.extreme.sample_l_moments(data)` |
| `rm_extreme_version` | `ricemath.extreme.version()` |


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
