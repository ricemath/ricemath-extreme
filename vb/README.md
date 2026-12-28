# ricemath-extreme for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

The assembly `RiceMath.Extreme` gives Visual Basic (VB.NET) programs access to the C library. Visual Basic uses the same assembly as C#: there is no second wrapper.
This page is for VB.NET with .NET 10 or newer. VBA in Office (Excel, Word and others) is not covered: read the page [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) instead.

## Install

Build the library from the source. You need the Rust toolchain and the .NET 10 SDK. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-extreme-capi
```

Add a project reference to the C# project in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Extreme.csproj" />
</ItemGroup>
```

Use the path from your project to `csharp/src/RiceMath.Extreme.csproj` in the copy of this repository.
Set the environment variable `RICEMATH_EXTREME_LIB` to the full path of the C library that the first step made (`target/release/libricemath_extreme_capi.so` on Linux).
Then add `Imports RiceMath.Extreme` to your code.

## Quick start

Put this in `Program.vb`. It makes a return level, a return level with a standard deviation, and a rejected call:

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Extreme

Namespace VbExample
    Module Program
        Sub Main()
            Dim inv As CultureInfo = CultureInfo.InvariantCulture
            Dim level As Double = Extreme.GevReturnLevel(100.0, 10.0, 2.0, 0.1)
            Console.WriteLine("return level: " & level.ToString("F6", inv))
            Dim chance As Double = Extreme.GevSf(level, 10.0, 2.0, 0.1)
            Console.WriteLine("exceedance probability: " & chance.ToString("F6", inv))

            Dim spread As UncertainResult = Extreme.GevReturnLevel(Measured.Exact(100), New Measured(10, 0.5), New Measured(2, 0.2), New Measured(0.1, 0.05))
            Console.WriteLine("uncertain return level: " & spread.ToString())

            Try
                Extreme.GevCdf(1.0, 0.0, -1.0, 0.1)
            Catch ex As ExtremeException
                Console.WriteLine("kind: " & ex.Kind.ToString())
                Console.WriteLine("field: " & ex.Field)
            End Try
        End Sub
    End Module
End Namespace
```

Output:

```text
return level: 21.681952
exceedance probability: 0.010000
uncertain return level: 21.681952475926458 +/- 1.9250745482643004
kind: InvalidInput
field: scale
```

## Read an error

A rejected call throws `ExtremeException`. A C status code is never a return value.
`Kind` is an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the input at fault. `Reason` is the reason from the C library.
`Position` is the zero-based place of the input in the C argument list, or `Nothing`.
`Function` names the C function. You can catch the exception and go on using the library.

## Numbers, arrays and results

Each function has a `Double` form and an overload with `Single`. Use `Single` for all numbers to select it.
A sample is an array: `Double()` or `Single()`. The library does not sort or copy it.
Counts (`r`, `run`, `k`) are `Integer`. Covariance arrays have exactly nine values, row by row.
Fits return `Params` or `ParamsF32` with `Loc`, `Scale` and `Shape`.
L-moments return `LMoments` or `LMomentsF32` with `L1`, `L2`, `L3` and `T3`.
Other results with several values are new arrays in the order of the C header.
All locations, scales, thresholds, levels and sample values use your data unit.
Shapes, probabilities, rates, indices and periods have no unit. Scale must be positive.
Shape is xi: positive means a heavy upper tail.

## Numbers with an uncertainty

If you measured an input, give it as `New Measured(value, stdDev)` in the same place. The method has the same name.
Use `Measured.Exact(x)` for an input that is exact. `stdDev` is in the unit of the input.
The example above shows a return level with a standard deviation. The result is an `UncertainResult`.
It has `Value` (the same bits as the plain call), `StdDev`, `Gradient` and `Warnings`.
`ToString` shows the value, then `+/-`, then the standard deviation. When an input plus or minus 2 standard deviations leaves its range, the result has a `near_limit` warning that names the input, and `ToString` shows it.
Where the formula jumps, an output can be unavailable. `IsAvailable` tells you. Reading `Value` then throws `ExtremeException`.
A `StdDev` that is negative, infinite or NaN throws `ExtremeException`.
For correlated inputs call the method with the ending `Propagate`, for example `GevReturnLevelPropagate`.

## Functions

Each function is a shared method of the class `Extreme`. Read the details of each function below the table.

| Function | What it does |
| --- | --- |
| `Version` | Returns the native library version as a string. |
| `SampleLMoments` | Tells you the L-moments of your own data. |
| `GevFitPwm` | Finds the GEV curve that suits your block maxima. |
| `GpdFitPwm` | Finds the GPD curve that suits the values above a threshold. |
| `GevFitMle` | Finds the GEV curve that gets the best likelihood score on your block maxima. |
| `GpdFitMle` | Finds the GPD curve that gets the best likelihood score on the values above a threshold. |
| `GevLogLikelihood` | Scores how well a GEV curve fits your block maxima. |
| `GpdLogLikelihood` | Scores how well a GPD curve fits your values above a threshold. |
| `MeanExcess` | Tells you the average distance of your values above a threshold. |
| `GevReturnLevel` | Tells you how high a level is that a block maximum passes once in a given number of blocks. |
| `GpdReturnLevel` | Tells you how high a level is that your data pass once in a given number of observations. |
| `GpdMeanExcess` | Tells you the average distance above a level for a GPD curve. |
| `GevReturnLevelGradient` | The GEV return level gradient in unitless, unitless and data units, respectively. |
| `GevReturnLevelVariance` | The GEV return level variance in squared data units. |
| `GpdReturnLevelGradient` | The GPD return level gradient in data units, unitless and data units, respectively. |
| `GpdReturnLevelVariance` | The GPD return level variance in squared data units. |
| `GevPdf` | Tells you how tightly the probability packs near a value. |
| `GevLnPdf` | Gives the natural logarithm of the density at a value. |
| `GevCdf` | Tells you the chance that a block maximum is at most a value. |
| `GevSf` | Tells you the chance that a block maximum is above a value. |
| `GevQuantile` | Tells you which value has a given cumulative probability. |
| `GpdPdf` | Tells you how tightly the probability packs near a value above the threshold. |
| `GpdLnPdf` | Gives the natural logarithm of the density at a value. |
| `GpdCdf` | Tells you the chance that a value above the threshold is at most `x`. |
| `GpdSf` | Tells you the chance that a value above the threshold is also above `x`. |
| `GpdQuantile` | Tells you which value has a given cumulative probability. |
| `GevMean` | Tells you the average value of a GEV curve. |
| `GevVariance` | Tells you how much a GEV curve spreads. |
| `GpdMean` | Tells you the average value of a GPD curve. |
| `GpdVariance` | Tells you how much a GPD curve spreads. |
| `GevLMoments` | Tells you the L-moments of a GEV curve. |
| `GpdLMoments` | Tells you the L-moments of a GPD curve. |
| `GevRLargestLogLikelihood` | The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values. |
| `PointProcessLogLikelihood` | The point process log-likelihood of exceedances in log inverse data units. |
| `GevScore` | The GEV score, 3 values in loc, scale, shape order. |
| `GevObservedInformation` | The GEV observed information, 9 values row by row in loc, scale, shape order. |
| `GpdScore` | The GPD score, 2 values in scale, shape order. |
| `GpdObservedInformation` | The GPD observed information, 4 values row by row in scale, shape order. |
| `GpdProfileLogLikelihood` | The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood. |
| `GpdShapeProfileInterval` | The GPD shape profile interval, 2 values: lower and upper shape. |
| `GevLKurtosis` | The gev l kurtosis result. |
| `GpdLKurtosis` | The gpd l kurtosis result. |
| `GevReturnPeriod` | The gev return period result. |
| `GpdReturnPeriod` | The gpd return period result. |
| `GevReturnLevelInterval` | The gev return level interval result. |
| `GpdReturnLevelInterval` | The gpd return level interval result. |
| `RunsClusterCount` | The runs cluster count result. |
| `RunsExtremalIndex` | The runs extremal index result. |
| `IntervalsExtremalIndex` | The intervals extremal index result. |
| `HillEstimator` | The hill estimator result. |
| `MomentEstimator` | The moment estimator result. |
| `PickandsEstimator` | The pickands estimator result. |

### Version

Returns the native library version as a string. Takes no inputs.

### SampleLMoments

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

**Method:** Computes the sample L-moments from weighted sums of the sorted data.

### GevFitPwm

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

**Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### GpdFitPwm

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

**Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### GevFitMle

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

### GpdFitMle

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

### GevLogLikelihood

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

**Method:** Adds up the log density of each value.

### GpdLogLikelihood

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

**Method:** Adds up the log density of each value.

### MeanExcess

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

**Method:** Averages `x - threshold` over the values above the threshold.

### GevReturnLevel

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

**Method:** Takes the quantile at `1 - 1 / period`.

### GpdReturnLevel

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**Inputs:**
- `period` (number of observations): finite, above 0.
- `rate` (no unit): the share of observations above the threshold. Finite, above 0, at most 1.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold.

**Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### GpdMeanExcess

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**Inputs:**
- `level` (data unit): finite, at least the threshold.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The average excess (data unit).

**It fails when:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`.

**Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

### GevReturnLevelGradient

The GEV return level gradient in unitless, unitless and data units, respectively.

Returns three components: loc, scale, shape for GEV (units: unitless, unitless, data), or rate, scale, shape for GPD (units: data, unitless, data).

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GevReturnLevelVariance

The GEV return level variance in squared data units.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

Returns a variance in squared data units.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdReturnLevelGradient

The GPD return level gradient in data units, unitless and data units, respectively.

Returns three components: loc, scale, shape for GEV (units: unitless, unitless, data), or rate, scale, shape for GPD (units: data, unitless, data).

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdReturnLevelVariance

The GPD return level variance in squared data units.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

Returns a variance in squared data units.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GevPdf

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

**Method:** Evaluates the GEV density formula.

### GevLnPdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GEV density in one step, so no precision is lost.

### GevCdf

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV cumulative formula.

### GevSf

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### GevQuantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

**Method:** Inverts the GEV cumulative formula.

### GpdPdf

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD density formula.

### GpdLnPdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GPD density in one step.

### GpdCdf

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD cumulative formula.

### GpdSf

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD survival formula.

### GpdQuantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

**Method:** Inverts the GPD cumulative formula.

### GevMean

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### GevVariance

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### GpdMean

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### GpdVariance

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GPD variance.

### GevLMoments

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GEV L-moments.

### GpdLMoments

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GPD L-moments.

### GevRLargestLogLikelihood

The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.

`data` holds blocks of `r` maxima in descending order within each block. `r` is a positive count. Returns the log-likelihood score.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### PointProcessLogLikelihood

The point process log-likelihood of exceedances in log inverse data units.

`data` holds values above `threshold`. `blocks` is a positive exposure in blocks. Returns the point-process log-likelihood score. Data may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GevScore

The GEV score, 3 values in loc, scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GevObservedInformation

The GEV observed information, 9 values row by row in loc, scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdScore

The GPD score, 2 values in scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdObservedInformation

The GPD observed information, 4 values row by row in scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdProfileLogLikelihood

The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.

At fixed unitless `shape`, returns the maximizing scale in data units and the profile log-likelihood. Data are exceedances above the known threshold in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdShapeProfileInterval

The GPD shape profile interval, 2 values: lower and upper shape.

`critical` is a positive unitless likelihood-ratio cutoff. Returns lower and upper unitless shape limits. Data are exceedances above the threshold in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GevLKurtosis

The gev l kurtosis result.

Takes a finite unitless shape below 1. Returns unitless L-kurtosis, the fourth L-moment divided by the second.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdLKurtosis

The gpd l kurtosis result.

Takes a finite unitless shape below 1. Returns unitless L-kurtosis, the fourth L-moment divided by the second.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GevReturnPeriod

The gev return period result.

Returns a period in blocks for GEV or observations for GPD. GPD also takes an exceedance rate above 0 and at most 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdReturnPeriod

The gpd return period result.

Returns a period in blocks for GEV or observations for GPD. GPD also takes an exceedance rate above 0 and at most 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GevReturnLevelInterval

The gev return level interval result.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

`z` is a nonnegative normal critical value. Returns lower and upper levels in data units. `period` is above 1 for GEV; for GPD, `period * rate` must be above 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### GpdReturnLevelInterval

The gpd return level interval result.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

`z` is a nonnegative normal critical value. Returns lower and upper levels in data units. `period` is above 1 for GEV; for GPD, `period * rate` must be above 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### RunsClusterCount

The runs cluster count result.

`data` is in observation order. Values above `threshold` count as exceedances. `run`, where present, is the positive count of consecutive nonexceedances that separates clusters. Returns a cluster count or a unitless extremal index as named.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### RunsExtremalIndex

The runs extremal index result.

`data` is in observation order. Values above `threshold` count as exceedances. `run`, where present, is the positive count of consecutive nonexceedances that separates clusters. Returns a cluster count or a unitless extremal index as named.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### IntervalsExtremalIndex

The intervals extremal index result.

`data` is in observation order. Values above `threshold` count as exceedances. `run`, where present, is the positive count of consecutive nonexceedances that separates clusters. Returns a cluster count or a unitless extremal index as named.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### HillEstimator

The hill estimator result.

`data` is sorted ascending and positive. `k` is the count of upper order statistics to use, positive and smaller than the sample length. Returns a unitless tail index.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### MomentEstimator

The moment estimator result.

`data` is sorted ascending and positive. `k` is the count of upper order statistics to use, positive and smaller than the sample length. Returns a unitless tail index.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### PickandsEstimator

The pickands estimator result.

`data` is sorted ascending and positive. `k` is the count of upper order statistics to use, positive and smaller than the sample length. Returns a unitless tail index.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

The uncertain forms of the functions (the `_u` and `_propagate` names of the C header) are described in the section above, not one by one.

Not in this language: gev_cdf_propagate gev_cdf_u gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_ln_pdf_propagate gev_ln_pdf_u gev_mean_propagate gev_mean_u gev_pdf_propagate gev_pdf_u gev_quantile_propagate gev_quantile_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gev_sf_propagate gev_sf_u gev_variance_propagate gev_variance_u gpd_cdf_propagate gpd_cdf_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_ln_pdf_propagate gpd_ln_pdf_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_mean_propagate gpd_mean_u gpd_pdf_propagate gpd_pdf_u gpd_quantile_propagate gpd_quantile_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_sf_propagate gpd_sf_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

## Release notes

No release yet. The Visual Basic page and its tests are new; the assembly is the C# assembly of version 0.1.2.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
