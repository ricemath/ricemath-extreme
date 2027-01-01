# extreme, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/extreme.svg)](https://pkg.go.dev/ricemath.com/extreme)

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. The Go package `extreme` helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work.

The package has these parts:

- The GEV curve (generalised extreme value) for block maxima, such as the highest river level of each year.
- The GPD curve (generalised Pareto) for the values above a high threshold.
- Fits of both curves to your data, by maximum likelihood and by probability-weighted moments (PWM).
- L-moments, return levels with ranges, log-likelihood scores, and tools to choose a threshold.

It works with `float32` and `float64` numbers. It is a port of the Rust crate `ricemath-extreme`. It is pure Go: it needs no cgo and no other module.

## Install

Install the module with `go get ricemath.com/extreme@v0.1.2`. To build from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-extreme.git
cd ricemath-extreme/go
go test ./...
```

To use the package in your own project, make a Go workspace. Run this in the folder of your project (it has a `go.mod` with module `example`). Replace the path with the path of your checkout:

```sh
go work init . /path/to/ricemath-extreme/go
```

Then add the import line to your code:

```go
import extreme "ricemath.com/extreme"
```

- Go version: 1.24 or later (the `go` line of `go.mod`).
- The standard library is the only dependency.
- Platforms: the code is plain Go. It builds for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

## Quick start

This program gets a result. It calls the GEV density at one point:

```go
package main

import (
	"fmt"

	extreme "ricemath.com/extreme"
)

func main() {
	density, err := extreme.GevPdf(-3.0, 0.0, 1.0, -2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("gev_pdf = %.10g\n", density)
}
```

```text
gev_pdf = 0.02681734537
```

This program shows an error. The point is outside the curve, so no log density exists. The program tests the error with `errors.Is` and reads its text with `errors.As`:

```go
package main

import (
	"errors"
	"fmt"

	extreme "ricemath.com/extreme"
)

func main() {
	_, err := extreme.GevLnPdf(0.5, 0.0, 1.0, -2.0)
	var noValue *extreme.NoValueError
	fmt.Println(errors.Is(err, extreme.ErrNoValue), errors.Is(err, extreme.ErrInvalidInput))
	if errors.As(err, &noValue) {
		fmt.Println(noValue.Reason)
	}
}
```

```text
true false
x is outside the support: the density is 0
```

## Functions

Each function is generic over the type `Float` (`float32` or `float64`). Each function returns a result and an error. The index below links to the section of each function. Each section has the same parts: plain words, call, inputs, result, errors, example and method.

| Group | Functions |
|---|---|
| GEV and GPD curves | [`GevPdf`](#gevpdf), [`GevLnPdf`](#gevlnpdf), [`GevCdf`](#gevcdf), [`GevSf`](#gevsf), [`GevQuantile`](#gevquantile), [`GpdPdf`](#gpdpdf), [`GpdLnPdf`](#gpdlnpdf), [`GpdCdf`](#gpdcdf), [`GpdSf`](#gpdsf), [`GpdQuantile`](#gpdquantile) |
| Means and variances | [`GevMean`](#gevmean), [`GevVariance`](#gevvariance), [`GpdMean`](#gpdmean), [`GpdVariance`](#gpdvariance) |
| L-moments | [`GevLMoments`](#gevlmoments), [`GpdLMoments`](#gpdlmoments), [`GevLKurtosis`](#gevlkurtosis), [`GpdLKurtosis`](#gpdlkurtosis), [`SampleLMoments`](#samplelmoments) |
| Fits | [`GevFitPwm`](#gevfitpwm), [`GpdFitPwm`](#gpdfitpwm), [`GevFitMle`](#gevfitmle), [`GpdFitMle`](#gpdfitmle), [`GpdProfileLogLikelihood`](#gpdprofileloglikelihood), [`GpdShapeProfileInterval`](#gpdshapeprofileinterval) |
| Log-likelihoods, scores and information | [`GevLogLikelihood`](#gevloglikelihood), [`GpdLogLikelihood`](#gpdloglikelihood), [`GevRLargestLogLikelihood`](#gevrlargestloglikelihood), [`PointProcessLogLikelihood`](#pointprocessloglikelihood), [`GevScore`](#gevscore), [`GevObservedInformation`](#gevobservedinformation), [`GpdScore`](#gpdscore), [`GpdObservedInformation`](#gpdobservedinformation) |
| Return levels | [`GevReturnLevel`](#gevreturnlevel), [`GpdReturnLevel`](#gpdreturnlevel), [`GevReturnPeriod`](#gevreturnperiod), [`GpdReturnPeriod`](#gpdreturnperiod), [`GevReturnLevelGradient`](#gevreturnlevelgradient), [`GpdReturnLevelGradient`](#gpdreturnlevelgradient), [`GevReturnLevelVariance`](#gevreturnlevelvariance), [`GpdReturnLevelVariance`](#gpdreturnlevelvariance), [`GevReturnLevelInterval`](#gevreturnlevelinterval), [`GpdReturnLevelInterval`](#gpdreturnlevelinterval) |
| Threshold diagnostics | [`RunsClusterCount`](#runsclustercount), [`RunsExtremalIndex`](#runsextremalindex), [`IntervalsExtremalIndex`](#intervalsextremalindex), [`MeanExcess`](#meanexcess), [`GpdMeanExcess`](#gpdmeanexcess), [`HillEstimator`](#hillestimator), [`MomentEstimator`](#momentestimator), [`PickandsEstimator`](#pickandsestimator) |

Also see the result types `Params[T]` and `LMoments[T]` in the section "Number types".

Words that the sections use:

- **Block maximum:** the largest value in a block of time, for example the highest level in one year.
- **Threshold:** a high value. For the GPD, only the data above it count.
- **Return period:** the average time between events that pass a level. A 100-year level is passed once in 100 years, on average.
- **Return level:** the level that goes with a return period.
- **Rate:** the share of your observations that are above the threshold.
- **Log-likelihood:** a score of how well a curve fits your data. A higher score is a better fit.
- **L-moments:** a few numbers that sum up a sample. Odd large values disturb them less than they disturb the usual moments.
- **Data unit:** the unit of your data, for example metres. Locations, scales, thresholds and levels use it.

Each example below is one complete call with real values. A test of the package runs each example and compares its printed result with the block under it.

### `GevPdf`

- **In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.
- **Call:** `func GevPdf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The density, in 1 / (data unit). It is 0 beyond the end of the curve.
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevPdf(-3.0, 0.0, 1.0, -2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.026817
```

- **Method:** Evaluates the GEV density formula.

### `GevLnPdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `func GevLnPdf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The log of the density (no unit).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevLnPdf(-3.0, 0.0, 1.0, -2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
-3.6187
```

- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### `GevCdf`

- **In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.
- **Call:** `func GevCdf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. A probability from 0 to 1.
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevCdf(1.0, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.68008
```

- **Method:** Evaluates the GEV cumulative formula.

### `GevSf`

- **In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.
- **Call:** `func GevSf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. A probability from 0 to 1.
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevSf(1.0, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.31992
```

- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### `GevQuantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `func GevQuantile[T Float](p T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | no unit | the cumulative probability | From 0 to 1, with 0 and 1 allowed. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The value (data unit) that a block maximum stays below with probability `p`.
- **Errors:** The call returns an error in these cases: `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevQuantile(0.99, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
5.841
```

- **Method:** Inverts the GEV cumulative formula.

### `GpdPdf`

- **In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.
- **Call:** `func GpdPdf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdPdf(1.0, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.35049
```

- **Method:** Evaluates the GPD density formula.

### `GpdLnPdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `func GpdLnPdf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The log of the density (no unit).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdLnPdf(1.0, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
-1.0484
```

- **Method:** Takes the log of the GPD density in one step.

### `GpdCdf`

- **In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.
- **Call:** `func GpdCdf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdCdf(1.0, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.61446
```

- **Method:** Evaluates the GPD cumulative formula.

### `GpdSf`

- **In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.
- **Call:** `func GpdSf[T Float](x T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | data unit | the value to look at | Finite. |
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdSf(1.0, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.38554
```

- **Method:** Evaluates the GPD survival formula.

### `GpdQuantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `func GpdQuantile[T Float](p T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | no unit | the cumulative probability | From 0 to 1, with 0 and 1 allowed. |
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The value (data unit) that an excess stays below with probability `p`.
- **Errors:** The call returns an error in these cases: `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above). The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdQuantile(0.99, 0.0, 1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
5.8489
```

- **Method:** Inverts the GPD cumulative formula.

### `GevMean`

- **In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.
- **Call:** `func GevMean[T Float](loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** `T`. The mean (data unit).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevMean(4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
5.3726
```

- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### `GevVariance`

- **In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.
- **Call:** `func GevVariance[T Float](loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1/2. |

- **Result:** `T`. The variance (data unit squared).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevVariance(4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
8.905
```

- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### `GpdMean`

- **In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.
- **Call:** `func GpdMean[T Float](loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** `T`. The mean (data unit).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdMean(2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
5.3333
```

- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### `GpdVariance`

- **In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.
- **Call:** `func GpdVariance[T Float](loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1/2. |

- **Result:** `T`. The variance (data unit squared).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdVariance(2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
13.889
```

- **Method:** Evaluates the closed formula for the GPD variance.

### `GevLMoments`

- **In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `func GevLMoments[T Float](loc T, scale T, shape T) (LMoments[T], error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** `LMoments[T]`. The four L-moment fields, in data units except `t3`. The fields are `L1`, `L2` and `L3` (data unit) and `T3` (no unit).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevLMoments(4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
{5.3726 1.534 0.36175 0.23582}
```

- **Method:** Evaluates the closed formulas for the GEV L-moments.

### `GpdLMoments`

- **In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `func GpdLMoments[T Float](loc T, scale T, shape T) (LMoments[T], error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `loc` | `T` | data unit | the threshold | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** `LMoments[T]`. The four L-moment fields, in data units except `t3`. The fields are `L1`, `L2` and `L3` (data unit) and `T3` (no unit).
- **Errors:** The call returns an error in these cases: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdLMoments(2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
{5.3333 1.7544 0.66546 0.37931}
```

- **Method:** Evaluates the closed formulas for the GPD L-moments.

### `GevLKurtosis`

- **In plain words:** Tells you the L-kurtosis of a GEV curve: how heavy its tails are, as one number.
- **Call:** `func GevLKurtosis[T Float](shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** `T`. The L-kurtosis (no unit).
- **Errors:** The call returns an error in these cases: `shape` is not finite, or is 1 or above. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevLKurtosis(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.17974
```

- **Method:** Evaluates the closed formula for the GEV L-kurtosis.

### `GpdLKurtosis`

- **In plain words:** Tells you the L-kurtosis of a GPD curve: how heavy its tail is, as one number.
- **Call:** `func GpdLKurtosis[T Float](shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** `T`. The L-kurtosis (no unit).
- **Errors:** The call returns an error in these cases: `shape` is not finite, or is 1 or above. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdLKurtosis(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.20424
```

- **Method:** Evaluates the closed formula for the GPD L-kurtosis.

### `SampleLMoments`

- **In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.
- **Call:** `func SampleLMoments[T Float](data []T) (LMoments[T], error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your sample, in ascending order | At least 3 values, all finite. |

- **Result:** `LMoments[T]`. The four L-moment fields. The fields are `L1`, `L2` and `L3` (data unit) and `T3` (no unit).
- **Errors:** The call returns an error in these cases: `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.SampleLMoments([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5})
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
{5.6667 1.9424 0.6303 0.32449}
```

- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### `GevFitPwm`

- **In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.
- **Call:** `func GevFitPwm[T Float](data []T) (Params[T], error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your block maxima, in ascending order | At least 3 values, all finite. |

- **Result:** `Params[T]`. The fitted `loc`, `scale` and `shape`. The fields are `Loc` (data unit), `Scale` (data unit) and `Shape` (no unit).
- **Errors:** The call returns an error in these cases: `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists), `ErrNoConvergence` (the search does not converge). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevFitPwm([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5})
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
{3.7986 2.1632 0.22714}
```

- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### `GpdFitPwm`

- **In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.
- **Call:** `func GpdFitPwm[T Float](data []T, threshold T) (Params[T], error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in ascending order | At least 3 values, all finite and all at least the threshold. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |

- **Result:** `Params[T]`. The fitted `loc` (equal to the threshold), `scale` and `shape`. The fields are `Loc` (data unit), `Scale` (data unit) and `Shape` (no unit).
- **Errors:** The call returns an error in these cases: `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists), `ErrNoConvergence` (the search does not converge). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdFitPwm([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
{2 3.2548 0.11232}
```

- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### `GevFitMle`

- **In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.
- **Call:** `func GevFitMle[T Float](data []T) (Params[T], error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your block maxima, in any order | At least 3 values, all finite, not all equal. |

- **Result:** `Params[T]`. The fitted `loc`, `scale` and `shape`. The fields are `Loc` (data unit), `Scale` (data unit) and `Shape` (no unit).
- **Errors:** The call returns an error in these cases: `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists), `ErrNoConvergence` (the search does not converge). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevFitMle([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5})
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
{3.7382 1.7929 0.43251}
```

- **Method:** Maximum likelihood, with a numerical search.

### `GpdFitMle`

- **In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.
- **Call:** `func GpdFitMle[T Float](data []T, threshold T) (Params[T], error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in any order | At least 3 values, all finite and all at least the threshold, not all equal. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |

- **Result:** `Params[T]`. The fitted `loc` (equal to the threshold), `scale` and `shape`. The fields are `Loc` (data unit), `Scale` (data unit) and `Shape` (no unit).
- **Errors:** The call returns an error in these cases: `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists), `ErrNoConvergence` (the search does not converge). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdFitMle([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
{2 4.4139 -0.19518}
```

- **Method:** Maximum likelihood, with a numerical search.

### `GpdProfileLogLikelihood`

- **In plain words:** Fits the GPD scale for a shape that you fix, and tells you the best score for that shape. Use it to see how the fit changes with the shape.
- **Call:** `func GpdProfileLogLikelihood[T Float](data []T, threshold T, shape T) ([2]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in any order | At least 3 values, all finite, all at least the threshold, not all equal. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `shape` | `T` | no unit | the fixed shape | Finite, above -1. |

- **Result:** `[2]T`. An array of 2 numbers: the best scale (data unit), then the maximum log-likelihood (no unit).
- **Errors:** The call returns an error in these cases: An input is not valid, the data are all equal, the shape is -1 or below, or the search does not converge. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists), `ErrNoConvergence` (the search does not converge). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdProfileLogLikelihood([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[3.3972 -27.718]
```

- **Method:** Maximises the GPD log-likelihood over the logarithm of the scale, with a Newton search.

### `GpdShapeProfileInterval`

- **In plain words:** Gives the range of shape values that fit your data nearly as well as the best shape. Use it to see how sure you can be about the shape.
- **Call:** `func GpdShapeProfileInterval[T Float](data []T, threshold T, critical T) ([2]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in any order | At least 3 values, all finite, all at least the threshold, not all equal. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `critical` | `T` | no unit | the cut-off of the likelihood-ratio test, for example 3.84 for 95 percent. A small value makes a narrow range | Finite, above 0. |

- **Result:** `[2]T`. An array of 2 numbers (no unit): the lower and the upper end of the shape range.
- **Errors:** The call returns an error in these cases: An input is not valid, the data are all equal, the fit is not available, the range has no crossing, or the solve does not converge. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists), `ErrNoConvergence` (the search does not converge). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdShapeProfileInterval([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[-0.54439 0.25851]
```

- **Method:** Finds the two shapes where the profile likelihood-ratio deviance equals `critical`.

### `GevLogLikelihood`

- **In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.
- **Call:** `func GevLogLikelihood[T Float](data []T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your block maxima, in any order | At least 1 value, all finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The score (no unit).
- **Errors:** The call returns an error in these cases: `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevLogLikelihood([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
-29.26
```

- **Method:** Adds up the log density of each value.

### `GpdLogLikelihood`

- **In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.
- **Call:** `func GpdLogLikelihood[T Float](data []T, threshold T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in any order | At least 1 value, all finite and all inside the range of the curve. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The score (no unit).
- **Errors:** The call returns an error in these cases: `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdLogLikelihood([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
-27.799
```

- **Method:** Adds up the log density of each value.

### `GevRLargestLogLikelihood`

- **In plain words:** Gives the log-likelihood score of a GEV curve for blocks that hold the r largest values each. Use it when you keep more than the one top value of each block.
- **Call:** `func GevRLargestLogLikelihood[T Float](data []T, r int, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | the blocks, each with r values, one block after the other, each block from large to small | Finite. |
| `r` | `int` | count | the number of values in each block | At least 1. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The log-likelihood (no unit).
- **Errors:** The call returns an error in these cases: An input is not valid, a block is not in descending order, or a value is outside the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevRLargestLogLikelihood([]float64{9.1, 7.2, 8.4, 6.9, 10.3, 8.8}, 2, 7.0, 1.5, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
-10.629
```

- **Method:** Adds the log density of the r largest values of each block.

### `PointProcessLogLikelihood`

- **In plain words:** Gives the log-likelihood score of the point process model for the values above a threshold. Use it to fit the block maxima and the threshold exceedances in one model.
- **Call:** `func PointProcessLogLikelihood[T Float](data []T, threshold T, blocks T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | only your values above the threshold | Finite, all above the threshold. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `blocks` | `T` | number of blocks, such as years | the length of the record | Finite, above 0. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The log-likelihood (no unit).
- **Errors:** The call returns an error in these cases: An input is not valid, no value is above the threshold, or a value is outside the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.PointProcessLogLikelihood([]float64{5.7, 6.8, 8.3, 10.1, 13.5}, 5.0, 12.0, 6.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
-30.525
```

- **Method:** Evaluates the exceedance process log-likelihood.

### `GevScore`

- **In plain words:** Gives the slope of the GEV log-likelihood for each curve number. A slope of 0 for all three numbers means that you are at the best fit.
- **Call:** `func GevScore[T Float](data []T, loc T, scale T, shape T) ([3]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your block maxima | At least 1 value, all finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `[3]T`. An array of 3 numbers: the slope for `loc`, `scale` and `shape`.
- **Errors:** The call returns an error in these cases: An input is not valid, or a value is outside the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevScore([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[0.069365 0.28583 3.4848]
```

- **Method:** Evaluates the gradient of the GEV log-likelihood.

### `GevObservedInformation`

- **In plain words:** Tells you how sharply the GEV log-likelihood bends at a curve. Use it to get the error of a fitted curve.
- **Call:** `func GevObservedInformation[T Float](data []T, loc T, scale T, shape T) ([3][3]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your block maxima | At least 1 value, all finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `[3][3]T`. A 3 by 3 array in the order `loc`, `scale`, `shape`.
- **Errors:** The call returns an error in these cases: An input is not valid, or a value is outside the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevObservedInformation([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[[3.2417 -1.662 1.555] [-1.662 4.664 5.576] [1.555 5.576 25.075]]
```

- **Method:** Evaluates the negative second derivatives of the GEV log-likelihood.

### `GpdScore`

- **In plain words:** Gives the slope of the GPD log-likelihood for the scale and the shape. A slope of 0 for both means that you are at the best fit.
- **Call:** `func GpdScore[T Float](data []T, threshold T, scale T, shape T) ([2]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values | At least 1 value, all finite, all at least the threshold. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `[2]T`. An array of 2 numbers: the slope for `scale` and `shape`.
- **Errors:** The call returns an error in these cases: An input is not valid, or a value is outside the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdScore([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[0.44105 -0.35966]
```

- **Method:** Evaluates the gradient of the GPD log-likelihood.

### `GpdObservedInformation`

- **In plain words:** Tells you how sharply the GPD log-likelihood bends at a curve. Use it to get the error of a fitted curve.
- **Call:** `func GpdObservedInformation[T Float](data []T, threshold T, scale T, shape T) ([2][2]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values | At least 1 value, all finite, all at least the threshold. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `[2][2]T`. A 2 by 2 array in the order `scale`, `shape`.
- **Errors:** The call returns an error in these cases: An input is not valid, or a value is outside the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdObservedInformation([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[[1.381 3.3542] [3.3542 13.301]]
```

- **Method:** Evaluates the negative second derivatives of the GPD log-likelihood.

### `GevReturnLevel`

- **In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".
- **Call:** `func GevReturnLevel[T Float](period T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of blocks, such as years | finite, above 1 | - |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The return level (data unit).
- **Errors:** The call returns an error in these cases: `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevReturnLevel(100, 4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
15.682
```

- **Method:** Takes the quantile at `1 - 1 / period`.

### `GpdReturnLevel`

- **In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.
- **Call:** `func GpdReturnLevel[T Float](period T, rate T, threshold T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of observations | finite, above 0 | - |
| `rate` | `T` | no unit | the share of observations above the threshold | Finite, above 0, at most 1. |
| `threshold` | `T` | data unit | finite | - |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The return level (data unit).
- **Errors:** The call returns an error in these cases: An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdReturnLevel(100, 0.4, 2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
15.384
```

- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### `GevReturnPeriod`

- **In plain words:** Tells you how many blocks pass, on average, between two block maxima above a level. This is the reverse of `GevReturnLevel`.
- **Call:** `func GevReturnPeriod[T Float](level T, loc T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `T` | data unit | the level to look at | Finite. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The return period (number of blocks). A level below the curve gives 1.
- **Errors:** The call returns an error in these cases: An input is not valid, the result is too large for the number type, or the level is at the upper end of the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevReturnPeriod(9.0, 4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
9.8222
```

- **Method:** Takes the inverse of the survival probability at the level.

### `GpdReturnPeriod`

- **In plain words:** Tells you how many observations pass, on average, between two values above a level. This is the reverse of `GpdReturnLevel`.
- **Call:** `func GpdReturnPeriod[T Float](level T, rate T, threshold T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `T` | data unit | the level to look at | Finite, at least the threshold. |
| `rate` | `T` | no unit | the share of observations above the threshold | Finite, above 0, at most 1. |
| `threshold` | `T` | data unit | the high value | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `T`. The return period (number of observations).
- **Errors:** The call returns an error in these cases: An input is not valid, the level is below the threshold, the result is too large, or the level is at the upper end of the curve. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdReturnPeriod(12.0, 0.4, 2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
44.394
```

- **Method:** Evaluates the inverse of the exceedance probability at the level.

### `GevReturnLevelGradient`

- **In plain words:** Tells you how the GEV return level changes when each curve number changes. Use it with the covariance of a fit.
- **Call:** `func GevReturnLevelGradient[T Float](period T, loc T, scale T, shape T) ([3]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of blocks | the return period | Finite, above 1. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `[3]T`. An array of 3 numbers: the change per unit of `loc`, `scale` and `shape`.
- **Errors:** The call returns an error in these cases: An input is not valid, or a part of the result is not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevReturnLevelGradient(100, 4.0, 2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[1 5.841 28.922]
```

- **Method:** Evaluates the derivatives of the return level formula.

### `GpdReturnLevelGradient`

- **In plain words:** Tells you how the GPD return level changes when each curve number changes. Use it with the covariance of a fit.
- **Call:** `func GpdReturnLevelGradient[T Float](period T, rate T, threshold T, scale T, shape T) ([3]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of observations | the return period | Finite, above 0. |
| `rate` | `T` | no unit | the share of observations above the threshold | Finite, above 0, at most 1. |
| `threshold` | `T` | data unit | the high value | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |

- **Result:** `[3]T`. An array of 3 numbers: the change per unit of `rate`, `scale` and `shape`.
- **Errors:** The call returns an error in these cases: An input is not valid, `period` times `rate` is below 1, or a part of the result is not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdReturnLevelGradient(100, 0.4, 2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[10.846 4.4613 26.2]
```

- **Method:** Evaluates the derivatives of the return level formula.

### `GevReturnLevelVariance`

- **In plain words:** Gives the variance of the GEV return level, from the covariance of the fitted numbers. Use it to get the error of a return level.
- **Call:** `func GevReturnLevelVariance[T Float](period T, loc T, scale T, shape T, cov [3][3]T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of blocks | the return period | Finite, above 1. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |
| `cov` | `[3][3]T` | squared units | the covariance matrix of `loc`, `scale` and `shape` | Finite and symmetric. |

- **Result:** `T`. The variance (data unit squared).
- **Errors:** The call returns an error in these cases: An input is not valid, `cov` is not finite or not symmetric, or the variance is negative or not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevReturnLevelVariance(100, 4.0, 2.0, 0.1, [3][3]float64{{0.04, 0, 0}, {0, 0.02, 0}, {0, 0, 0.001}})
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
1.5588
```

- **Method:** Computes `g' * cov * g` with the return level gradient `g`.

### `GpdReturnLevelVariance`

- **In plain words:** Gives the variance of the GPD return level, from the covariance of the fitted numbers. Use it to get the error of a return level.
- **Call:** `func GpdReturnLevelVariance[T Float](period T, rate T, threshold T, scale T, shape T, cov [3][3]T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of observations | the return period | Finite, above 0. |
| `rate` | `T` | no unit | the share of observations above the threshold | Finite, above 0, at most 1. |
| `threshold` | `T` | data unit | the high value | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |
| `cov` | `[3][3]T` | squared units | the covariance matrix of `rate`, `scale` and `shape` | Finite and symmetric. |

- **Result:** `T`. The variance (data unit squared).
- **Errors:** The call returns an error in these cases: An input is not valid, `cov` is not finite or not symmetric, or the variance is negative or not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdReturnLevelVariance(100, 0.4, 2.0, 3.0, 0.1, [3][3]float64{{0.04, 0, 0}, {0, 0.02, 0}, {0, 0, 0.001}})
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
5.7899
```

- **Method:** Computes `g' * cov * g` with the return level gradient `g`.

### `GevReturnLevelInterval`

- **In plain words:** Gives a range around the GEV return level that shows how sure you can be about it. Use it to report a flood level with its error.
- **Call:** `func GevReturnLevelInterval[T Float](period T, loc T, scale T, shape T, cov [3][3]T, z T) ([2]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of blocks | the return period | Finite, above 1. |
| `loc` | `T` | data unit | where the curve sits | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |
| `cov` | `[3][3]T` | squared units | the covariance matrix of `loc`, `scale` and `shape` | Finite and symmetric. |
| `z` | `T` | no unit | the width of the range in standard errors, for example 1.96 for 95 percent | Finite, above 0. |

- **Result:** `[2]T`. An array of 2 numbers (data unit): the lower and the upper end.
- **Errors:** The call returns an error in these cases: An input is not valid, the variance is not valid, or an end of the range is not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GevReturnLevelInterval(100, 4.0, 2.0, 0.1, [3][3]float64{{0.04, 0, 0}, {0, 0.02, 0}, {0, 0, 0.001}}, 1.96)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[13.235 18.129]
```

- **Method:** Gives the return level plus and minus `z` times the square root of its variance.

### `GpdReturnLevelInterval`

- **In plain words:** Gives a range around the GPD return level that shows how sure you can be about it. Use it to report a level with its error.
- **Call:** `func GpdReturnLevelInterval[T Float](period T, rate T, threshold T, scale T, shape T, cov [3][3]T, z T) ([2]T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | number of observations | the return period | Finite, above 0. |
| `rate` | `T` | no unit | the share of observations above the threshold | Finite, above 0, at most 1. |
| `threshold` | `T` | data unit | the high value | Finite. |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite. |
| `cov` | `[3][3]T` | squared units | the covariance matrix of `rate`, `scale` and `shape` | Finite and symmetric. |
| `z` | `T` | no unit | the width of the range in standard errors, for example 1.96 for 95 percent | Finite, above 0. |

- **Result:** `[2]T`. An array of 2 numbers (data unit): the lower and the upper end.
- **Errors:** The call returns an error in these cases: An input is not valid, the variance is not valid, or an end of the range is not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdReturnLevelInterval(100, 0.4, 2.0, 3.0, 0.1, [3][3]float64{{0.04, 0, 0}, {0, 0.02, 0}, {0, 0, 0.001}}, 1.96)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
[10.668 20.1]
```

- **Method:** Gives the return level plus and minus `z` times the square root of its variance.

### `RunsClusterCount`

- **In plain words:** Counts the groups of high values in a series. Two high values are in one group when fewer than `run` low values lie between them.
- **Call:** `func RunsClusterCount[T Float](data []T, threshold T, run int) (int, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your series, in time order | At least 2 values, all finite. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `run` | `int` | count | the number of low values that ends a group | At least 1. |

- **Result:** `int`. The number of groups. It is 0 when no value is above the threshold.
- **Errors:** The call returns an error in these cases: `data` has fewer than 2 values or a value that is not finite, `threshold` is not finite, or `run` is below 1. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.RunsClusterCount([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 5.0, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", result)
```

```text
1
```

- **Method:** Counts the groups of values above the threshold that are separated by at least `run` values at or below it.

### `RunsExtremalIndex`

- **In plain words:** Tells you how much the high values come in groups. An index of 1 means they are alone. A small index means long groups.
- **Call:** `func RunsExtremalIndex[T Float](data []T, threshold T, run int) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your series, in time order | At least 2 values, all finite. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |
| `run` | `int` | count | the number of low values that ends a group | At least 1. |

- **Result:** `T`. The extremal index (no unit), from 0 to 1.
- **Errors:** The call returns an error in these cases: `data` has fewer than 2 values or a value that is not finite, `threshold` is not finite, or `run` is below 1. It also fails when no value is above the threshold. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.RunsExtremalIndex([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 5.0, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.2
```

- **Method:** Divides the number of groups by the number of values above the threshold.

### `IntervalsExtremalIndex`

- **In plain words:** Tells you how much the high values come in groups, from the gaps between them. It needs no choice of a run length.
- **Call:** `func IntervalsExtremalIndex[T Float](data []T, threshold T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your series, in time order | At least 2 values, all finite. |
| `threshold` | `T` | data unit | the high value that you chose | Finite. |

- **Result:** `T`. The extremal index (no unit), at most 1.
- **Errors:** The call returns an error in these cases: `data` has fewer than 2 values or a value that is not finite, or `threshold` is not finite. It also fails when too few values are above the threshold. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.IntervalsExtremalIndex([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
1
```

- **Method:** Evaluates the intervals estimator from the gaps between the values above the threshold.

### `MeanExcess`

- **In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.
- **Call:** `func MeanExcess[T Float](data []T, threshold T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in any order | At least 1 value, all finite. |
| `threshold` | `T` | data unit | finite | - |

- **Result:** `T`. The average excess (data unit).
- **Errors:** The call returns an error in these cases: `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.MeanExcess([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 5.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
3.88
```

- **Method:** Averages `x - threshold` over the values above the threshold.

### `GpdMeanExcess`

- **In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.
- **Call:** `func GpdMeanExcess[T Float](level T, threshold T, scale T, shape T) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `T` | data unit | finite, at least the threshold | - |
| `threshold` | `T` | data unit | finite | - |
| `scale` | `T` | data unit | how wide the curve is | Finite, above 0. |
| `shape` | `T` | no unit | how heavy the tail is | Finite, below 1. |

- **Result:** `T`. The average excess (data unit).
- **Errors:** The call returns an error in these cases: An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.GpdMeanExcess(6.0, 2.0, 3.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
3.7778
```

- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

### `HillEstimator`

- **In plain words:** Estimates how heavy the tail is, from the largest values of your data. It is meant for tails that have no top limit.
- **Call:** `func HillEstimator[T Float](data []T, k int) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in ascending order | All finite. The value below the `k` largest must be above 0. |
| `k` | `int` | count | the number of the largest values to use | From 1 to the number of values minus 1. |

- **Result:** `T`. The tail index estimate (no unit).
- **Errors:** The call returns an error in these cases: `data` is not finite or not in ascending order, `k` is out of range, the value below the `k` largest is not above 0, or the result is not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.HillEstimator([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 4)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.49663
```

- **Method:** Averages the logarithm of the ratio of each of the `k` largest values to the value below them.

### `MomentEstimator`

- **In plain words:** Estimates how heavy the tail is, from the largest values of your data. It works for tails with or without a top limit.
- **Call:** `func MomentEstimator[T Float](data []T, k int) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in ascending order | All finite. The value below the `k` largest must be above 0. |
| `k` | `int` | count | the number of the largest values to use | From 1 to the number of values minus 1. |

- **Result:** `T`. The shape estimate (no unit).
- **Errors:** The call returns an error in these cases: `data` is not finite or not in ascending order, `k` is out of range, the value below the `k` largest is not above 0, the data are degenerate, or the result is not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.MomentEstimator([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 4)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
-0.92681
```

- **Method:** Uses the first two moments of the logarithms of the ratios of the `k` largest values to the value below them.

### `PickandsEstimator`

- **In plain words:** Estimates how heavy the tail is, from the gaps between a few large values of your data. It works for tails with or without a top limit.
- **Call:** `func PickandsEstimator[T Float](data []T, k int) (T, error)`. With `float32` arguments the result is `float32`. With `float64` arguments the result is `float64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | data unit | your values, in ascending order | All finite. |
| `k` | `int` | count | the rank step | From 1 to the number of values divided by 4. |

- **Result:** `T`. The shape estimate (no unit).
- **Errors:** The call returns an error in these cases: `data` is not finite or not in ascending order, `k` is out of range, a gap between ranks is not above 0, or the result is not finite. The error matches `ErrInvalidInput` (an input is not valid), `ErrNoValue` (the inputs are valid, but no finite value exists). To correct it, change the input that the table limits. Test it with `errors.Is`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the cause.
- **Example:**

```go
result, err := extreme.PickandsEstimator([]float64{2.1, 2.4, 2.9, 3.3, 3.8, 4.2, 4.9, 5.7, 6.8, 8.3, 10.1, 13.5}, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.5g\n", result)
```

```text
0.1375
```

- **Method:** Evaluates `log((a-b)/(b-c))/log(2)` for the values at ranks k, 2k and 4k from the largest.

### Measured sample forms available in Rust

| Rust function | Reason |
|---|---|
| `gev_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gpd_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gev_r_largest_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `point_process_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `mean_excess_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |

## Errors

Each function returns `(result, error)`. The error is `nil` or one of three types:

| Type | Sentinel | Text | Meaning |
|---|---|---|---|
| `*InvalidInputError` | `ErrInvalidInput` | `invalid input <Name>: <Reason>` | An input is not valid. `Name` is the first input at fault. |
| `*NoValueError` | `ErrNoValue` | `no value: <Reason>` | The inputs are valid, but no finite value exists. |
| `*NoConvergenceError` | `ErrNoConvergence` | `no convergence: <Reason>` | A search used all its steps and did not converge. |

- Use `errors.Is(err, extreme.ErrNoValue)` to test the category. It also works through a wrapped error.
- Use `errors.As` to read the fields: `Name` and `Reason` of `InvalidInputError`, and `Reason` of the other two.
- The functions return the pointer types. Declare the target as `var target *extreme.NoValueError`.
- The quick start shows both tests.

## Number types

- `Float` is the type set `~float32 | ~float64`. A call with `float32` arguments gives a `float32` result. A call with `float64` arguments gives a `float64` result. All arguments of one call have the same type.
- `Params[T]` holds a fitted curve: `Loc` and `Scale` in the data unit, and `Shape` with no unit. Building one performs no check.
- `LMoments[T]` holds `L1`, `L2` and `L3` in the data unit, and `T3 = L3 / L2` with no unit. Building one performs no check.
- Gradients are `[3]T` or `[2]T`. Information matrices and covariance matrices are `[3][3]T` or `[2][2]T`.
- Counts such as `r`, `k` and `run` are `int`.
- The API has no unit type. Data, locations, scales, thresholds and levels share the data unit. Probabilities, shapes, return periods and rates have no unit.

## Accuracy

A Go result is not bit-identical to the Rust result. The functions of Go's `math` package are not the libm functions of the Rust crate, and Go computes the `float32` ones in `float64`. So a Go result can differ from the Rust result in the last bits.

The Go tests compare each result with independent reference values from a high-precision calculation. Every result is within the tolerance of its reference row. The bounds are the same as the bounds of the Rust tests. The largest error that each row allows is a small multiple of the machine epsilon of the number type, times the scale of the value.

## Numbers with an uncertainty

Use this section only if you know how sure each input is. The plain call does not change. The call with the suffix `U` takes one `Measured` (value, `StdDev`) for each input, in the same order, and gives the same value with its `StdDev`.

```go
plain, _ := GevReturnLevel(100.0, 10.0, 2.0, 0.1)
r, _ := GevReturnLevelU(Exact(100), Measured{10, 0.5}, Measured{2, 0.1}, Measured{0.1, 0.02})
fmt.Printf("%.4f and %.4f +/- %.4f\n", plain, r.Value, r.StdDev)
```

See the [guide](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md).

- **Go:** there is no Go release today. The first Go release will use the version of the Rust crate, 0.1.2. Build from a checkout, as the section "Install" shows. The package holds all functions of this page.
- **Rust 0.1.1 (2026-12-08):** maintenance release of the crate. The functions of the crate stay the same as in 0.1.0.
- **Rust 0.1.0 (2026-12-08):** first release of the crate `ricemath-extreme`. The Go package follows its functions and its error messages.

## Help

Questions and bug reports: https://github.com/ricemath/ricemath-extreme/issues

## Technical notes

This part is for people who work on the package.

### Versions

A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. The file `go/CHANGELOG.md` lists the changes of the module.

### Mapping from Rust

A Rust function `snake_name` is the Go function in the same row, in `CamelCase`. The Rust `Error::InvalidInput`, `Error::NoValue` and `Error::NoConvergence` are `InvalidInputError`, `NoValueError` and `NoConvergenceError`. The texts are the texts of the Rust `Display`.

### Results and bits

The Go functions take the steps of the Rust code. A product that feeds a sum is written `T(x*y) + z`. The conversion makes the rounding explicit, so no architecture fuses the product into an FMA.

### Tests

The Go tests replay the fixture files of `tests/fixtures/`. The Go steps of `tools/gate.sh` are:

- `gofumpt` and `goimports` (format check)
- `go vet`
- `staticcheck`
- `golangci-lint` with `go/.golangci.yml`
- `go test -race`
- cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x

Run the tests of the examples and of the documents with `cd go && go test -race -run 'Example|Docs|Readme' -v ./...`. The test `TestReadmeExamples` runs each example block of this page and compares its output with the block under it. The test `TestDocsReadmeHoldsTheExample` keeps the first quick start program equal to `go/example_test.go`.

### cgo package

The optional package `ricemath.com/extreme/cgo` (package `extremecgo`) calls the Rust code itself through the C library of `capi/`. Use it when you need the exact Rust results. Build the static library first. Then use the package with cgo and a C compiler:

```sh
cargo build --release -p ricemath-extreme-capi
cd go && go test ./cgo/
```

It has the functions of package `extreme` for `float64` with the same names and signatures, and the `float32` forms with the suffix `F32`, for each Rust function that the C header declares. A test compares both packages on every row of the value files and checks that both give a value or both give the same error kind.

Benchmarks of one run (`go test -run '^$' -bench . ./cgo/`). CPU: Intel Xeon E5-2650 v4.

| Benchmark | ns/op |
| --- | --- |
| `BenchmarkGevFitMleGo` | 149116 |
| `BenchmarkGevFitMleCgo` | 80459 |
| `BenchmarkGevPdfGo` | 1718 |
| `BenchmarkGevPdfCgo` | 1725 |

Use `extreme` by default: it needs no C toolchain, it cross builds and it has no call cost. Use `extremecgo` for the exact Rust results, or for a long fit such as `GevFitMle`. For a short call such as a density, the two cost the same.

Further reading: the document https://github.com/ricemath/ricemath-extreme/blob/main/docs/go.md and the package documentation https://pkg.go.dev/ricemath.com/extreme.


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
