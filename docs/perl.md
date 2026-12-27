# Math::RiceMath::Extreme, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

## Install

Install the C library before you install the Perl module. Download a prebuilt library from the [release page](https://github.com/ricemath/ricemath-extreme/releases). Set `RICEMATH_EXTREME_LIB` to its full path. You can also install the C library on your system and make it available to the dynamic loader.

Install the module from CPAN with this command:

```sh
cpanm Math::RiceMath::Extreme
```

See [Math::RiceMath::Extreme on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Extreme).

To build from a source checkout, follow these steps:

1. Build the C library: `cargo build --release -p ricemath-extreme-capi`.
2. Install FFI::Platypus 2.00 or newer. The tests also need Test2::V0.
3. Set `RICEMATH_EXTREME_LIB` to the path of `libricemath_extreme_capi.so`, or keep the library in `target/release/` of the checkout.

The module runs where Rust, a C toolchain and FFI::Platypus work. It is built and tested on Linux.

Import line:

```perl
use Math::RiceMath::Extreme qw(gev_cdf);
```

Run a script with `perl -I perl/lib script.pl`.

## Quick start

A program that gets a result (the level that a GEV curve with loc 10, scale 2 and shape 0.1 passes in 1 of 100 blocks):

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_quantile);
printf "%.6f\n", gev_quantile( 0.99, 10, 2, 0.1 );
```

```text
21.681952
```

A program that shows an error:

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_pdf);

# A scale of 0 or below is not valid.
my $ok    = eval { gev_pdf( 0, 0, -1, 0 ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Extreme::Error') ) {
    print "caught: ", $error->kind_name, "\n";
    print "field: ", $error->field, "\n";
}
```

```text
caught: invalid_input
field: scale
```

## Functions

Arguments follow this order: the data or the value first, then the curve numbers. `data` is an array reference. Sample L-moments, PWM fits and tail estimators need ascending data. Every function has a double precision name and a single precision name with the suffix `_f32`. Single precision uses 32-bit numbers.

| Function | Single precision | Arguments | Result |
|---|---|---|---|
| [`gev_pdf`](#gev_pdf) | `gev_pdf_f32` | x, loc, scale, shape | number |
| [`gev_ln_pdf`](#gev_ln_pdf) | `gev_ln_pdf_f32` | x, loc, scale, shape | number |
| [`gev_cdf`](#gev_cdf) | `gev_cdf_f32` | x, loc, scale, shape | number |
| [`gev_sf`](#gev_sf) | `gev_sf_f32` | x, loc, scale, shape | number |
| [`gev_quantile`](#gev_quantile) | `gev_quantile_f32` | p, loc, scale, shape | number |
| [`gpd_pdf`](#gpd_pdf) | `gpd_pdf_f32` | x, loc, scale, shape | number |
| [`gpd_ln_pdf`](#gpd_ln_pdf) | `gpd_ln_pdf_f32` | x, loc, scale, shape | number |
| [`gpd_cdf`](#gpd_cdf) | `gpd_cdf_f32` | x, loc, scale, shape | number |
| [`gpd_sf`](#gpd_sf) | `gpd_sf_f32` | x, loc, scale, shape | number |
| [`gpd_quantile`](#gpd_quantile) | `gpd_quantile_f32` | p, loc, scale, shape | number |
| [`gev_log_likelihood`](#gev_log_likelihood) | `gev_log_likelihood_f32` | data, loc, scale, shape | number |
| [`gpd_log_likelihood`](#gpd_log_likelihood) | `gpd_log_likelihood_f32` | data, threshold, scale, shape | number |
| [`gev_r_largest_log_likelihood`](#gev_r_largest_log_likelihood) | `gev_r_largest_log_likelihood_f32` | data, r, loc, scale, shape | number |
| [`point_process_log_likelihood`](#point_process_log_likelihood) | `point_process_log_likelihood_f32` | data, threshold, blocks, loc, scale, shape | number |
| [`gev_score`](#gev_score) | `gev_score_f32` | data, loc, scale, shape | [loc, scale, shape] |
| [`gev_observed_information`](#gev_observed_information) | `gev_observed_information_f32` | data, loc, scale, shape | 3 by 3 rows |
| [`gpd_score`](#gpd_score) | `gpd_score_f32` | data, threshold, scale, shape | [scale, shape] |
| [`gpd_observed_information`](#gpd_observed_information) | `gpd_observed_information_f32` | data, threshold, scale, shape | 2 by 2 rows |
| [`gpd_fit_mle`](#gpd_fit_mle) | `gpd_fit_mle_f32` | data, threshold | params |
| [`gpd_profile_log_likelihood`](#gpd_profile_log_likelihood) | `gpd_profile_log_likelihood_f32` | data, threshold, shape | [scale, log_likelihood] |
| [`gpd_shape_profile_interval`](#gpd_shape_profile_interval) | `gpd_shape_profile_interval_f32` | data, threshold, critical | [lower, upper] |
| [`gev_mean`](#gev_mean) | `gev_mean_f32` | loc, scale, shape | number |
| [`gev_variance`](#gev_variance) | `gev_variance_f32` | loc, scale, shape | number |
| [`gpd_mean`](#gpd_mean) | `gpd_mean_f32` | loc, scale, shape | number |
| [`gpd_variance`](#gpd_variance) | `gpd_variance_f32` | loc, scale, shape | number |
| [`gev_l_moments`](#gev_l_moments) | `gev_l_moments_f32` | loc, scale, shape | lmoments |
| [`gpd_l_moments`](#gpd_l_moments) | `gpd_l_moments_f32` | loc, scale, shape | lmoments |
| [`gev_l_kurtosis`](#gev_l_kurtosis) | `gev_l_kurtosis_f32` | shape | number |
| [`gpd_l_kurtosis`](#gpd_l_kurtosis) | `gpd_l_kurtosis_f32` | shape | number |
| [`gev_return_level`](#gev_return_level) | `gev_return_level_f32` | period, loc, scale, shape | number |
| [`gpd_return_level`](#gpd_return_level) | `gpd_return_level_f32` | period, rate, threshold, scale, shape | number |
| [`gev_return_level_gradient`](#gev_return_level_gradient) | `gev_return_level_gradient_f32` | period, loc, scale, shape | gradient |
| [`gev_return_level_variance`](#gev_return_level_variance) | `gev_return_level_variance_f32` | period, loc, scale, shape, cov | number |
| [`gpd_return_level_gradient`](#gpd_return_level_gradient) | `gpd_return_level_gradient_f32` | period, rate, threshold, scale, shape | gradient |
| [`gpd_return_level_variance`](#gpd_return_level_variance) | `gpd_return_level_variance_f32` | period, rate, threshold, scale, shape, cov | number |
| [`gev_return_period`](#gev_return_period) | `gev_return_period_f32` | level, loc, scale, shape | number |
| [`gpd_return_period`](#gpd_return_period) | `gpd_return_period_f32` | level, rate, threshold, scale, shape | number |
| [`gev_return_level_interval`](#gev_return_level_interval) | `gev_return_level_interval_f32` | period, loc, scale, shape, cov, z | [lower, upper] |
| [`gpd_return_level_interval`](#gpd_return_level_interval) | `gpd_return_level_interval_f32` | period, rate, threshold, scale, shape, cov, z | [lower, upper] |
| [`sample_l_moments`](#sample_l_moments) | `sample_l_moments_f32` | data | lmoments |
| [`gev_fit_pwm`](#gev_fit_pwm) | `gev_fit_pwm_f32` | data | params |
| [`gpd_fit_pwm`](#gpd_fit_pwm) | `gpd_fit_pwm_f32` | data, threshold | params |
| [`gev_fit_mle`](#gev_fit_mle) | `gev_fit_mle_f32` | data | params |
| [`runs_cluster_count`](#runs_cluster_count) | `runs_cluster_count_f32` | data, threshold, run | count |
| [`runs_extremal_index`](#runs_extremal_index) | `runs_extremal_index_f32` | data, threshold, run | number |
| [`intervals_extremal_index`](#intervals_extremal_index) | `intervals_extremal_index_f32` | data, threshold | number |
| [`mean_excess`](#mean_excess) | `mean_excess_f32` | data, threshold | number |
| [`gpd_mean_excess`](#gpd_mean_excess) | `gpd_mean_excess_f32` | level, threshold, scale, shape | number |
| [`hill_estimator`](#hill_estimator) | `hill_estimator_f32` | data, k | number |
| [`moment_estimator`](#moment_estimator) | `moment_estimator_f32` | data, k | number |
| [`pickands_estimator`](#pickands_estimator) | `pickands_estimator_f32` | data, k | number |

### `gev_pdf`

- **In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.
- **Call:** `gev_pdf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_pdf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The density, in 1 / (data unit). It is 0 beyond the end of the curve.
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_pdf);

printf "%.6f\n", gev_pdf(12, 10, 2, 0.1);
```

```text
0.119182
```

- **Method:** Evaluates the GEV density formula.

### `gev_ln_pdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `gev_ln_pdf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_ln_pdf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The log of the density (no unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_ln_pdf);

printf "%.6f\n", gev_ln_pdf(12, 10, 2, 0.1);
```

```text
-2.127102
```

- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### `gev_cdf`

- **In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.
- **Call:** `gev_cdf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_cdf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). A probability from 0 to 1.
- **Errors:** An input is not finite, or `scale` is 0 or below. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_cdf);

printf "%.6f\n", gev_cdf(12, 10, 2, 0.1);
```

```text
0.680081
```

- **Method:** Evaluates the GEV cumulative formula.

### `gev_sf`

- **In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.
- **Call:** `gev_sf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_sf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). A probability from 0 to 1.
- **Errors:** An input is not finite, or `scale` is 0 or below. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_sf);

printf "%.6f\n", gev_sf(12, 10, 2, 0.1);
```

```text
0.319919
```

- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### `gev_quantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `gev_quantile(p, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_quantile_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | no unit | the cumulative probability | From 0 to 1, with 0 and 1 allowed |
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The value (data unit) that a block maximum stays below with probability `p`.
- **Errors:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_quantile);

printf "%.6f\n", gev_quantile(0.9, 10, 2, 0.1);
```

```text
15.047374
```

- **Method:** Inverts the GEV cumulative formula.

### `gpd_pdf`

- **In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.
- **Call:** `gpd_pdf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_pdf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.
- **Errors:** An input is not finite, or `scale` is 0 or below. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_pdf);

printf "%.6f\n", gpd_pdf(12, 10, 2, 0.1);
```

```text
0.175247
```

- **Method:** Evaluates the GPD density formula.

### `gpd_ln_pdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `gpd_ln_pdf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_ln_pdf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The log of the density (no unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_ln_pdf);

printf "%.6f\n", gpd_ln_pdf(12, 10, 2, 0.1);
```

```text
-1.741559
```

- **Method:** Takes the log of the GPD density in one step.

### `gpd_cdf`

- **In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.
- **Call:** `gpd_cdf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_cdf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.
- **Errors:** An input is not finite, or `scale` is 0 or below. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_cdf);

printf "%.6f\n", gpd_cdf(12, 10, 2, 0.1);
```

```text
0.614457
```

- **Method:** Evaluates the GPD cumulative formula.

### `gpd_sf`

- **In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.
- **Call:** `gpd_sf(x, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_sf_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | data unit | the value to look at | Finite |
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.
- **Errors:** An input is not finite, or `scale` is 0 or below. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_sf);

printf "%.6f\n", gpd_sf(12, 10, 2, 0.1);
```

```text
0.385543
```

- **Method:** Evaluates the GPD survival formula.

### `gpd_quantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `gpd_quantile(p, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_quantile_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | no unit | the cumulative probability | From 0 to 1, with 0 and 1 allowed |
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The value (data unit) that an excess stays below with probability `p`.
- **Errors:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above). Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_quantile);

printf "%.6f\n", gpd_quantile(0.9, 10, 2, 0.1);
```

```text
15.178508
```

- **Method:** Inverts the GPD cumulative formula.

### `gev_log_likelihood`

- **In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.
- **Call:** `gev_log_likelihood(data, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_log_likelihood_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your block maxima, in any order | At least 1 value, all finite |
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The score (no unit).
- **Errors:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_log_likelihood);

printf "%.6f\n", gev_log_likelihood([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 10, 2, 0.1);
```

```text
-19.961569
```

- **Method:** Adds up the log density of each value.

### `gpd_log_likelihood`

- **In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.
- **Call:** `gpd_log_likelihood(data, threshold, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_log_likelihood_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your values, in any order | At least 1 value, all finite and all inside the range of the curve |
| `threshold` | number | data unit | the high value that you chose | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The score (no unit).
- **Errors:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_log_likelihood);

printf "%.6f\n", gpd_log_likelihood([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5, 2, 0.1);
```

```text
-18.529721
```

- **Method:** Adds up the log density of each value.

### `gev_r_largest_log_likelihood`

- **In plain words:** Scores how well a GEV curve fits the r largest values of each block.
- **Call:** `gev_r_largest_log_likelihood(data, r, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_r_largest_log_likelihood_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `r` | integer | count | how many of the largest values of each block are in the data | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_r_largest_log_likelihood);

printf "%.6f\n", gev_r_largest_log_likelihood([9.0, 8.1, 10.2, 9.6, 11.5, 10.9, 13.8, 12.4], 2, 10, 2, 0.1);
```

```text
-13.113151
```

- **Method:** Sums the log of the r-largest density over the blocks.

### `point_process_log_likelihood`

- **In plain words:** Scores how well a curve fits the points above a threshold, with their number in each block.
- **Call:** `point_process_log_likelihood(data, threshold, blocks, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `point_process_log_likelihood_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `blocks` | number | count of blocks | the number of blocks of the data | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(point_process_log_likelihood);

printf "%.6f\n", point_process_log_likelihood([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 5, 10, 10, 2, 0.1);
```

```text
-189.323997
```

- **Method:** Evaluates the point process log-likelihood.

### `gev_score`

- **In plain words:** Gives the slope of the GEV log-likelihood for each of the three numbers.
- **Call:** `gev_score(data, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_score_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** an array ref [loc, scale, shape]. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_score);

my $r = gev_score([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 10, 2, 0.1);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
0.477221 -0.846400 -0.767331
```

- **Method:** Takes the first derivatives of the GEV log-likelihood.

### `gev_observed_information`

- **In plain words:** Gives how sharply the GEV log-likelihood bends at a fit.
- **Call:** `gev_observed_information(data, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_observed_information_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** an array ref 3 by 3 rows. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_observed_information);

my $r = gev_observed_information([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 10, 2, 0.1);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$_} for @{$r};
```

```text
2.182786 -0.672111 0.298494
-0.672111 2.497440 1.141367
0.298494 1.141367 4.385013
```

- **Method:** Takes the second derivatives of the GEV log-likelihood, with a minus sign.

### `gpd_score`

- **In plain words:** Gives the slope of the GPD log-likelihood for scale and shape.
- **Call:** `gpd_score(data, threshold, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_score_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** an array ref [scale, shape]. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_score);

my $r = gpd_score([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5, 2, 0.1);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
1.793597 2.169368
```

- **Method:** Takes the first derivatives of the GPD log-likelihood.

### `gpd_observed_information`

- **In plain words:** Gives how sharply the GPD log-likelihood bends at a fit.
- **Call:** `gpd_observed_information(data, threshold, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_observed_information_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** an array ref 2 by 2 rows. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_observed_information);

my $r = gpd_observed_information([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5, 2, 0.1);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$_} for @{$r};
```

```text
3.213966 6.325707
6.325707 22.211330
```

- **Method:** Takes the second derivatives of the GPD log-likelihood, with a minus sign.

### `gpd_fit_mle`

- **In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.
- **Call:** `gpd_fit_mle(data, threshold)` from `Math::RiceMath::Extreme`. Single precision: `gpd_fit_mle_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your values, in any order | At least 3 values, all finite and all at least the threshold, not all equal |
| `threshold` | number | data unit | the high value that you chose | Finite |

- **Result:** a hash ref with the keys `loc`, `scale` and `shape` (numbers). The fitted `loc` (equal to the threshold), `scale` and `shape`.
- **Errors:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_fit_mle);

my $r = gpd_fit_mle([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5);
printf "loc=%.6f scale=%.6f shape=%.6f\n", @{$r}{qw(loc scale shape)};
```

```text
loc=5.000000 scale=4.640885 shape=-0.359268
```

- **Method:** Maximum likelihood, with a numerical search.

### `gpd_profile_log_likelihood`

- **In plain words:** Gives the best scale and the log-likelihood for one fixed shape.
- **Call:** `gpd_profile_log_likelihood(data, threshold, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_profile_log_likelihood_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** an array ref [scale, log_likelihood]. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_profile_log_likelihood);

my $r = gpd_profile_log_likelihood([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5, 0.1);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
3.125894 -17.768896
```

- **Method:** Maximises the GPD log-likelihood over the scale for the given shape.

### `gpd_shape_profile_interval`

- **In plain words:** Gives a range for the shape from the profile log-likelihood.
- **Call:** `gpd_shape_profile_interval(data, threshold, critical)` from `Math::RiceMath::Extreme`. Single precision: `gpd_shape_profile_interval_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `critical` | number | none | the cut-off of the profile score | the library checks it; a bad value throws an error |

- **Result:** an array ref [lower, upper]. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_shape_profile_interval);

my $r = gpd_shape_profile_interval([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5, 0.5);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
-0.754166 0.011186
```

- **Method:** Finds the two shapes where the profile log-likelihood falls by the critical value.

### `gev_mean`

- **In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.
- **Call:** `gev_mean(loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_mean_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite, below 1 |

- **Result:** a number (Perl float). The mean (data unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_mean);

printf "%.6f\n", gev_mean(10, 2, 0.1);
```

```text
11.372574
```

- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### `gev_variance`

- **In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.
- **Call:** `gev_variance(loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_variance_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite, below 1/2 |

- **Result:** a number (Perl float). The variance (data unit squared).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_variance);

printf "%.6f\n", gev_variance(10, 2, 0.1);
```

```text
8.904964
```

- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### `gpd_mean`

- **In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.
- **Call:** `gpd_mean(loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_mean_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite, below 1 |

- **Result:** a number (Perl float). The mean (data unit).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_mean);

printf "%.6f\n", gpd_mean(10, 2, 0.1);
```

```text
12.222222
```

- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### `gpd_variance`

- **In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.
- **Call:** `gpd_variance(loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_variance_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite, below 1/2 |

- **Result:** a number (Perl float). The variance (data unit squared).
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_variance);

printf "%.6f\n", gpd_variance(10, 2, 0.1);
```

```text
6.172840
```

- **Method:** Evaluates the closed formula for the GPD variance.

### `gev_l_moments`

- **In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `gev_l_moments(loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_l_moments_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite, below 1 |

- **Result:** a hash ref with the keys `l1`, `l2`, `l3` and `t3` (numbers). The four L-moment fields, in data units except `t3`.
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_l_moments);

my $r = gev_l_moments(10, 2, 0.1);
printf "l1=%.6f l2=%.6f l3=%.6f t3=%.6f\n", @{$r}{qw(l1 l2 l3 t3)};
```

```text
l1=11.372574 l2=1.533984 l3=0.361751 t3=0.235825
```

- **Method:** Evaluates the closed formulas for the GEV L-moments.

### `gpd_l_moments`

- **In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `gpd_l_moments(loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_l_moments_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | number | data unit | the threshold | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite, below 1 |

- **Result:** a hash ref with the keys `l1`, `l2`, `l3` and `t3` (numbers). The four L-moment fields, in data units except `t3`.
- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_l_moments);

my $r = gpd_l_moments(10, 2, 0.1);
printf "l1=%.6f l2=%.6f l3=%.6f t3=%.6f\n", @{$r}{qw(l1 l2 l3 t3)};
```

```text
l1=12.222222 l2=1.169591 l3=0.443638 t3=0.379310
```

- **Method:** Evaluates the closed formulas for the GPD L-moments.

### `gev_l_kurtosis`

- **In plain words:** Gives the L-kurtosis of a GEV curve for a shape.
- **Call:** `gev_l_kurtosis(shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_l_kurtosis_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_l_kurtosis);

printf "%.6f\n", gev_l_kurtosis(0.1);
```

```text
0.179743
```

- **Method:** Evaluates the L-kurtosis formula of the GEV distribution.

### `gpd_l_kurtosis`

- **In plain words:** Gives the L-kurtosis of a GPD curve for a shape.
- **Call:** `gpd_l_kurtosis(shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_l_kurtosis_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_l_kurtosis);

printf "%.6f\n", gpd_l_kurtosis(0.1);
```

```text
0.204244
```

- **Method:** Evaluates the L-kurtosis formula of the GPD distribution.

### `gev_return_level`

- **In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".
- **Call:** `gev_return_level(period, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_return_level_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | number of blocks, such as years | finite, above 1 | none |
| `loc` | number | data unit | where the curve sits | Finite |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The return level (data unit).
- **Errors:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_return_level);

printf "%.6f\n", gev_return_level(100, 10, 2, 0.1);
```

```text
21.681952
```

- **Method:** Takes the quantile at `1 - 1 / period`.

### `gpd_return_level`

- **In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.
- **Call:** `gpd_return_level(period, rate, threshold, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_return_level_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | number of observations | finite, above 0 | none |
| `rate` | number | no unit | the share of observations above the threshold | Finite, above 0, at most 1 |
| `threshold` | number | data unit | finite | none |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite |

- **Result:** a number (Perl float). The return level (data unit).
- **Errors:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_return_level);

printf "%.6f\n", gpd_return_level(100, 0.1, 5, 2, 0.1);
```

```text
10.178508
```

- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### `gev_return_level_gradient`

- **In plain words:** Gives how the return level changes when each GEV number changes.
- **Call:** `gev_return_level_gradient(period, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_return_level_gradient_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | time unit of your records | the return period | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** an array ref of 3 numbers. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_return_level_gradient);

my $r = gev_return_level_gradient(100, 10, 2, 0.1);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
1.000000 5.840976 28.922184
```

- **Method:** Takes the derivatives of the GEV return level.

### `gev_return_level_variance`

- **In plain words:** Gives the variance of the return level from the covariance of the fit.
- **Call:** `gev_return_level_variance(period, loc, scale, shape, cov)` from `Math::RiceMath::Extreme`. Single precision: `gev_return_level_variance_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | time unit of your records | the return period | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |
| `cov` | array ref, 3 by 3 numbers | squares of the parameter units | the covariance of the fitted numbers | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_return_level_variance);

printf "%.6f\n", gev_return_level_variance(100, 10, 2, 0.1, [[0.04,0,0],[0,0.02,0],[0,0,0.001]]);
```

```text
1.558833
```

- **Method:** Applies the delta method with the gradient of the return level.

### `gpd_return_level_gradient`

- **In plain words:** Gives how the GPD return level changes when each number changes.
- **Call:** `gpd_return_level_gradient(period, rate, threshold, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_return_level_gradient_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | time unit of your records | the return period | the library checks it; a bad value throws an error |
| `rate` | number | none | the share of observations above the threshold | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** an array ref of 3 numbers. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_return_level_gradient);

my $r = gpd_return_level_gradient(100, 0.1, 5, 2, 0.1);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
25.178508 2.589254 6.190575
```

- **Method:** Takes the derivatives of the GPD return level.

### `gpd_return_level_variance`

- **In plain words:** Gives the variance of the GPD return level from the covariance of the fit.
- **Call:** `gpd_return_level_variance(period, rate, threshold, scale, shape, cov)` from `Math::RiceMath::Extreme`. Single precision: `gpd_return_level_variance_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | time unit of your records | the return period | the library checks it; a bad value throws an error |
| `rate` | number | none | the share of observations above the threshold | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |
| `cov` | array ref, 3 by 3 numbers | squares of the parameter units | the covariance of the fitted numbers | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_return_level_variance);

printf "%.6f\n", gpd_return_level_variance(100, 0.1, 5, 2, 0.1, [[0.04,0,0],[0,0.02,0],[0,0,0.001]]);
```

```text
25.530699
```

- **Method:** Applies the delta method with the gradient of the return level.

### `gev_return_period`

- **In plain words:** Gives the return period of a level.
- **Call:** `gev_return_period(level, loc, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gev_return_period_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | number | data unit | the level to look at | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_return_period);

printf "%.6f\n", gev_return_period(16, 10, 2, 0.1);
```

```text
14.291894
```

- **Method:** Inverts the GEV return level formula.

### `gpd_return_period`

- **In plain words:** Gives the return period of a level in a GPD model.
- **Call:** `gpd_return_period(level, rate, threshold, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_return_period_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | number | data unit | the level to look at | the library checks it; a bad value throws an error |
| `rate` | number | none | the share of observations above the threshold | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_return_period);

printf "%.6f\n", gpd_return_period(16, 0.1, 5, 2, 0.1);
```

```text
800.418249
```

- **Method:** Inverts the GPD return level formula.

### `gev_return_level_interval`

- **In plain words:** Gives a range for the return level.
- **Call:** `gev_return_level_interval(period, loc, scale, shape, cov, z)` from `Math::RiceMath::Extreme`. Single precision: `gev_return_level_interval_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | time unit of your records | the return period | the library checks it; a bad value throws an error |
| `loc` | number | data unit | where the curve sits | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |
| `cov` | array ref, 3 by 3 numbers | squares of the parameter units | the covariance of the fitted numbers | the library checks it; a bad value throws an error |
| `z` | number | none | the normal quantile for the interval | the library checks it; a bad value throws an error |

- **Result:** an array ref [lower, upper]. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_return_level_interval);

my $r = gev_return_level_interval(100, 10, 2, 0.1, [[0.04,0,0],[0,0.02,0],[0,0,0.001]], 1.96);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
19.234829 24.129076
```

- **Method:** Uses the delta-method variance and the normal quantile z.

### `gpd_return_level_interval`

- **In plain words:** Gives a range for the GPD return level.
- **Call:** `gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)` from `Math::RiceMath::Extreme`. Single precision: `gpd_return_level_interval_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | time unit of your records | the return period | the library checks it; a bad value throws an error |
| `rate` | number | none | the share of observations above the threshold | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `scale` | number | data unit | how wide the curve is | the library checks it; a bad value throws an error |
| `shape` | number | none | how heavy the tail is | the library checks it; a bad value throws an error |
| `cov` | array ref, 3 by 3 numbers | squares of the parameter units | the covariance of the fitted numbers | the library checks it; a bad value throws an error |
| `z` | number | none | the normal quantile for the interval | the library checks it; a bad value throws an error |

- **Result:** an array ref [lower, upper]. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_return_level_interval);

my $r = gpd_return_level_interval(100, 0.1, 5, 2, 0.1, [[0.04,0,0],[0,0.02,0],[0,0,0.001]], 1.96);
printf "%s\n", join q{ }, map { sprintf '%.6f', $_ } @{$r};
```

```text
0.275037 20.081979
```

- **Method:** Uses the delta-method variance and the normal quantile z.

### `sample_l_moments`

- **In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.
- **Call:** `sample_l_moments(data)` from `Math::RiceMath::Extreme`. Single precision: `sample_l_moments_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample, in ascending order | At least 3 values, all finite |

- **Result:** a hash ref with the keys `l1`, `l2`, `l3` and `t3` (numbers). The four L-moment fields.
- **Errors:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(sample_l_moments);

my $r = sample_l_moments([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9]);
printf "l1=%.6f l2=%.6f l3=%.6f t3=%.6f\n", @{$r}{qw(l1 l2 l3 t3)};
```

```text
l1=11.266667 l2=1.458333 l3=0.272619 t3=0.186939
```

- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### `gev_fit_pwm`

- **In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.
- **Call:** `gev_fit_pwm(data)` from `Math::RiceMath::Extreme`. Single precision: `gev_fit_pwm_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your block maxima, in ascending order | At least 3 values, all finite |

- **Result:** a hash ref with the keys `loc`, `scale` and `shape` (numbers). The fitted `loc`, `scale` and `shape`.
- **Errors:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_fit_pwm);

my $r = gev_fit_pwm([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9]);
printf "loc=%.6f scale=%.6f shape=%.6f\n", @{$r}{qw(loc scale shape)};
```

```text
loc=10.027385 scale=2.052217 shape=0.026300
```

- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### `gpd_fit_pwm`

- **In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.
- **Call:** `gpd_fit_pwm(data, threshold)` from `Math::RiceMath::Extreme`. Single precision: `gpd_fit_pwm_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your values, in ascending order | At least 3 values, all finite and all at least the threshold |
| `threshold` | number | data unit | the high value that you chose | Finite |

- **Result:** a hash ref with the keys `loc`, `scale` and `shape` (numbers). The fitted `loc` (equal to the threshold), `scale` and `shape`.
- **Errors:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_fit_pwm);

my $r = gpd_fit_pwm([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5);
printf "loc=%.6f scale=%.6f shape=%.6f\n", @{$r}{qw(loc scale shape)};
```

```text
loc=5.000000 scale=3.139953 shape=0.059190
```

- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### `gev_fit_mle`

- **In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.
- **Call:** `gev_fit_mle(data)` from `Math::RiceMath::Extreme`. Single precision: `gev_fit_mle_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your block maxima, in any order | At least 3 values, all finite, not all equal |

- **Result:** a hash ref with the keys `loc`, `scale` and `shape` (numbers). The fitted `loc`, `scale` and `shape`.
- **Errors:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_fit_mle);

my $r = gev_fit_mle([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9]);
printf "loc=%.6f scale=%.6f shape=%.6f\n", @{$r}{qw(loc scale shape)};
```

```text
loc=10.175152 scale=1.842612 shape=0.007662
```

- **Method:** Maximum likelihood, with a numerical search.

### `runs_cluster_count`

- **In plain words:** Counts the clusters of values above a threshold.
- **Call:** `runs_cluster_count(data, threshold, run)` from `Math::RiceMath::Extreme`. Single precision: `runs_cluster_count_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `run` | integer | count of observations | the run length: how many values below the threshold end a cluster | the library checks it; a bad value throws an error |

- **Result:** a non-negative integer. 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(runs_cluster_count);

print runs_cluster_count([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 5, 2), "\n";
```

```text
1
```

- **Method:** Applies the runs method: a cluster ends after `run` values at or below the threshold.

### `runs_extremal_index`

- **In plain words:** Estimates how much extreme values come in groups.
- **Call:** `runs_extremal_index(data, threshold, run)` from `Math::RiceMath::Extreme`. Single precision: `runs_extremal_index_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |
| `run` | integer | count of observations | the run length: how many values below the threshold end a cluster | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(runs_extremal_index);

printf "%.6f\n", runs_extremal_index([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 5, 2);
```

```text
0.111111
```

- **Method:** Divides the number of clusters by the number of values above the threshold (runs method).

### `intervals_extremal_index`

- **In plain words:** Estimates how much extreme values come in groups, from the gaps between them.
- **Call:** `intervals_extremal_index(data, threshold)` from `Math::RiceMath::Extreme`. Single precision: `intervals_extremal_index_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `threshold` | number | data unit | the high value that marks the tail | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(intervals_extremal_index);

printf "%.6f\n", intervals_extremal_index([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 5);
```

```text
1.000000
```

- **Method:** Applies the intervals estimator of the extremal index.

### `mean_excess`

- **In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.
- **Call:** `mean_excess(data, threshold)` from `Math::RiceMath::Extreme`. Single precision: `mean_excess_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your values, in any order | At least 1 value, all finite |
| `threshold` | number | data unit | finite | none |

- **Result:** a number (Perl float). The average excess (data unit).
- **Errors:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(mean_excess);

printf "%.6f\n", mean_excess([5.4, 5.9, 6.3, 7.0, 7.8, 9.1, 11.0, 14.2], 5);
```

```text
3.337500
```

- **Method:** Averages `x - threshold` over the values above the threshold.

### `gpd_mean_excess`

- **In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.
- **Call:** `gpd_mean_excess(level, threshold, scale, shape)` from `Math::RiceMath::Extreme`. Single precision: `gpd_mean_excess_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | number | data unit | finite, at least the threshold | none |
| `threshold` | number | data unit | finite | none |
| `scale` | number | data unit | how wide the curve is | Finite, above 0 |
| `shape` | number | no unit | how heavy the tail is | Finite, below 1 |

- **Result:** a number (Perl float). The average excess (data unit).
- **Errors:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gpd_mean_excess);

printf "%.6f\n", gpd_mean_excess(16, 5, 2, 0.1);
```

```text
3.444444
```

- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

### `hill_estimator`

- **In plain words:** Estimates the tail shape from the k largest values.
- **Call:** `hill_estimator(data, k)` from `Math::RiceMath::Extreme`. Single precision: `hill_estimator_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `k` | integer | count | how many of the largest values the estimator uses | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(hill_estimator);

printf "%.6f\n", hill_estimator([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 3);
```

```text
0.193881
```

- **Method:** Applies the Hill estimator.

### `moment_estimator`

- **In plain words:** Estimates the tail shape from the k largest values, also for a short tail.
- **Call:** `moment_estimator(data, k)` from `Math::RiceMath::Extreme`. Single precision: `moment_estimator_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `k` | integer | count | how many of the largest values the estimator uses | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(moment_estimator);

printf "%.6f\n", moment_estimator([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 3);
```

```text
-1.118724
```

- **Method:** Applies the moment estimator.

### `pickands_estimator`

- **In plain words:** Estimates the tail shape from three order values.
- **Call:** `pickands_estimator(data, k)` from `Math::RiceMath::Extreme`. Single precision: `pickands_estimator_f32` takes the same arguments and gives the same kind of result as 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | data unit | your sample | the library checks it; a bad value throws an error |
| `k` | integer | count | how many of the largest values the estimator uses | the library checks it; a bad value throws an error |

- **Result:** a number (Perl float). 
- **Errors:** An input is bad. Perl throws an object of `Math::RiceMath::Extreme::Error` (see [Errors](#errors)). Correct the input that the `reason` field names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(pickands_estimator);

printf "%.6f\n", pickands_estimator([8.1, 9.0, 9.6, 10.2, 10.9, 11.5, 12.4, 13.8, 15.9], 2);
```

```text
-0.120294
```

- **Method:** Applies the Pickands estimator.

## Errors

A nonzero code from the C library throws an object of a subclass of `Math::RiceMath::Extreme::Error`:
`InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`.
Catch it with `eval` and test it with `->isa`. The object turns into its reason when you print it.

Fields (read them with the accessor of the same name):

- `status`: the numeric code.
- `kind`: the number of the error kind.
- `kind_name`: the name of the kind, for example `invalid_input`.
- `field`: the name of the input that caused the error.
- `reason`: the text of the cause.
- `position`: the position of the bad argument, or `undef` when no argument is named.

A missing library throws `Math::RiceMath::Extreme::Error::LibraryNotFound`.

## Number types

- Perl numbers are 64-bit floats. The double precision functions use them as they are.
- The functions with the suffix `_f32` use 32-bit floats inside and give back a Perl number.
- A `count` result is an integer. `data` is an array reference of numbers.

## Accuracy

The Perl module calls the same Rust code as the other languages, through the C library. It gives the same bits as the Rust result.
The [validation report](https://github.com/ricemath/ricemath-extreme/blob/main/docs/validation-report.json) compares 27 functions with independent reference values (mpmath at 60 digits, and scipy and numpy for part of the rows).
The largest measured error is 65.6, for `gev_fit_mle` in f32. The unit is the machine epsilon (the smallest relative step of the number type) times a condition scale that depends on the function.
These are measured results. They are not bounds for every input.

## Measured inputs

Twenty-five functions also take measured inputs through the same names: the density, log density, CDF, survival function and quantile of both families, the four moments, the two L-kurtosis functions, the L-moments, the return levels and periods, `gpd_mean_excess` and the two return level gradients. Each `_f32` form works the same way.

Put a record `{ value => ..., std_dev => ... }` where a number goes. Plain numbers and records can be mixed in the original argument order. A plain number is exact. The measured inputs are independent of each other.

Plain call and measured call side by side:

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_return_level);

my $plain    = gev_return_level( 100, 10, 2, 0.1 );
my $measured = gev_return_level( 100, { value => 10, std_dev => 0.5 }, 2, { value => 0.1, std_dev => 0.02 } );
printf "%.6f %.6f %.6f\n", $plain, $measured->{value}, $measured->{std_dev};
```

The plain call is unchanged: it takes numbers, returns a number and gives the same bits as before. The measured call returns a hash reference with `value`, `std_dev` and `gradient`. `value` equals the plain result for the same nominal inputs. `gradient` holds the derivative of the output with respect to each input in the argument order. The `std_dev` of a call whose records all have `std_dev` 0 is 0.

The two inputs `loc` and `shape` above are treated as independent. If your inputs are correlated, for example the parameters of one fit, use the gradient with your own covariance matrix. The variance of the output is `g' * C * g`, with `g` the gradient and `C` the covariance of the inputs. A plain number counts as exact and has a row and a column of zeros.

```perl
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_return_level);

# Covariance of ( period, loc, scale, shape ). Period is exact.
my @cov = ( [ 0, 0, 0, 0 ], [ 0, 0.25, 0.05, 0 ], [ 0, 0.05, 0.04, 0 ], [ 0, 0, 0, 0.0004 ] );
my $r   = gev_return_level( 100, { value => 10, std_dev => 0.5 }, { value => 2, std_dev => 0.2 }, { value => 0.1, std_dev => 0.02 } );
my $g   = $r->{gradient};
my $variance = 0;
for my $i ( 0 .. 3 ) { for my $j ( 0 .. 3 ) { $variance += $g->[$i] * $cov[$i][$j] * $g->[$j]; } }
printf "std_dev with correlation: %.6f\n", sqrt $variance;
```

Notes on the result:

- `near_limit`: when the nominal value of an input is valid but its value plus or minus 2 standard deviations leaves the range of that input, you get the full result and `carp` warns `near_limit: <input name>`.
- Near a seam where the formula changes, for example shape 0, the call uses the complete side combination that gives the largest deviation. When the runtime step is at most 0.01 of the nominal value, it warns `near_limit` and returns the value plus the step, with the gradient scaled to match.
- Near a jump above that size, the affected outputs are `undef`, the hash has an `unavailable` map from the output name to its reason, and the other outputs stay valid. The L-moments and the gradient functions return one such hash per output name (`l1`, `l2`, `l3` or `loc`/`rate`, `scale`, `shape`). A call with no available output dies with `NoValue`.
- A `std_dev` that is negative, infinite or NaN dies with `InvalidInput` and the field `std_dev`. A nominal value outside the range and every other core error die with the same error classes as a plain call.
- A `Math::RiceMath::Uncertain` object is rejected. It carries correlations that this call would lose. Pass records, or use the gradient with your own covariance as shown above.

## Release notes

Newest first. These notes list what a Perl user can see.

- The Perl module is in this repository. It is not in a package registry. Build it from a checkout as shown in [Install](#install).
- The module covers the 51 functions above, each in double and single precision.

The full list of changes for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-extreme/issues).

## Technical notes

### Why this route


The module calls the C library of `capi/` (see [c-api.md](c-api.md)) through FFI::Platypus.
Perl then gets the bits of the Rust result, with no second implementation of the maths.
Every function has a double precision name and a single precision name with the suffix `_f32`.

### Setup

1. Build the C library: `cargo build --release -p ricemath-extreme-capi`.
2. Install FFI::Platypus 2.00 or newer (and Test2::V0 for the tests).
3. Set `RICEMATH_EXTREME_LIB` to the path of `libricemath_extreme_capi.so`, or keep the library
   in `target/release/` of the checkout.


### Lint and tests


The gate runs these steps for `perl/`:

- `perl -c` on every Perl file, and `podchecker` on every module;
- `perlcritic --profile perl/.perlcriticrc` at severity 3;
- `perltidy` with `perl/.perltidyrc` shows no change;
- `prove -I perl/lib -r perl/t`, with `RICEMATH_EXTREME_LIB` set to the built library.

A policy may be switched off on one line only with a reason:

```text
## no critic (Policy::Name) -- reason
```

The test `perl/t/20-docs.t` keeps the example below equal to this document.
The test `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a
temporary copy of `perl/`.


The test `perl/t/20-docs.t` runs every example block of the function sections and the Quick start, and compares the output with the text block after it. It also keeps the script of the section below equal to `perl/examples/example.pl`.

### Example script
The script `perl/examples/example.pl`:

```perl
package main;
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_cdf gpd_quantile gev_l_moments mean_excess gev_pdf);

# Four typical calls, then one error caught with eval and isa.
printf "gev_cdf(0, 0, 1, 0) = %.6f\n", gev_cdf( 0, 0, 1, 0 );

printf "gpd_quantile(0.5, 0, 1, 0) = %.6f\n", gpd_quantile( 0.5, 0, 1, 0 );

my $moments = gev_l_moments( 0, 1, 0 );
printf "gev_l_moments(0, 1, 0): l1=%.6f l2=%.6f t3=%.6f\n", @{$moments}{qw(l1 l2 t3)};

printf "mean_excess([1..5], 2) = %.6f\n", mean_excess( [ 1 .. 5 ], 2 );

my $ok = eval { gev_pdf( 0, 0, -1, 0 ); 1 };

my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Extreme::Error') ) {
    print "caught: ", $error->kind_name, "\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
gev_cdf(0, 0, 1, 0) = 0.367879
gpd_quantile(0.5, 0, 1, 0) = 0.693147
gev_l_moments(0, 1, 0): l1=0.577216 l2=0.693147 t3=0.169925
mean_excess([1..5], 2) = 2.000000
caught: invalid_input
```


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
