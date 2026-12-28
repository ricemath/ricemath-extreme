# ricemath-extreme for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

The package `com.ricemath.extreme.kotlin` gives Kotlin programs named and default arguments, results with field names and documented functions. It is a thin layer over the Java package. It does no calculation. It makes no native call of its own.

The package runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build the package from the source folder. You need the Rust toolchain, a JDK 22 or later and `kotlinc`. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-extreme-capi
mkdir -p target/kotlin/java target/kotlin/main
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/extreme/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/main \
  kotlin/src/main/kotlin/com/ricemath/extreme/kotlin/*.kt
```

Put `target/kotlin/java`, `target/kotlin/main` and `kotlin-stdlib.jar` on the class path. Run Java with `--enable-native-access=ALL-UNNAMED -Dricemath.extreme.lib=<path of the copy>/target/release/libricemath_extreme_capi.so` (the property names the C library; the file is `.dylib` on macOS and `ricemath_extreme_capi.dll` on Windows).

## Quick start

This example is complete. It gives the 100-year return level of a GEV curve and the chance that a value is above that level.

```kotlin
import com.ricemath.extreme.kotlin.Extreme
import java.util.Locale

fun main() {
    val level = Extreme.gevReturnLevel(period = 100.0, loc = 10.0, scale = 2.0, shape = 0.1)
    println(String.format(Locale.ROOT, "return level: %.6f", level))
    val chance = Extreme.gevSf(x = level, loc = 10.0, scale = 2.0, shape = 0.1)
    println(String.format(Locale.ROOT, "exceedance probability: %.6f", chance))
}
```

Its output is:

```text
return level: 21.681952
exceedance probability: 0.010000
```

## Read an error

A rejected call throws `ExtremeException`. It is an unchecked exception.

```kotlin
try {
    Extreme.gevMean(loc = 0.0, scale = -1.0, shape = 0.0)
} catch (error: ExtremeException) {
    println(error.kind())                // INVALID_INPUT
    println(error.detail().field())      // scale
    println(error.detail().reason())     // the reason from the C library
}
```

`kind()` is `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`position()` is the zero-based C argument position, or -1 when no argument applies.
`detail()` holds `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
You can keep the exception after the call and continue to use the library.

## Numbers, arrays and results

Each numeric function has a `Double` form and a `Float` form. Use `Float` arguments to select the `Float` form. Samples are `DoubleArray` or `FloatArray`. Counts are `Long`.
Arguments `loc`, `scale` and `shape` have the default values 0, 1 and 0. Use names for the other arguments: `Extreme.gevPdf(x = 1.0, scale = 2.0)`.
Fits return `Params` or `ParamsF32` with the fields `loc`, `scale` and `shape`.
L-moments return `LMoments` or `LMomentsF32` with the fields `l1`, `l2`, `l3` and `t3`.
All locations, scales, thresholds, levels and sample values use your data unit. Shapes, probabilities, rates, indices and periods have no unit.

## Results with a standard deviation

Give each input as `Measured(value, stdDev)`. The `stdDev` is a standard deviation in the unit of the value. It is not a variance. `Measured.exact(x)` has a standard deviation of 0.
The call returns a `Propagation`. Read it like this:

```kotlin
val result = Extreme.gevReturnLevel(
    Measured.exact(100.0), Measured(10.0, 0.5), Measured(2.0, 0.1), Measured(0.1, 0.02))
println(result.value())      // the value
println(result.stdDev())     // its standard deviation
println(result.warnings())   // the notes
```

- `gradient(output, input)` is the partial derivative of an output with respect to an input.
- A `near_limit` note says that an input is near a corner or a limit. The value is still given.
- An `unavailable` output has no value. `isAvailable(output)` is false, and `value(output)` throws `ExtremeException` with kind `NO_VALUE`.
- Add a square correlation matrix (`Array<DoubleArray>`) as the last argument, or leave it out for independent inputs.

## Functions

<!-- functions:begin (written by tools/gen_kotlin.py) -->

The table has one line for each function. A line lists the inputs with their units
and the result with its unit. The `Float` form takes `Float` and `FloatArray` and
returns a float result. The `Measured` form takes a `Measured` for each input and
returns a `Propagation`.
The `Propagate` form takes the values and the standard deviations as arrays.

| Function | Inputs (unit) | Result (unit) | Forms |
| --- | --- | --- | --- |
| `version` | none | semantic version | Double |
| `errorKind` | code (see the section) | error kind | Double |
| `errorKindName` | code (see the section) | static name copied into Java | Double |
| `sampleLMoments` | data (data unit) | The four L-moment fields | Double, Float |
| `gevFitPwm` | data (data unit) | The fitted `loc`, `scale` and `shape` | Double, Float |
| `gpdFitPwm` | data (data unit), threshold (data unit) | The fitted `loc` (equal to the threshold), `scale` and `shape` | Double, Float |
| `gevFitMle` | data (data unit) | The fitted `loc`, `scale` and `shape` | Double, Float |
| `gpdFitMle` | data (data unit), threshold (data unit) | The fitted `loc` (equal to the threshold), `scale` and `shape` | Double, Float |
| `gevLogLikelihood` | data (data unit), loc (data unit), scale (data unit), shape (no unit) | The score (no unit) | Double, Float |
| `gpdLogLikelihood` | data (data unit), threshold (data unit), scale (data unit), shape (no unit) | The score (no unit) | Double, Float |
| `meanExcess` | data (data unit), threshold (data unit) | The average excess (data unit) | Double, Float |
| `gevReturnLevel` | period (number of blocks, such as years), loc (data unit), scale (data unit), shape (no unit) | The return level (data unit) | Double, Float, Measured, Propagate |
| `gpdReturnLevel` | period (number of observations), rate (no unit), threshold (data unit), scale (data unit), shape (no unit) | The return level (data unit) | Double, Float, Measured, Propagate |
| `gpdMeanExcess` | level (data unit), threshold (data unit), scale (data unit), shape (no unit) | The average excess (data unit) | Double, Float, Measured, Propagate |
| `gevReturnLevelGradient` | period (no unit), loc (data unit), scale (data unit), shape (no unit) | copied result components in C header order | Double, Float, Measured, Propagate |
| `gevReturnLevelVariance` | period (no unit), loc (data unit), scale (data unit), shape (no unit), cov (see the section) | the computed value | Double, Float |
| `gpdReturnLevelGradient` | period (no unit), rate (no unit), threshold (data unit), scale (data unit), shape (no unit) | copied result components in C header order | Double, Float, Measured, Propagate |
| `gpdReturnLevelVariance` | period (no unit), rate (no unit), threshold (data unit), scale (data unit), shape (no unit), cov (see the section) | the computed value | Double, Float |
| `gevPdf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | The density, in 1 / (data unit) | Double, Float, Measured, Propagate |
| `gevLnPdf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | The log of the density (no unit) | Double, Float, Measured, Propagate |
| `gevCdf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | A probability from 0 to 1 | Double, Float, Measured, Propagate |
| `gevSf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | A probability from 0 to 1 | Double, Float, Measured, Propagate |
| `gevQuantile` | p (no unit), loc (data unit), scale (data unit), shape (no unit) | The value (data unit) that a block maximum stays below with probability `p` | Double, Float, Measured, Propagate |
| `gpdPdf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | The density, in 1 / (data unit) | Double, Float, Measured, Propagate |
| `gpdLnPdf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | The log of the density (no unit) | Double, Float, Measured, Propagate |
| `gpdCdf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | A probability from 0 to 1 | Double, Float, Measured, Propagate |
| `gpdSf` | x (data unit), loc (data unit), scale (data unit), shape (no unit) | A probability from 0 to 1 | Double, Float, Measured, Propagate |
| `gpdQuantile` | p (no unit), loc (data unit), scale (data unit), shape (no unit) | The value (data unit) that an excess stays below with probability `p` | Double, Float, Measured, Propagate |
| `gevMean` | loc (data unit), scale (data unit), shape (no unit) | The mean (data unit) | Double, Float, Measured, Propagate |
| `gevVariance` | loc (data unit), scale (data unit), shape (no unit) | The variance (data unit squared) | Double, Float, Measured, Propagate |
| `gpdMean` | loc (data unit), scale (data unit), shape (no unit) | The mean (data unit) | Double, Float, Measured, Propagate |
| `gpdVariance` | loc (data unit), scale (data unit), shape (no unit) | The variance (data unit squared) | Double, Float, Measured, Propagate |
| `gevLMoments` | loc (data unit), scale (data unit), shape (no unit) | The four L-moment fields, in data units except `t3` | Double, Float, Measured, Propagate |
| `gpdLMoments` | loc (data unit), scale (data unit), shape (no unit) | The four L-moment fields, in data units except `t3` | Double, Float, Measured, Propagate |
| `gevRLargestLogLikelihood` | data (data unit), r (no unit), loc (data unit), scale (data unit), shape (no unit) | the computed value | Double, Float |
| `pointProcessLogLikelihood` | data (data unit), threshold (data unit), blocks (see the section), loc (data unit), scale (data unit), shape (no unit) | the computed value | Double, Float |
| `gevScore` | data (data unit), loc (data unit), scale (data unit), shape (no unit) | copied result components in C header order | Double, Float |
| `gevObservedInformation` | data (data unit), loc (data unit), scale (data unit), shape (no unit) | copied result components in C header order | Double, Float |
| `gpdScore` | data (data unit), threshold (data unit), scale (data unit), shape (no unit) | copied result components in C header order | Double, Float |
| `gpdObservedInformation` | data (data unit), threshold (data unit), scale (data unit), shape (no unit) | copied result components in C header order | Double, Float |
| `gpdProfileLogLikelihood` | data (data unit), threshold (data unit), shape (no unit) | copied result components in C header order | Double, Float |
| `gpdShapeProfileInterval` | data (data unit), threshold (data unit), critical (no unit) | copied result components in C header order | Double, Float |
| `gevLKurtosis` | shape (no unit) | the computed value | Double, Float, Measured, Propagate |
| `gpdLKurtosis` | shape (no unit) | the computed value | Double, Float, Measured, Propagate |
| `gevReturnPeriod` | level (data unit), loc (data unit), scale (data unit), shape (no unit) | the computed value | Double, Float, Measured, Propagate |
| `gpdReturnPeriod` | level (data unit), rate (no unit), threshold (data unit), scale (data unit), shape (no unit) | the computed value | Double, Float, Measured, Propagate |
| `gevReturnLevelInterval` | period (no unit), loc (data unit), scale (data unit), shape (no unit), cov (see the section), z (no unit) | copied result components in C header order | Double, Float |
| `gpdReturnLevelInterval` | period (no unit), rate (no unit), threshold (data unit), scale (data unit), shape (no unit), cov (see the section), z (no unit) | copied result components in C header order | Double, Float |
| `runsClusterCount` | data (data unit), threshold (data unit), run (no unit) | the computed value | Double, Float |
| `runsExtremalIndex` | data (data unit), threshold (data unit), run (no unit) | the computed value | Double, Float |
| `intervalsExtremalIndex` | data (data unit), threshold (data unit) | the computed value | Double, Float |
| `hillEstimator` | data (data unit), k (no unit) | the computed value | Double, Float |
| `momentEstimator` | data (data unit), k (no unit) | the computed value | Double, Float |
| `pickandsEstimator` | data (data unit), k (no unit) | the computed value | Double, Float |

### version

```kotlin
fun version(): String
```

**In plain words:** Return the native library version.

### errorKind

```kotlin
fun errorKind(code: Int): ErrorKind
```

**In plain words:** Decode a C error code. Normal statistical calls throw instead of returning a status.

### errorKindName

```kotlin
fun errorKindName(code: Int): String
```

**In plain words:** Return the native name of a C error kind.

### sampleLMoments

```kotlin
fun sampleLMoments(data: DoubleArray): LMoments
```

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

### gevFitPwm

```kotlin
fun gevFitPwm(data: DoubleArray): Params
```

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

### gpdFitPwm

```kotlin
fun gpdFitPwm(data: DoubleArray, threshold: Double): Params
```

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

### gevFitMle

```kotlin
fun gevFitMle(data: DoubleArray): Params
```

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

### gpdFitMle

```kotlin
fun gpdFitMle(data: DoubleArray, threshold: Double): Params
```

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

### gevLogLikelihood

```kotlin
fun gevLogLikelihood(data: DoubleArray, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
```

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

### gpdLogLikelihood

```kotlin
fun gpdLogLikelihood(data: DoubleArray, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double
```

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

### meanExcess

```kotlin
fun meanExcess(data: DoubleArray, threshold: Double): Double
```

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

### gevReturnLevel

```kotlin
fun gevReturnLevel(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevReturnLevel(period: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

### gpdReturnLevel

```kotlin
fun gpdReturnLevel(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdReturnLevel(period: Measured, rate: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**Inputs:**
- `period` (number of observations): finite, above 0.
- `rate` (no unit): the share of observations above the threshold. Finite, above 0, at most 1.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold.

### gpdMeanExcess

```kotlin
fun gpdMeanExcess(level: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdMeanExcess(level: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**Inputs:**
- `level` (data unit): finite, at least the threshold.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The average excess (data unit).

**It fails when:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`.

### gevReturnLevelGradient

```kotlin
fun gevReturnLevelGradient(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): DoubleArray
fun gevReturnLevelGradient(period: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** The GEV return level gradient in unitless, unitless and data units, respectively.

### gevReturnLevelVariance

```kotlin
fun gevReturnLevelVariance(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray): Double
```

**In plain words:** The GEV return level variance in squared data units.

### gpdReturnLevelGradient

```kotlin
fun gpdReturnLevelGradient(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): DoubleArray
fun gpdReturnLevelGradient(period: Measured, rate: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** The GPD return level gradient in data units, unitless and data units, respectively.

### gpdReturnLevelVariance

```kotlin
fun gpdReturnLevelVariance(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray): Double
```

**In plain words:** The GPD return level variance in squared data units.

### gevPdf

```kotlin
fun gevPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

### gevLnPdf

```kotlin
fun gevLnPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevLnPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### gevCdf

```kotlin
fun gevCdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevCdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gevSf

```kotlin
fun gevSf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevSf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gevQuantile

```kotlin
fun gevQuantile(p: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevQuantile(p: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

### gpdPdf

```kotlin
fun gpdPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gpdLnPdf

```kotlin
fun gpdLnPdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdLnPdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### gpdCdf

```kotlin
fun gpdCdf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdCdf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gpdSf

```kotlin
fun gpdSf(x: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdSf(x: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gpdQuantile

```kotlin
fun gpdQuantile(p: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdQuantile(p: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

### gevMean

```kotlin
fun gevMean(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevMean(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### gevVariance

```kotlin
fun gevVariance(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevVariance(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### gpdMean

```kotlin
fun gpdMean(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdMean(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### gpdVariance

```kotlin
fun gpdVariance(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdVariance(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### gevLMoments

```kotlin
fun gevLMoments(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): LMoments
fun gevLMoments(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### gpdLMoments

```kotlin
fun gpdLMoments(loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): LMoments
fun gpdLMoments(loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### gevRLargestLogLikelihood

```kotlin
fun gevRLargestLogLikelihood(data: DoubleArray, r: Long, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
```

**In plain words:** The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.

### pointProcessLogLikelihood

```kotlin
fun pointProcessLogLikelihood(data: DoubleArray, threshold: Double, blocks: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
```

**In plain words:** The point process log-likelihood of exceedances in log inverse data units.

### gevScore

```kotlin
fun gevScore(data: DoubleArray, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): DoubleArray
```

**In plain words:** The GEV score, 3 values in loc, scale, shape order.

### gevObservedInformation

```kotlin
fun gevObservedInformation(data: DoubleArray, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): DoubleArray
```

**In plain words:** The GEV observed information, 9 values row by row in loc, scale, shape order.

### gpdScore

```kotlin
fun gpdScore(data: DoubleArray, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): DoubleArray
```

**In plain words:** The GPD score, 2 values in scale, shape order.

### gpdObservedInformation

```kotlin
fun gpdObservedInformation(data: DoubleArray, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): DoubleArray
```

**In plain words:** The GPD observed information, 4 values row by row in scale, shape order.

### gpdProfileLogLikelihood

```kotlin
fun gpdProfileLogLikelihood(data: DoubleArray, threshold: Double, shape: Double = 0.0): DoubleArray
```

**In plain words:** The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.

### gpdShapeProfileInterval

```kotlin
fun gpdShapeProfileInterval(data: DoubleArray, threshold: Double, critical: Double): DoubleArray
```

**In plain words:** The GPD shape profile interval, 2 values: lower and upper shape.

### gevLKurtosis

```kotlin
fun gevLKurtosis(shape: Double = 0.0): Double
fun gevLKurtosis(shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** The gev l kurtosis result.

### gpdLKurtosis

```kotlin
fun gpdLKurtosis(shape: Double = 0.0): Double
fun gpdLKurtosis(shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** The gpd l kurtosis result.

### gevReturnPeriod

```kotlin
fun gevReturnPeriod(level: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0): Double
fun gevReturnPeriod(level: Measured, loc: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** The gev return period result.

### gpdReturnPeriod

```kotlin
fun gpdReturnPeriod(level: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0): Double
fun gpdReturnPeriod(level: Measured, rate: Measured, threshold: Measured, scale: Measured, shape: Measured, correlation: Array<DoubleArray>? = null): Propagation
```

**In plain words:** The gpd return period result.

### gevReturnLevelInterval

```kotlin
fun gevReturnLevelInterval(period: Double, loc: Double = 0.0, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray, z: Double): DoubleArray
```

**In plain words:** The gev return level interval result.

### gpdReturnLevelInterval

```kotlin
fun gpdReturnLevelInterval(period: Double, rate: Double, threshold: Double, scale: Double = 1.0, shape: Double = 0.0, cov: DoubleArray, z: Double): DoubleArray
```

**In plain words:** The gpd return level interval result.

### runsClusterCount

```kotlin
fun runsClusterCount(data: DoubleArray, threshold: Double, run: Long): Long
```

**In plain words:** The runs cluster count result.

### runsExtremalIndex

```kotlin
fun runsExtremalIndex(data: DoubleArray, threshold: Double, run: Long): Double
```

**In plain words:** The runs extremal index result.

### intervalsExtremalIndex

```kotlin
fun intervalsExtremalIndex(data: DoubleArray, threshold: Double): Double
```

**In plain words:** The intervals extremal index result.

### hillEstimator

```kotlin
fun hillEstimator(data: DoubleArray, k: Long): Double
```

**In plain words:** The hill estimator result.

### momentEstimator

```kotlin
fun momentEstimator(data: DoubleArray, k: Long): Double
```

**In plain words:** The moment estimator result.

### pickandsEstimator

```kotlin
fun pickandsEstimator(data: DoubleArray, k: Long): Double
```

**In plain words:** The pickands estimator result.

A C function that the Java package does not have is a line in
`kotlin/not-in-this-package.tsv` with the reason.

The `Measured` calls and the `Propagate` calls that the C library names with the endings
`_u` and `_propagate` are the `Measured` forms and the `Propagate` forms above.

Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gev_return_level_gradient_propagate gev_return_level_gradient_u gpd_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u

<!-- functions:end -->

## Release notes

### 0.1.2

- The first Kotlin package over the Java package.
- Named and default arguments, results with field names and documented functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
