# pyrmathextreme

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

`pyrmathextreme` brings this library to Python.
You need no knowledge of Rust to use it.
It has no other Python package as a dependency.

## Install

```sh
pip install pyrmathextreme
```

- Python 3.11 or later is needed.
- Wheels (ready-made packages) exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel holds the compiled library. You need no Rust tools and no compiler.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (listed above) | wheel | on PyPI |
| Other systems with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | free-threaded wheel | built by the workflow only, not on PyPI yet |

Import the package like this:

```python
import pyrmathextreme as rx
```

More help: the [install guide](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python-notes.md).
The [Python document](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python.md) holds the technical details of the package.

## Quick start

This program gets a result.
It calculates the 100-block return level of a GEV distribution.
If each block is one year, this is the 100-year level.
It then checks the result: the chance to pass this level is 1 in 100.

```python
import pyrmathextreme as rx

level = rx.gev_return_level(period=100, loc=10, scale=2, shape=0.1)
print(f"return level: {level:.6f}")
print(f"exceedance probability: {rx.gev_sf(level, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
return level: 21.681952
exceedance probability: 0.010000
```

This program shows an error.
The scale of a curve must be above 0, so the call fails.

```python
import pyrmathextreme as rx

try:
    rx.gev_cdf(12, loc=10, scale=-2, shape=0.1)
except rx.InvalidInputError as error:
    print(f"{type(error).__name__}: {error.name} {error.reason}")
```

Output:

```text
InvalidInputError: scale must be finite and greater than 0
```

## Functions

The shape follows Coles: a positive shape gives a heavy upper tail.
For comparison, scipy `genextreme` uses `c = -shape` and `genpareto` uses `c = shape`.
Data, levels, locations, scales and thresholds have the unit of your data.
Probability, shape and rate have no unit.
GEV periods count blocks. GPD periods count observations.
A GEV curve describes block maxima (the largest value of each block of time).
A GPD curve describes the excesses above a high threshold.

Each function also has an `_f32` form, for example `gev_cdf_f32`.
It has the same arguments. It rounds the inputs and calculates in f32.
Each example below uses the call shown, and the page test runs it.

Index:

- GEV distribution: [`gev_pdf`](#gev_pdf), [`gev_ln_pdf`](#gev_ln_pdf), [`gev_cdf`](#gev_cdf), [`gev_sf`](#gev_sf), [`gev_quantile`](#gev_quantile)
- GPD distribution: [`gpd_pdf`](#gpd_pdf), [`gpd_ln_pdf`](#gpd_ln_pdf), [`gpd_cdf`](#gpd_cdf), [`gpd_sf`](#gpd_sf), [`gpd_quantile`](#gpd_quantile)
- Means and variances: [`gev_mean`](#gev_mean), [`gev_variance`](#gev_variance), [`gpd_mean`](#gpd_mean), [`gpd_variance`](#gpd_variance)
- L-moments: [`gev_l_moments`](#gev_l_moments), [`gpd_l_moments`](#gpd_l_moments), [`sample_l_moments`](#sample_l_moments), [`gev_l_kurtosis`](#gev_l_kurtosis), [`gpd_l_kurtosis`](#gpd_l_kurtosis)
- Fitting a curve to data: [`gev_fit_pwm`](#gev_fit_pwm), [`gpd_fit_pwm`](#gpd_fit_pwm), [`gev_fit_mle`](#gev_fit_mle), [`gpd_fit_mle`](#gpd_fit_mle)
- Likelihood scores and derivatives: [`gev_log_likelihood`](#gev_log_likelihood), [`gpd_log_likelihood`](#gpd_log_likelihood), [`gev_r_largest_log_likelihood`](#gev_r_largest_log_likelihood), [`point_process_log_likelihood`](#point_process_log_likelihood), [`gev_score`](#gev_score), [`gev_observed_information`](#gev_observed_information), [`gpd_score`](#gpd_score), [`gpd_observed_information`](#gpd_observed_information)
- Profile likelihood for the GPD shape: [`gpd_profile_log_likelihood`](#gpd_profile_log_likelihood), [`gpd_shape_profile_interval`](#gpd_shape_profile_interval)
- Return levels: [`gev_return_level`](#gev_return_level), [`gev_return_level_gradient`](#gev_return_level_gradient), [`gev_return_level_variance`](#gev_return_level_variance), [`gev_return_level_interval`](#gev_return_level_interval), [`gev_return_period`](#gev_return_period), [`gpd_return_level`](#gpd_return_level), [`gpd_return_level_gradient`](#gpd_return_level_gradient), [`gpd_return_level_variance`](#gpd_return_level_variance), [`gpd_return_level_interval`](#gpd_return_level_interval), [`gpd_return_period`](#gpd_return_period)
- Threshold choice: [`mean_excess`](#mean_excess), [`gpd_mean_excess`](#gpd_mean_excess)
- Clusters of high values: [`runs_cluster_count`](#runs_cluster_count), [`runs_extremal_index`](#runs_extremal_index), [`intervals_extremal_index`](#intervals_extremal_index)
- Tail estimators: [`hill_estimator`](#hill_estimator), [`moment_estimator`](#moment_estimator), [`pickands_estimator`](#pickands_estimator)

### `gev_pdf`

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

- **Call:** `def gev_pdf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gev_pdf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The density, in 1 / (data unit). It is 0 beyond the end of the curve.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists. Check that the values are in a sensible range.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_pdf(12, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
0.119182
```

- **Method:** Evaluates the GEV density formula.

### `gev_ln_pdf`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:** `def gev_ln_pdf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gev_ln_pdf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The log of the density (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_ln_pdf(12, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
-2.127102
```

- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### `gev_cdf`

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

- **Call:** `def gev_cdf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gev_cdf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. A probability from 0 to 1.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_cdf(12, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
0.680081
```

- **Method:** Evaluates the GEV cumulative formula.

### `gev_sf`

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

- **Call:** `def gev_sf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gev_sf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. A probability from 0 to 1.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_sf(12, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
0.319919
```

- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### `gev_quantile`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:** `def gev_quantile(p: float, loc: float, scale: float, shape: float) -> float`. The form `gev_quantile_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `float` | none | the cumulative probability | From 0 to 1, with 0 and 1 allowed |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The value (data unit) that a block maximum stays below with probability `p`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_quantile(0.99, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
21.681952
```

- **Method:** Inverts the GEV cumulative formula.

### `gpd_pdf`

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

- **Call:** `def gpd_pdf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gpd_pdf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_pdf(15, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
0.042950
```

- **Method:** Evaluates the GPD density formula.

### `gpd_ln_pdf`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:** `def gpd_ln_pdf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gpd_ln_pdf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The log of the density (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_ln_pdf(15, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
-3.147726
```

- **Method:** Takes the log of the GPD density in one step.

### `gpd_cdf`

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

- **Call:** `def gpd_cdf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gpd_cdf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_cdf(15, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
0.892626
```

- **Method:** Evaluates the GPD cumulative formula.

### `gpd_sf`

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

- **Call:** `def gpd_sf(x: float, loc: float, scale: float, shape: float) -> float`. The form `gpd_sf_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | data unit | the value to look at | Finite |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_sf(15, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
0.107374
```

- **Method:** Evaluates the GPD survival formula.

### `gpd_quantile`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:** `def gpd_quantile(p: float, loc: float, scale: float, shape: float) -> float`. The form `gpd_quantile_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `float` | none | the cumulative probability | From 0 to 1, with 0 and 1 allowed |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The value (data unit) that an excess stays below with probability `p`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above). Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_quantile(0.99, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
21.697864
```

- **Method:** Inverts the GPD cumulative formula.

### `gev_mean`

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

- **Call:** `def gev_mean(loc: float, scale: float, shape: float) -> float`. The form `gev_mean_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite, below 1 |

- **Result:** `float`. The mean (data unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_mean(loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
11.372574
```

- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### `gev_variance`

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

- **Call:** `def gev_variance(loc: float, scale: float, shape: float) -> float`. The form `gev_variance_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite, below 1/2 |

- **Result:** `float`. The variance (data unit squared).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_variance(loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
8.904964
```

- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### `gpd_mean`

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

- **Call:** `def gpd_mean(loc: float, scale: float, shape: float) -> float`. The form `gpd_mean_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite, below 1 |

- **Result:** `float`. The mean (data unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_mean(loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
12.222222
```

- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### `gpd_variance`

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

- **Call:** `def gpd_variance(loc: float, scale: float, shape: float) -> float`. The form `gpd_variance_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite, below 1/2 |

- **Result:** `float`. The variance (data unit squared).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_variance(loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
6.172840
```

- **Method:** Evaluates the closed formula for the GPD variance.

### `gev_l_moments`

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

- **Call:** `def gev_l_moments(loc: float, scale: float, shape: float) -> LMoments`. The form `gev_l_moments_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite, below 1 |

- **Result:** `LMoments`. The four L-moment fields, in data units except `t3`. `LMoments` has the fields `l1` (the L-mean), `l2` (the L-scale), `l3` and `t3` (the L-skewness), all `float`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

m = rx.gev_l_moments(loc=10, scale=2, shape=0.1)
print(f"l1={m.l1:.4f} l2={m.l2:.4f} l3={m.l3:.4f} t3={m.t3:.4f}")
```

Output:

```text
l1=11.3726 l2=1.5340 l3=0.3618 t3=0.2358
```

- **Method:** Evaluates the closed formulas for the GEV L-moments.

### `gpd_l_moments`

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

- **Call:** `def gpd_l_moments(loc: float, scale: float, shape: float) -> LMoments`. The form `gpd_l_moments_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | `float` | data unit | the threshold | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite, below 1 |

- **Result:** `LMoments`. The four L-moment fields, in data units except `t3`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

m = rx.gpd_l_moments(loc=10, scale=2, shape=0.1)
print(f"l1={m.l1:.4f} l2={m.l2:.4f} l3={m.l3:.4f} t3={m.t3:.4f}")
```

Output:

```text
l1=12.2222 l2=1.1696 l3=0.4436 t3=0.3793
```

- **Method:** Evaluates the closed formulas for the GPD L-moments.

### `sample_l_moments`

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

- **Call:** `def sample_l_moments(data: Sequence[float]) -> LMoments`. The form `sample_l_moments_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your sample, in ascending order | At least 3 values, all finite |

- **Result:** `LMoments`. The four L-moment fields.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
m = rx.sample_l_moments(data)
print(f"l1={m.l1:.4f} l2={m.l2:.4f} l3={m.l3:.4f} t3={m.t3:.4f}")
```

Output:

```text
l1=18.2250 l2=2.9008 l3=0.9399 t3=0.3240
```

- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### `gev_l_kurtosis`

**In plain words:** Gives the L-kurtosis of a GEV curve from its shape. L-kurtosis tells how heavy the tails are.

- **Call:** `def gev_l_kurtosis(shape: float) -> float`. The form `gev_l_kurtosis_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `float`. The L-kurtosis (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `shape` is not finite. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_l_kurtosis(0.1):.6f}")
```

Output:

```text
0.179743
```

- **Method:** Evaluates the closed formula for the GEV L-kurtosis.

### `gpd_l_kurtosis`

**In plain words:** Gives the L-kurtosis of a GPD curve from its shape. L-kurtosis tells how heavy the tails are.

- **Call:** `def gpd_l_kurtosis(shape: float) -> float`. The form `gpd_l_kurtosis_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `float`. The L-kurtosis (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `shape` is not finite, or the L-moments do not exist for it. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_l_kurtosis(0.1):.6f}")
```

Output:

```text
0.204244
```

- **Method:** Evaluates the closed formula for the GPD L-kurtosis.

### `gev_fit_pwm`

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

- **Call:** `def gev_fit_pwm(data: Sequence[float]) -> Params`. The form `gev_fit_pwm_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your block maxima, in ascending order | At least 3 values, all finite |

- **Result:** `Params`. The fitted `loc`, `scale` and `shape`. `Params` has the fields `loc`, `scale` and `shape` (all `float`). For a GPD fit, `loc` is the threshold that you gave.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists. Check that the values are in a sensible range.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
fit = rx.gev_fit_pwm(data)
print(f"loc={fit.loc:.4f} scale={fit.scale:.4f} shape={fit.shape:.4f}")
```

Output:

```text
loc=15.4361 scale=3.2334 shape=0.2265
```

- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### `gpd_fit_pwm`

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

- **Call:** `def gpd_fit_pwm(data: Sequence[float], threshold: float) -> Params`. The form `gpd_fit_pwm_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values, in ascending order | At least 3 values, all finite and all at least the threshold |
| `threshold` | `float` | data unit | the high value that you chose | Finite |

- **Result:** `Params`. The fitted `loc` (equal to the threshold), `scale` and `shape`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
fit = rx.gpd_fit_pwm(data, threshold=15)
print(f"loc={fit.loc:.4f} scale={fit.scale:.4f} shape={fit.shape:.4f}")
```

Output:

```text
loc=15.0000 scale=4.3385 shape=0.1714
```

- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### `gev_fit_mle`

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

- **Call:** `def gev_fit_mle(data: Sequence[float]) -> Params`. The form `gev_fit_mle_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your block maxima, in any order | At least 3 values, all finite, not all equal |

- **Result:** `Params`. The fitted `loc`, `scale` and `shape`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge. Correct the input that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the numerical search did not reach a result. Use more data or a different threshold.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
fit = rx.gev_fit_mle(data)
print(f"loc={fit.loc:.4f} scale={fit.scale:.4f} shape={fit.shape:.4f}")
```

Output:

```text
loc=15.4876 scale=3.0337 shape=0.2789
```

- **Method:** Maximum likelihood, with a numerical search.

### `gpd_fit_mle`

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

- **Call:** `def gpd_fit_mle(data: Sequence[float], threshold: float) -> Params`. The form `gpd_fit_mle_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values, in any order | At least 3 values, all finite and all at least the threshold, not all equal |
| `threshold` | `float` | data unit | the high value that you chose | Finite |

- **Result:** `Params`. The fitted `loc` (equal to the threshold), `scale` and `shape`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge. Correct the input that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the numerical search did not reach a result. Use more data or a different threshold.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
fit = rx.gpd_fit_mle(data, threshold=15)
print(f"loc={fit.loc:.4f} scale={fit.scale:.4f} shape={fit.shape:.4f}")
```

Output:

```text
loc=15.0000 scale=5.4714 shape=-0.0446
```

- **Method:** Maximum likelihood, with a numerical search.

### `gev_log_likelihood`

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

- **Call:** `def gev_log_likelihood(data: Sequence[float], loc: float, scale: float, shape: float) -> float`. The form `gev_log_likelihood_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your block maxima, in any order | At least 1 value, all finite |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The score (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
print(f"{rx.gev_log_likelihood(data, loc=16, scale=3, shape=0.1):.6f}")
```

Output:

```text
-57.561194
```

- **Method:** Adds up the log density of each value.

### `gpd_log_likelihood`

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

- **Call:** `def gpd_log_likelihood(data: Sequence[float], threshold: float, scale: float, shape: float) -> float`. The form `gpd_log_likelihood_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values, in any order | At least 1 value, all finite and all inside the range of the curve |
| `threshold` | `float` | data unit | the high value that you chose | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The score (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
print(f"{rx.gpd_log_likelihood(data, threshold=15, scale=4, shape=0.1):.6f}")
```

Output:

```text
-37.447598
```

- **Method:** Adds up the log density of each value.

### `gev_r_largest_log_likelihood`

**In plain words:** Scores how well a GEV curve fits the `r` largest values of a block. Use it when you keep more than one value per block.

- **Call:** `def gev_r_largest_log_likelihood(data: Sequence[float], r: int, loc: float, scale: float, shape: float) -> float`. The form `gev_r_largest_log_likelihood_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `r` | `int` | none | how many of the largest values count | at least 1 |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `float`. The log-likelihood (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or `r` is below 1 or above the number of values. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [33.5, 27.9, 24.6, 22.3, 20.8, 19.7]
print(f"{rx.gev_r_largest_log_likelihood(data, r=3, loc=16, scale=3, shape=0.1):.6f}")
```

Output:

```text
-23.495816
```

- **Method:** Evaluates the log-likelihood of the r largest order statistics.

### `point_process_log_likelihood`

**In plain words:** Scores how well a GEV curve fits all values above a threshold, with the number of blocks. Use it to fit with the point process method.

- **Call:** `def point_process_log_likelihood(data: Sequence[float], threshold: float, blocks: float, loc: float, scale: float, shape: float) -> float`. The form `point_process_log_likelihood_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `blocks` | `float` | blocks | the number of blocks that the data cover | finite, above 0 |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `float`. The log-likelihood (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or `blocks` is 0 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
print(
    f"{rx.point_process_log_likelihood(data, threshold=15, blocks=20, loc=16, scale=3, shape=0.1):.6f}"
)
```

Output:

```text
-62.244150
```

- **Method:** Evaluates the point process log-likelihood.

### `gev_score`

**In plain words:** Gives the slope of the GEV log-likelihood for each of the three numbers. A fit has slope 0 at its best point.

- **Call:** `def gev_score(data: Sequence[float], loc: float, scale: float, shape: float) -> tuple[float, float, float]`. The form `gev_score_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `tuple[float, float, float]`. The derivatives for `loc`, `scale` and `shape`, in this order.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or `data` is empty. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
print([round(v, 4) for v in rx.gev_score(data, loc=16, scale=3, shape=0.1)])
```

Output:

```text
[-0.9633, 1.3178, 4.5793]
```

- **Method:** Differentiates the GEV log-likelihood.

### `gev_observed_information`

**In plain words:** Gives the curvature of the GEV log-likelihood. Invert it to get the variance of a fit.

- **Call:** `def gev_observed_information(data: Sequence[float], loc: float, scale: float, shape: float) -> tuple[tuple[float, ...], ...]`. The form `gev_observed_information_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `tuple[tuple[float, ...], ...]`. 3 rows of 3 numbers: minus the second derivatives, in the order `loc, scale, shape`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or `data` is empty. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
print(
    [
        [round(v, 4) for v in row]
        for row in rx.gev_observed_information(data, loc=16, scale=3, shape=0.1)
    ]
)
```

Output:

```text
[[2.8786, -2.2923, 4.4132], [-2.2923, 5.1535, 2.0616], [4.4132, 2.0616, 57.8886]]
```

- **Method:** Takes minus the second derivatives of the GEV log-likelihood.

### `gpd_score`

**In plain words:** Gives the slope of the GPD log-likelihood for each of the two numbers. A fit has slope 0 at its best point.

- **Call:** `def gpd_score(data: Sequence[float], threshold: float, scale: float, shape: float) -> tuple[float, float]`. The form `gpd_score_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `tuple[float, float]`. The derivatives for `scale` and `shape`, in this order.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or a value is below `threshold`. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
print([round(v, 4) for v in rx.gpd_score(data, threshold=15, scale=4, shape=0.1)])
```

Output:

```text
[0.5697, 1.2074]
```

- **Method:** Differentiates the GPD log-likelihood.

### `gpd_observed_information`

**In plain words:** Gives the curvature of the GPD log-likelihood. Invert it to get the variance of a fit.

- **Call:** `def gpd_observed_information(data: Sequence[float], threshold: float, scale: float, shape: float) -> tuple[tuple[float, ...], ...]`. The form `gpd_observed_information_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `tuple[tuple[float, ...], ...]`. 2 rows of 2 numbers: minus the second derivatives, in the order `scale, shape`.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or a value is below `threshold`. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
print(
    [
        [round(v, 4) for v in row]
        for row in rx.gpd_observed_information(data, threshold=15, scale=4, shape=0.1)
    ]
)
```

Output:

```text
[[0.9752, 3.6878], [3.6878, 24.6243]]
```

- **Method:** Takes minus the second derivatives of the GPD log-likelihood.

### `gpd_profile_log_likelihood`

**In plain words:** Gives the best GPD log-likelihood for one fixed shape. Use it to see how sure you are of the shape.

- **Call:** `def gpd_profile_log_likelihood(data: Sequence[float], threshold: float, shape: float) -> tuple[float, float]`. The form `gpd_profile_log_likelihood_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `tuple[float, float]`. A tuple of the best `scale` and the log-likelihood.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or a value is below `threshold`. Correct the input that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the numerical search did not reach a result. Use more data or a different threshold.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
print([round(v, 4) for v in rx.gpd_profile_log_likelihood(data, threshold=15, shape=0.1)])
```

Output:

```text
[4.7969, -37.2448]
```

- **Method:** Maximises the GPD log-likelihood over `scale` for the fixed shape.

### `gpd_shape_profile_interval`

**In plain words:** Gives a range of GPD shapes that the data support. Use it to see how sure you are of the shape.

- **Call:** `def gpd_shape_profile_interval(data: Sequence[float], threshold: float, critical: float) -> tuple[float, float]`. The form `gpd_shape_profile_interval_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `critical` | `float` | none | the drop of the profile log-likelihood that sets the interval (1.92 for 95 %) | finite, above 0 |

- **Result:** `tuple[float, float]`. The tuple `(lower, upper)`, no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, or a value is below `threshold`. Correct the input that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the numerical search did not reach a result. Use more data or a different threshold.

- **Example:**

```python
import pyrmathextreme as rx

data = [15.1, 15.5, 16.0, 16.4, 16.9, 17.5, 18.2, 18.9, 19.7, 20.8, 22.3, 24.6, 27.9, 33.5]
print([round(v, 4) for v in rx.gpd_shape_profile_interval(data, threshold=15, critical=1.92)])
```

Output:

```text
[-0.4595, 0.601]
```

- **Method:** Finds the shapes where the profile log-likelihood is `critical` below its maximum.

### `gev_return_level`

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

- **Call:** `def gev_return_level(period: float, loc: float, scale: float, shape: float) -> float`. The form `gev_return_level_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | number of blocks, such as years | finite, above 1 | none |
| `loc` | `float` | data unit | where the curve sits | Finite |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The return level (data unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists. Check that the values are in a sensible range.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_return_level(period=100, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
21.681952
```

- **Method:** Takes the quantile at `1 - 1 / period`.

### `gev_return_level_gradient`

**In plain words:** Gives how the GEV return level changes when each of the three numbers changes. Use it with the covariance matrix of a fit.

- **Call:** `def gev_return_level_gradient(period: float, loc: float, scale: float, shape: float) -> tuple[float, float, float]`. The form `gev_return_level_gradient_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | blocks (GEV) or observations (GPD) | the return period | finite, above 1 |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `tuple[float, float, float]`. The derivatives for `loc`, `scale` and `shape`, in this order.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or `period` is 1 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print([round(v, 4) for v in rx.gev_return_level_gradient(period=100, loc=10, scale=2, shape=0.1)])
```

Output:

```text
[1.0, 5.841, 28.9222]
```

- **Method:** Differentiates the return level formula.

### `gev_return_level_variance`

**In plain words:** Gives the variance of a GEV return level from the covariance of the fit.

- **Call:** `def gev_return_level_variance(period: float, loc: float, scale: float, shape: float, cov: Sequence[Sequence[float]]) -> float`. The form `gev_return_level_variance_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | blocks (GEV) or observations (GPD) | the return period | finite, above 1 |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |
| `cov` | `Sequence[Sequence[float]]` | none | the covariance matrix of the fitted numbers, as 3 rows of 3 (order `loc, scale, shape` for the GEV and `rate, scale, shape` for the GPD) | finite, symmetric |

- **Result:** `float`. The variance, in (data unit) squared.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, `period` is 1 or below, or `cov` is not a finite symmetric 3 by 3 matrix. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

cov = [[0.20, 0.01, -0.01], [0.01, 0.10, 0.00], [-0.01, 0.00, 0.01]]
print(f"{rx.gev_return_level_variance(period=100, loc=10, scale=2, shape=0.1, cov=cov):.6f}")
```

Output:

```text
11.515004
```

- **Method:** Delta method: the gradient times `cov` times the gradient.

### `gev_return_level_interval`

**In plain words:** Gives a range around a GEV return level. The true level is probably inside it.

- **Call:** `def gev_return_level_interval(period: float, loc: float, scale: float, shape: float, cov: Sequence[Sequence[float]], z: float) -> tuple[float, float]`. The form `gev_return_level_interval_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | blocks (GEV) or observations (GPD) | the return period | finite, above 1 |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |
| `cov` | `Sequence[Sequence[float]]` | none | the covariance matrix of the fitted numbers, as 3 rows of 3 (order `loc, scale, shape` for the GEV and `rate, scale, shape` for the GPD) | finite, symmetric |
| `z` | `float` | none | the normal quantile of the interval, for example 1.96 for 95 % | finite, above 0 |

- **Result:** `tuple[float, float]`. The tuple `(lower, upper)`, in the data unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, `period` is 1 or below, `z` is 0 or below, or `cov` is not a finite symmetric 3 by 3 matrix. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

cov = [[0.20, 0.01, -0.01], [0.01, 0.10, 0.00], [-0.01, 0.00, 0.01]]
print(
    [
        round(v, 4)
        for v in rx.gev_return_level_interval(
            period=100, loc=10, scale=2, shape=0.1, cov=cov, z=1.96
        )
    ]
)
```

Output:

```text
[15.0309, 28.333]
```

- **Method:** Delta method: the level plus or minus `z` times the standard deviation.

### `gev_return_period`

**In plain words:** Gives the return period of a level. It is the reverse of the return level.

- **Call:** `def gev_return_period(level: float, loc: float, scale: float, shape: float) -> float`. The form `gev_return_period_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | data unit | the level to look at | finite |
| `loc` | `float` | data unit | where the curve sits | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `float`. The return period, in blocks.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite or `scale` is 0 or below. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gev_return_period(level=21.681952, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
99.999985
```

- **Method:** Inverts the GEV return level formula.

### `gpd_return_level`

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

- **Call:** `def gpd_return_level(period: float, rate: float, threshold: float, scale: float, shape: float) -> float`. The form `gpd_return_level_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | number of observations | finite, above 0 | none |
| `rate` | `float` | none | the share of observations above the threshold | Finite, above 0, at most 1 |
| `threshold` | `float` | data unit | finite | none |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite |

- **Result:** `float`. The return level (data unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_return_level(period=100, rate=0.1, threshold=15, scale=4, shape=0.1):.6f}")
```

Output:

```text
25.357016
```

- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### `gpd_return_level_gradient`

**In plain words:** Gives how the GPD return level changes when `rate`, `scale` and `shape` change. Use it with the covariance matrix of a fit.

- **Call:** `def gpd_return_level_gradient(period: float, rate: float, threshold: float, scale: float, shape: float) -> tuple[float, float, float]`. The form `gpd_return_level_gradient_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | blocks (GEV) or observations (GPD) | the return period | finite, above 1 |
| `rate` | `float` | none | the share of observations above the threshold | above 0, at most 1 |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `tuple[float, float, float]`. The derivatives for `rate`, `scale` and `shape`, in this order.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, `rate` is outside 0 to 1, or `period` is too small. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(
    [
        round(v, 4)
        for v in rx.gpd_return_level_gradient(
            period=100, rate=0.1, threshold=15, scale=4, shape=0.1
        )
    ]
)
```

Output:

```text
[50.357, 2.5893, 12.3812]
```

- **Method:** Differentiates the return level formula.

### `gpd_return_level_variance`

**In plain words:** Gives the variance of a GPD return level from the covariance of the fit.

- **Call:** `def gpd_return_level_variance(period: float, rate: float, threshold: float, scale: float, shape: float, cov: Sequence[Sequence[float]]) -> float`. The form `gpd_return_level_variance_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | blocks (GEV) or observations (GPD) | the return period | finite, above 1 |
| `rate` | `float` | none | the share of observations above the threshold | above 0, at most 1 |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |
| `cov` | `Sequence[Sequence[float]]` | none | the covariance matrix of the fitted numbers, as 3 rows of 3 (order `loc, scale, shape` for the GEV and `rate, scale, shape` for the GPD) | finite, symmetric |

- **Result:** `float`. The variance, in (data unit) squared.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, `rate` is outside 0 to 1, `period` is too small, or `cov` is not a finite symmetric 3 by 3 matrix. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

cov = [[0.0004, 0.0, 0.0], [0.0, 0.50, -0.05], [0.0, -0.05, 0.02]]
print(
    f"{rx.gpd_return_level_variance(period=100, rate=0.1, threshold=15, scale=4, shape=0.1, cov=cov):.6f}"
)
```

Output:

```text
4.226513
```

- **Method:** Delta method: the gradient times `cov` times the gradient.

### `gpd_return_level_interval`

**In plain words:** Gives a range around a GPD return level. The true level is probably inside it.

- **Call:** `def gpd_return_level_interval(period: float, rate: float, threshold: float, scale: float, shape: float, cov: Sequence[Sequence[float]], z: float) -> tuple[float, float]`. The form `gpd_return_level_interval_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | `float` | blocks (GEV) or observations (GPD) | the return period | finite, above 1 |
| `rate` | `float` | none | the share of observations above the threshold | above 0, at most 1 |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |
| `cov` | `Sequence[Sequence[float]]` | none | the covariance matrix of the fitted numbers, as 3 rows of 3 (order `loc, scale, shape` for the GEV and `rate, scale, shape` for the GPD) | finite, symmetric |
| `z` | `float` | none | the normal quantile of the interval, for example 1.96 for 95 % | finite, above 0 |

- **Result:** `tuple[float, float]`. The tuple `(lower, upper)`, in the data unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, `rate` is outside 0 to 1, `period` is too small, `z` is 0 or below, or `cov` is not a finite symmetric 3 by 3 matrix. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

cov = [[0.0004, 0.0, 0.0], [0.0, 0.50, -0.05], [0.0, -0.05, 0.02]]
print(
    [
        round(v, 4)
        for v in rx.gpd_return_level_interval(
            period=100, rate=0.1, threshold=15, scale=4, shape=0.1, cov=cov, z=1.96
        )
    ]
)
```

Output:

```text
[21.3276, 29.3865]
```

- **Method:** Delta method: the level plus or minus `z` times the standard deviation.

### `gpd_return_period`

**In plain words:** Gives the return period of a level above the threshold. It is the reverse of the return level.

- **Call:** `def gpd_return_period(level: float, rate: float, threshold: float, scale: float, shape: float) -> float`. The form `gpd_return_period_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | data unit | the level to look at | finite |
| `rate` | `float` | none | the share of observations above the threshold | above 0, at most 1 |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `scale` | `float` | data unit | how wide the curve is | finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | finite |

- **Result:** `float`. The return period, in observations.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, `rate` is outside 0 to 1, or `level` is below `threshold`. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_return_period(level=30, rate=0.1, threshold=15, scale=4, shape=0.1):.6f}")
```

Output:

```text
241.561091
```

- **Method:** Inverts the GPD return level formula.

### `mean_excess`

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

- **Call:** `def mean_excess(data: Sequence[float], threshold: float) -> float`. The form `mean_excess_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values, in any order | At least 1 value, all finite |
| `threshold` | `float` | data unit | finite | none |

- **Result:** `float`. The average excess (data unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
print(f"{rx.mean_excess(data, threshold=15):.6f}")
```

Output:

```text
5.235714
```

- **Method:** Averages `x - threshold` over the values above the threshold.

### `gpd_mean_excess`

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

- **Call:** `def gpd_mean_excess(level: float, threshold: float, scale: float, shape: float) -> float`. The form `gpd_mean_excess_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | data unit | finite, at least the threshold | none |
| `threshold` | `float` | data unit | finite | none |
| `scale` | `float` | data unit | how wide the curve is | Finite, above 0 |
| `shape` | `float` | none | how heavy the tail is | Finite, below 1 |

- **Result:** `float`. The average excess (data unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

print(f"{rx.gpd_mean_excess(level=20, threshold=15, scale=4, shape=0.1):.6f}")
```

Output:

```text
5.000000
```

- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `runs_cluster_count`

**In plain words:** Counts the clusters of values above a threshold. A cluster ends after `run` values at or below the threshold.

- **Call:** `def runs_cluster_count(data: Sequence[float], threshold: float, run: int) -> int`. The form `runs_cluster_count_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `run` | `int` | observations | the run length that ends a cluster | at least 1 |

- **Result:** `int`. The number of clusters.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A value is not finite, or `run` is below 1. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

series = [3.1, 7.2, 8.0, 2.5, 9.1, 9.6, 1.8, 2.2, 8.4, 3.3, 7.7, 9.9, 2.0, 1.5, 8.8]
print(rx.runs_cluster_count(series, threshold=7, run=2))
```

Output:

```text
3
```

- **Method:** Runs declustering.

### `runs_extremal_index`

**In plain words:** Tells how much the high values come in groups. 1 means no groups. A smaller number means longer groups.

- **Call:** `def runs_extremal_index(data: Sequence[float], threshold: float, run: int) -> float`. The form `runs_extremal_index_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |
| `run` | `int` | observations | the run length that ends a cluster | at least 1 |

- **Result:** `float`. The extremal index, from 0 to 1 (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A value is not finite, `run` is below 1, or no value is above `threshold`. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

series = [3.1, 7.2, 8.0, 2.5, 9.1, 9.6, 1.8, 2.2, 8.4, 3.3, 7.7, 9.9, 2.0, 1.5, 8.8]
print(f"{rx.runs_extremal_index(series, threshold=7, run=2):.6f}")
```

Output:

```text
0.375000
```

- **Method:** The number of clusters divided by the number of values above the threshold.

### `intervals_extremal_index`

**In plain words:** Tells how much the high values come in groups, from the gaps between them.

- **Call:** `def intervals_extremal_index(data: Sequence[float], threshold: float) -> float`. The form `intervals_extremal_index_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `threshold` | `float` | data unit | the high value that you chose | finite |

- **Result:** `float`. The extremal index, from 0 to 1 (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A value is not finite, or too few values are above `threshold`. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

series = [3.1, 7.2, 8.0, 2.5, 9.1, 9.6, 1.8, 2.2, 8.4, 3.3, 7.7, 9.9, 2.0, 1.5, 8.8]
print(f"{rx.intervals_extremal_index(series, threshold=7):.6f}")
```

Output:

```text
1.000000
```

- **Method:** Intervals estimator of the extremal index.

### `hill_estimator`

**In plain words:** Estimates the tail shape of heavy-tailed data from its `k` largest values.

- **Call:** `def hill_estimator(data: Sequence[float], k: int) -> float`. The form `hill_estimator_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `k` | `int` | none | how many of the largest values the estimator uses | at least 1, less than the number of values |

- **Result:** `float`. The shape estimate (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A value is not finite or not above 0, `data` is not in ascending order, or `k` is outside 1 to n - 1. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
print(f"{rx.hill_estimator(data, k=5):.6f}")
```

Output:

```text
0.255873
```

- **Method:** Hill estimator.

### `moment_estimator`

**In plain words:** Estimates the tail shape from the `k` largest values. It also works for light tails.

- **Call:** `def moment_estimator(data: Sequence[float], k: int) -> float`. The form `moment_estimator_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `k` | `int` | none | how many of the largest values the estimator uses | at least 1, less than the number of values |

- **Result:** `float`. The shape estimate (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A value is not finite or not above 0, `data` is not in ascending order, or `k` is outside 1 to n - 1. Correct the input that `error.name` names.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
print(f"{rx.moment_estimator(data, k=5):.6f}")
```

Output:

```text
-0.386337
```

- **Method:** Moment estimator.

### `pickands_estimator`

**In plain words:** Estimates the tail shape from three order values of the `k` largest. It works for any tail.

- **Call:** `def pickands_estimator(data: Sequence[float], k: int) -> float`. The form `pickands_estimator_f32` takes the same arguments and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | `Sequence[float]` | data unit | your values | all finite |
| `k` | `int` | none | how many of the largest values the estimator uses | at least 1, less than the number of values |

- **Result:** `float`. The shape estimate (no unit).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A value is not finite, `data` is not in ascending order, or `k` is too large for the data. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists. Check that the values are in a sensible range.

- **Example:**

```python
import pyrmathextreme as rx

data = [
    12.1,
    12.8,
    13.4,
    13.9,
    14.2,
    14.8,
    15.1,
    15.5,
    16.0,
    16.4,
    16.9,
    17.5,
    18.2,
    18.9,
    19.7,
    20.8,
    22.3,
    24.6,
    27.9,
    33.5,
]
print(f"{rx.pickands_estimator(data, k=5):.6f}")
```

Output:

```text
-0.299560
```

- **Method:** Pickands estimator.

## Uncertain inputs

This section is for readers who want to carry a measurement error through a call.
A plain call such as `gev_quantile(0.99, 10.0, 2.0, 0.1)` does not change: the same value, the same type and the same bits as before.
Any scalar argument may also be an object with numeric `nominal` and `std_dev` attributes.
The call then returns an object of the same kind, built with your own operators.

```python
plain = gev_quantile(0.99, 10.0, 2.0, 0.1)
# Measured is your own class with nominal and std_dev
measured = gev_quantile(0.99, Measured(10.0, 0.5), 2.0, 0.1)
print(plain, measured.nominal, measured.std_dev)
```

The nominal value of `measured` equals `plain`.
If your class has a `covariance(other)` method, two results from the same inputs keep their link, so `a - a` has a standard deviation of 0.
A result near a limit gives a `NearLimitWarning`. A bad `std_dev` raises `InvalidInputError`.
Sample arrays do not accept uncertain values.

### Measured sample forms available in Rust

| Rust function | Reason |
|---|---|
| `gev_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gpd_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gev_r_largest_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `point_process_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `mean_excess_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |

## Errors

All library errors are subclasses of `ExtremeError`.
Each error class is also a built-in Python class, so `except ValueError` works:

| Class | Also a | Cause |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An input is not valid. |
| `NoValueError` | `ArithmeticError` | No finite result exists. |
| `NoConvergenceError` | `ArithmeticError` | A numerical search reached its limit. |
| `NullPointerError` | `ValueError` | An argument was null. |
| `PanicError` | `RuntimeError` | The library caught an internal error. |
| `UnknownError` | `RuntimeError` | The kind of the error is not known. |

`LibraryNotFoundError` is an `OSError`. The import raises it if the compiled library is missing.
The package can also raise `TypeError` or `ValueError` for arguments of the wrong type.

An error has these attributes:

- `kind_name`: the kind as text, for example `"invalid_input"`.
- `name`: the name of the input at fault.
- `reason`: what is wrong with it.
- `position`: the place of the argument in the call, or `None`.
- `index`, `expected`, `found`, `expected_value`, `found_value`: more detail for some errors, or `None`.

This program catches an error and reads the attributes.
The data is not in ascending order, but `gev_fit_pwm` needs that order.

```python
import pyrmathextreme as rx

try:
    rx.gev_fit_pwm([3.0, 1.0, 2.0])
except rx.ExtremeError as error:
    print(type(error).__name__, error.kind_name)
    print(error.name, error.reason)
    print(isinstance(error, ValueError))
```

Output:

```text
InvalidInputError invalid_input
data must be sorted ascending
True
```

## Number types

The same name selects the number form from its real arguments. All Python `float` values use
64-bit calculation. All `numpy.float32` values use 32-bit calculation; the package does not import
NumPy. The existing `_f32` names also calculate in 32 bits and return Python floats.

Integers and `fractions.Fraction` values use the ratio form when every real argument is exact.
Exact results are `Fraction` values; other results are floats. A Python float beside an integer or
fraction selects 64 bits. Each integer must then fit without rounding. For example, `2**53 + 1`
is refused by rounded forms. Ratio components must fit signed 64-bit integers. A zero denominator
is an error, as are booleans, nonfinite inputs and results outside the selected range.

```python
from fractions import Fraction
import pyrmathextreme as ex

print(ex.gpd_mean(0.0, 2.0, 0.5))
print(ex.gpd_mean(0, 2, 0))
print(ex.gpd_mean(0, 2, Fraction(1, 2)))
```

Output:

```text
4.0
2
4
```

When NumPy is installed:

```python
import numpy as np
import pyrmathextreme as ex

print(ex.gpd_mean(*(np.float32(v) for v in (0, 2, 0))))
```

Output:

```text
2.0
```

Data sequences keep the existing ascending or time-order requirements. Fits return `Params`,
L-moments return `LMoments`, and vector and matrix results use tuples. Their current C buffer
representations support plain and f32 calls without allocation by the library.

<!-- generated number-form exceptions -->
### Forms not carried

The following functions keep their plain and f32 forms. Their sample, matrix, vector or record inputs and outputs have no ratio ABI in this binding, so ratio and integer forms are unavailable:

`gev_fit_mle`, `gpd_fit_mle`, `gpd_profile_log_likelihood`, `gpd_shape_profile_interval`, `gev_log_likelihood`, `gpd_log_likelihood`, `gev_r_largest_log_likelihood`, `point_process_log_likelihood`, `gev_score`, `gev_observed_information`, `gpd_score`, `gpd_observed_information`, `gev_l_moments`, `gpd_l_moments`, `gev_fit_pwm`, `gpd_fit_pwm`, `gev_return_level_gradient`, `gev_return_level_variance`, `gpd_return_level_gradient`, `gpd_return_level_variance`, `gev_return_level_interval`, `gpd_return_level_interval`, `sample_l_moments`, `runs_cluster_count`, `runs_extremal_index`, `intervals_extremal_index`, `mean_excess`, `hill_estimator`, `moment_estimator`, `pickands_estimator`.

The following catalogue functions have no C entry point carried by this package; their catalogue forms are unavailable here:

`gpd_mean_batch`, `gpd_variance_batch`, `gpd_mean_excess_batch`.
<!-- end number-form exceptions -->

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-extreme/blob/main/docs/validation-report.json) covers 27 functions.
It compares the results with reference values from mpmath (a Python package for exact decimal arithmetic) at 60 digits.
It does this for f64 and for f32 results.
Sample L-moments use exact fractions as the reference.

The report measures each error as a number of machine epsilons.
A machine epsilon is the smallest relative step of the number type.
The largest error for f64 is 32.4 machine epsilons (`gev_l_moments`).
The largest error for f32 is 65.6 machine epsilons (`gev_fit_mle`).
These are measured test results. They are not error limits for all inputs.

## Release notes

Newest first. The [full CHANGELOG](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md) lists all languages.

### Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 (2026-12-11)

First release of the PyPI package `pyrmathextreme`.

- Calls with `f64` and `f32` numbers.
- Safe to call from many threads.
- A checked example in the [Python document](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python.md).

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-extreme/issues).


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
