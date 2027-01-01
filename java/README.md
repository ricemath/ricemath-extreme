# ricemath-extreme for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.


The package `com.ricemath.extreme` gives Java programs access to the C library.
It needs Java 22 or later. It has no third-party dependency and uses no JNI.

## Install

Until then, build it from the source. You need the Rust toolchain and a JDK 22 or later. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-extreme-capi
mkdir -p target/java/classes
javac --release 22 -d target/java/classes java/src/main/java/com/ricemath/extreme/*.java
jar --create --file target/java/ricemath-extreme.jar -C target/java/classes .
```

Put `target/java/ricemath-extreme.jar` on your class path. Run Java with `-Dricemath.extreme.lib=<path of the copy>/target/release/libricemath_extreme_capi.so` (the property names the C library; the file is `.dylib` on macOS and `ricemath_extreme_capi.dll` on Windows).

When the package is on Maven Central, this command installs it. Add the dependency (Java 22 or later):

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-extreme</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-extreme:0.1.2'
```

The released jar includes the C shared library for Linux x86_64 and aarch64,
macOS x86_64 and aarch64, and Windows x86_64. No separate C installation is needed.
Windows aarch64 is not bundled. The loader reads `native/<os>-<arch>/<file>`,
extracts it to a private process temporary directory, and removes it at shutdown
(after unloading the library). The temporary directory must permit native library loading.

Enable native access with `--enable-native-access=ALL-UNNAMED` when running Java.
For an external library, set `-Dricemath.extreme.lib=/absolute/path/to/the/library`.
If that property is absent, the loader uses `RICEMATH_EXTREME_LIB`.
If both are absent, it tries the jar, then `java.library.path`.
A missing platform error names the platform and `ricemath.extreme.lib`.

The [Java sources](https://github.com/ricemath/ricemath-extreme/tree/main/java)
can also be built with `mvn -f java/pom.xml package`. Release builds stage the
native files under `java/target/native/` before packaging; a source-only build
needs an external library. The offline project gate builds its local jar with `jar`.

## Quick start

Save this as `Example.java`:

```java
import com.ricemath.extreme.Extreme;

/** The complete example on the Java user page. */
public final class Example {
    private Example() {}

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        double level = Extreme.gevReturnLevel(100.0, 10.0, 2.0, 0.1);
        System.out.printf(java.util.Locale.ROOT, "return level: %.6f%n", level);
        System.out.printf(java.util.Locale.ROOT, "exceedance probability: %.6f%n",
                Extreme.gevSf(level, 10.0, 2.0, 0.1));
    }
}
```

Compile and run it with the downloaded jar at `target/ricemath-extreme.jar`:

```sh
javac --release 22 -cp target/ricemath-extreme.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp target/ricemath-extreme.jar:. Example
```

On Windows, use `;` in place of `:` in the class path.

Output:

```text
return level: 21.681952
exceedance probability: 0.010000
```

## Read an error

A rejected statistical call throws `ExtremeException`, an unchecked exception.
A C status code is never a statistical method's return value.

```java
try {
    Extreme.gevMean(0.0, -1.0, 0.0);
} catch (com.ricemath.extreme.ExtremeException error) {
    System.out.println(error.kind());       // INVALID_INPUT
    System.out.println(error.detail().field()); // scale
    System.out.println(error.detail().reason()); // the reason from the C library
}
```

`kind()` is an enum: `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`position()` is the zero-based C argument position, or -1 when no argument applies.
`detail()` holds `code`, `set`, `expected`, `found`, `index`, `expectedValue`,
`foundValue`, `field` and `reason`.
`set` tells which optional numbers are present: 1 for expected, 2 for found,
4 for index, 8 for expectedValue and 16 for foundValue.
Unsigned 64-bit counts keep their bit patterns in Java `long` fields.
The message includes the kind, field, reason and all detail fields.
You can keep the exception after the call and continue to use the library.
A missing library throws `UnsatisfiedLinkError`.
A null Java array throws `NullPointerException`; a covariance array of the wrong length
or a count outside the native range throws `IllegalArgumentException`.

## Numbers, arrays and results

Each numeric method has a `double` form and a `float` overload.
Use float arguments throughout to select the float overload; a float result has float precision.
Samples are `double[]` or `float[]`. Counts (`r`, `run`, `k`) are Java `long`.
Covariance arrays have exactly nine entries, row by row in the order given below.
The library copies input arrays. It does not sort or modify them.
Do not change an array while a call copies it.
A separate confined arena holds the native arguments of each call and closes before return.
Calls from different threads can run at the same time.

Fits return `Extreme.Params` or `Extreme.ParamsF32`, records with `loc`, `scale`, `shape`.
L-moments return `Extreme.LMoments` or `Extreme.LMomentsF32`, records with `l1`, `l2`, `l3`, `t3`.
Other multi-value results are fresh arrays in the C header order.
A cluster count is a `long`.
All locations, scales, thresholds, levels and sample values use your data unit.
Shapes, probabilities, rates, indices and periods are unitless.
Periods count blocks for GEV and observations for GPD. Scale must be positive.
Shape is xi: positive means a heavy upper tail.

## Functions

The signatures below show the double form. Replace `double` with `float` for the float overload;
record names then have the suffix `F32`. The method names stay the same.

### version

```java
String version()
```

Returns the native library version as a string. Takes no inputs.

### errorKind

```java
ExtremeException.Kind errorKind(int code)
```

Takes an encoded C error code and returns its `ExtremeException.Kind` enum.

### errorKindName

```java
String errorKindName(int code)
```

Takes an encoded C error code and returns the native kind name as a string.

### sampleLMoments

```java
LMoments sampleLMoments(double[] data)
```

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

**Method:** Computes the sample L-moments from weighted sums of the sorted data.

### gevFitPwm

```java
Params gevFitPwm(double[] data)
```

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

**Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### gpdFitPwm

```java
Params gpdFitPwm(double[] data, double threshold)
```

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

**Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### gevFitMle

```java
Params gevFitMle(double[] data)
```

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

### gpdFitMle

```java
Params gpdFitMle(double[] data, double threshold)
```

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

### gevLogLikelihood

```java
double gevLogLikelihood(double[] data, double loc, double scale, double shape)
```

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

**Method:** Adds up the log density of each value.

### gpdLogLikelihood

```java
double gpdLogLikelihood(double[] data, double threshold, double scale, double shape)
```

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

**Method:** Adds up the log density of each value.

### meanExcess

```java
double meanExcess(double[] data, double threshold)
```

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

**Method:** Averages `x - threshold` over the values above the threshold.

### gevReturnLevel

```java
double gevReturnLevel(double period, double loc, double scale, double shape)
```

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

**Method:** Takes the quantile at `1 - 1 / period`.

### gpdReturnLevel

```java
double gpdReturnLevel(double period, double rate, double threshold, double scale, double shape)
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

**Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### gpdMeanExcess

```java
double gpdMeanExcess(double level, double threshold, double scale, double shape)
```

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

<!-- user-page -->

### gevReturnLevelGradient

```java
double[] gevReturnLevelGradient(double period, double loc, double scale, double shape)
```

The GEV return level gradient in unitless, unitless and data units, respectively.

Returns three components: loc, scale, shape for GEV (units: unitless, unitless, data), or rate, scale, shape for GPD (units: data, unitless, data).

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gevReturnLevelVariance

```java
double gevReturnLevelVariance(double period, double loc, double scale, double shape, double[] cov)
```

The GEV return level variance in squared data units.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

Returns a variance in squared data units.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdReturnLevelGradient

```java
double[] gpdReturnLevelGradient(double period, double rate, double threshold, double scale, double shape)
```

The GPD return level gradient in data units, unitless and data units, respectively.

Returns three components: loc, scale, shape for GEV (units: unitless, unitless, data), or rate, scale, shape for GPD (units: data, unitless, data).

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdReturnLevelVariance

```java
double gpdReturnLevelVariance(double period, double rate, double threshold, double scale, double shape, double[] cov)
```

The GPD return level variance in squared data units.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

Returns a variance in squared data units.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gevPdf

```java
double gevPdf(double x, double loc, double scale, double shape)
```

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

**Method:** Evaluates the GEV density formula.

### gevLnPdf

```java
double gevLnPdf(double x, double loc, double scale, double shape)
```

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GEV density in one step, so no precision is lost.

### gevCdf

```java
double gevCdf(double x, double loc, double scale, double shape)
```

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV cumulative formula.

### gevSf

```java
double gevSf(double x, double loc, double scale, double shape)
```

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### gevQuantile

```java
double gevQuantile(double p, double loc, double scale, double shape)
```

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

**Method:** Inverts the GEV cumulative formula.

### gpdPdf

```java
double gpdPdf(double x, double loc, double scale, double shape)
```

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD density formula.

### gpdLnPdf

```java
double gpdLnPdf(double x, double loc, double scale, double shape)
```

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GPD density in one step.

### gpdCdf

```java
double gpdCdf(double x, double loc, double scale, double shape)
```

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD cumulative formula.

### gpdSf

```java
double gpdSf(double x, double loc, double scale, double shape)
```

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD survival formula.

### gpdQuantile

```java
double gpdQuantile(double p, double loc, double scale, double shape)
```

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

**Method:** Inverts the GPD cumulative formula.

### gevMean

```java
double gevMean(double loc, double scale, double shape)
```

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### gevVariance

```java
double gevVariance(double loc, double scale, double shape)
```

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### gpdMean

```java
double gpdMean(double loc, double scale, double shape)
```

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### gpdVariance

```java
double gpdVariance(double loc, double scale, double shape)
```

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GPD variance.

### gevLMoments

```java
LMoments gevLMoments(double loc, double scale, double shape)
```

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GEV L-moments.

### gpdLMoments

```java
LMoments gpdLMoments(double loc, double scale, double shape)
```

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GPD L-moments.

### gevRLargestLogLikelihood

```java
double gevRLargestLogLikelihood(double[] data, long r, double loc, double scale, double shape)
```

The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.

`data` holds blocks of `r` maxima in descending order within each block. `r` is a positive count. Returns the log-likelihood score.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### pointProcessLogLikelihood

```java
double pointProcessLogLikelihood(double[] data, double threshold, double blocks, double loc, double scale, double shape)
```

The point process log-likelihood of exceedances in log inverse data units.

`data` holds values above `threshold`. `blocks` is a positive exposure in blocks. Returns the point-process log-likelihood score. Data may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gevScore

```java
double[] gevScore(double[] data, double loc, double scale, double shape)
```

The GEV score, 3 values in loc, scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gevObservedInformation

```java
double[] gevObservedInformation(double[] data, double loc, double scale, double shape)
```

The GEV observed information, 9 values row by row in loc, scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdScore

```java
double[] gpdScore(double[] data, double threshold, double scale, double shape)
```

The GPD score, 2 values in scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdObservedInformation

```java
double[] gpdObservedInformation(double[] data, double threshold, double scale, double shape)
```

The GPD observed information, 4 values row by row in scale, shape order.

GEV components are in loc, scale, shape order; GPD components are in scale, shape order. Information is row by row. Score units are inverse parameter units; information units are inverse products of parameter units. Samples may be in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdProfileLogLikelihood

```java
double[] gpdProfileLogLikelihood(double[] data, double threshold, double shape)
```

The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.

At fixed unitless `shape`, returns the maximizing scale in data units and the profile log-likelihood. Data are exceedances above the known threshold in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdShapeProfileInterval

```java
double[] gpdShapeProfileInterval(double[] data, double threshold, double critical)
```

The GPD shape profile interval, 2 values: lower and upper shape.

`critical` is a positive unitless likelihood-ratio cutoff. Returns lower and upper unitless shape limits. Data are exceedances above the threshold in any order.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gevLKurtosis

```java
double gevLKurtosis(double shape)
```

The gev l kurtosis result.

Takes a finite unitless shape below 1. Returns unitless L-kurtosis, the fourth L-moment divided by the second.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdLKurtosis

```java
double gpdLKurtosis(double shape)
```

The gpd l kurtosis result.

Takes a finite unitless shape below 1. Returns unitless L-kurtosis, the fourth L-moment divided by the second.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gevReturnPeriod

```java
double gevReturnPeriod(double level, double loc, double scale, double shape)
```

The gev return period result.

Returns a period in blocks for GEV or observations for GPD. GPD also takes an exceedance rate above 0 and at most 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdReturnPeriod

```java
double gpdReturnPeriod(double level, double rate, double threshold, double scale, double shape)
```

The gpd return period result.

Returns a period in blocks for GEV or observations for GPD. GPD also takes an exceedance rate above 0 and at most 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gevReturnLevelInterval

```java
double[] gevReturnLevelInterval(double period, double loc, double scale, double shape, double[] cov, double z)
```

The gev return level interval result.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

`z` is a nonnegative normal critical value. Returns lower and upper levels in data units. `period` is above 1 for GEV; for GPD, `period * rate` must be above 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### gpdReturnLevelInterval

```java
double[] gpdReturnLevelInterval(double period, double rate, double threshold, double scale, double shape, double[] cov, double z)
```

The gpd return level interval result.

`cov` is a symmetric 3 by 3 covariance matrix, row by row, in loc, scale, shape order for GEV or rate, scale, shape order for GPD.

`z` is a nonnegative normal critical value. Returns lower and upper levels in data units. `period` is above 1 for GEV; for GPD, `period * rate` must be above 1.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### runsClusterCount

```java
long runsClusterCount(double[] data, double threshold, long run)
```

The runs cluster count result.

`data` is in observation order. Values above `threshold` count as exceedances. `run`, where present, is the positive count of consecutive nonexceedances that separates clusters. Returns a cluster count or a unitless extremal index as named.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### runsExtremalIndex

```java
double runsExtremalIndex(double[] data, double threshold, long run)
```

The runs extremal index result.

`data` is in observation order. Values above `threshold` count as exceedances. `run`, where present, is the positive count of consecutive nonexceedances that separates clusters. Returns a cluster count or a unitless extremal index as named.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### intervalsExtremalIndex

```java
double intervalsExtremalIndex(double[] data, double threshold)
```

The intervals extremal index result.

`data` is in observation order. Values above `threshold` count as exceedances. `run`, where present, is the positive count of consecutive nonexceedances that separates clusters. Returns a cluster count or a unitless extremal index as named.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### hillEstimator

```java
double hillEstimator(double[] data, long k)
```

The hill estimator result.

`data` is sorted ascending and positive. `k` is the count of upper order statistics to use, positive and smaller than the sample length. Returns a unitless tail index.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### momentEstimator

```java
double momentEstimator(double[] data, long k)
```

The moment estimator result.

`data` is sorted ascending and positive. `k` is the count of upper order statistics to use, positive and smaller than the sample length. Returns a unitless tail index.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

### pickandsEstimator

```java
double pickandsEstimator(double[] data, long k)
```

The pickands estimator result.

`data` is sorted ascending and positive. `k` is the count of upper order statistics to use, positive and smaller than the sample length. Returns a unitless tail index.

All numeric inputs must be finite. The common units above apply to each input. A native rejection throws `ExtremeException`.

## Measured inputs and uncertainty

Plain calls do not change. A call with `double` or `float` arguments gives the same result as before.
This section adds a second form. It takes `Measured` inputs and returns a `Propagation`.

```java
double plain = Extreme.gevReturnLevel(100.0, 10.0, 2.0, 0.1);
Propagation measured = Extreme.gevReturnLevel(
        Measured.exact(100.0), new Measured(10.0, 0.5), new Measured(2.0, 0.1), new Measured(0.1, 0.02));
System.out.println(plain);                 // the plain value
System.out.println(measured.value());      // the same value
System.out.println(measured.stdDev());     // standard deviation of the result
```

- `Measured.exact(x)` is an input with standard deviation 0.
- `new Measured(value, stdDev)` takes the standard deviation, in the unit of the value. It is not a variance.
- The measured inputs are in the same order as the plain arguments.
- Add a square `double[][]` correlation matrix as the last argument. Row and column `i` are input `i`, in plain-argument order. Omit it for independent inputs.
- `gradient(output, input)` is the partial derivative of an output with respect to an input.
- `warnings()` lists notes. A `near_limit` note says an input is near a corner or an input limit; the value is still given.
- An `unavailable` output has no value. `isAvailable(output)` is false and `value(output)` throws `ExtremeException` with kind `NO_VALUE`.
- When the C function rejects the point, the call throws `ExtremeException` that names the reason and the input or output.

## Functions not exposed

The C names ending in `_ratio` and `_i64` are not exposed when their
plain C function exists: the forms of this language come with its own task.
These are the ratio and integer forms added for C; Java keeps its existing
`double` and `float` methods. Every other function in `ricemath_extreme.h`
has a Java method. The header coverage test checks this rule for every declaration
and rejects an unknown name even when it ends in one of these suffixes.
The current header declares no C callback function, so there is no Java callback interface.

## Release notes

### 0.1.2

- Java 22 FFM access to all double and float C functions.
- Copied records, arrays and error details.
- Calls from multiple threads.

## Technical notes

The loader accepts a packed library at `/com/ricemath/extreme/native/<os>-<arch>/<filename>`
or at `/<filename>` in the jar. The OS name is lowercase with non-alphanumeric runs
replaced by `-`; the architecture is `os.arch`. It extracts a packed library to a temporary file.
The loaded library and its function handles live for the process lifetime.
Call arenas retain no sample, result or error memory after return.


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
