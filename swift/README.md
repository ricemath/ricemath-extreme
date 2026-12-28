# ricemath-extreme for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

The package `RiceMathExtreme` gives Swift programs access to the C library.
It is for Swift 6 on Linux. It has no dependency except the C library of this project.
The parts for iPhone and Mac are not in this release.

## Install

You need the Rust toolchain and Swift 6. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-extreme-capi
```

This makes `target/release/libricemath_extreme_capi.so`. In the `Package.swift` of your program, use a path dependency on the `swift/` folder of the copy:

```swift
dependencies: [
    .package(path: "../ricemath-extreme/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathExtreme", package: "swift"),
    ]),
]
```

When you build your program, tell the linker where the C library is:

```sh
swift build -Xlinker -L../ricemath-extreme/target/release -Xlinker -rpath -Xlinker $PWD/../ricemath-extreme/target/release
```

The package is not in a Swift package index. Use the path dependency.

## Quick start

This program is `Sources/RiceMathExtremeExample/main.swift` of the package:

```swift
import Foundation
import RiceMathExtreme

do {
    let level = try gevReturnLevel(period: 100.0, loc: 10.0, scale: 2.0, shape: 0.1)
    print(String(format: "return level: %.6f", level))
    let probability = try gevSf(x: level, loc: 10.0, scale: 2.0, shape: 0.1)
    print(String(format: "exceedance probability: %.6f", probability))
} catch {
    print("error: \(error)")
}
```

Run it in the copy of the repository:

```sh
swift run --package-path swift RiceMathExtremeExample -Xlinker -L$PWD/target/release -Xlinker -rpath -Xlinker $PWD/target/release
```

Output:

```text
return level: 21.681952
exceedance probability: 0.010000
```

## Read an error

A rejected call throws `ExtremeError`. A status code is never a return value.

```swift
do {
    _ = try gevMean(loc: 0.0, scale: -1.0, shape: 0.0)
} catch let error as ExtremeError {
    print(error.kind)     // invalidInput
    print(error.field)    // scale
    print(error.reason)   // the reason from the C library
}
```

`kind` is the enum `ErrorKind`: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError` or `invalidStdDev`.
`position` is the zero-based C argument position, or `nil` when no argument applies.
`field` and `reason` come from the C library. `expected`, `found`, `index`, `expectedValue` and `foundValue` are `nil` unless the library gives them.
An array with a wrong length (a covariance array that does not have nine values) or a negative count throws `ArgumentError` before the C call.
You can keep an error and continue to use the library. Calls from different threads can run at the same time.

## Numbers, arrays and results

Each function has a `Double` form and a `Float` overload. Use `Float` values everywhere to select the `Float` form.
Samples are `[Double]` or `[Float]`. Counts (`r`, `run`, `k`) are `Int`. Covariance arrays have exactly nine values, row by row, in the order that the function names.
The library does not sort or change your arrays.
Fits return `Params` (`loc`, `scale`, `shape`). L-moments return `LMoments` (`l1`, `l2`, `l3`, `t3`). Other results with many values are arrays in the order of the C header.
All locations, scales, thresholds, levels and sample values use your data unit. Shapes, probabilities, rates, indices and periods have no unit.
Shape is xi: a positive shape means a heavy upper tail.

## Results with a standard deviation

A function with `Measured` inputs returns a `MeasuredResult` with `value`, `stdDev` and `note`.
Make an input with `Measured(10.0, stdDev: 0.5)`. A standard deviation must be finite and not negative; if not, the call throws `ErrorKind.invalidStdDev`.
The `note` is `nil` when there is nothing to report. Read it before you use the value: a note of kind `nearLimit` says that the result is near a limit of the method, and a note of kind `unavailable` says that `value` and `stdDev` are NaN.

```swift
let mean = try gevMean(
    loc: Measured(10.0, stdDev: 0.5), scale: Measured(2.0, stdDev: 0.1), shape: Measured(0.1, stdDev: 0.02))
if let note = mean.note { print(note.text) }
print(mean.value, mean.stdDev)
```

A function that ends in `Propagate` takes `values`, `stdDevs` and an optional `correlation` matrix (row by row). It returns `Propagation` with `results` and a `gradient`: one row for each result, one column for each input.

## Functions

The table has one line for each function. The `Float` and `Measured` forms share the line of the function.

<!-- function-table:begin -->
| Function | Inputs and their units | Result and its unit |
| --- | --- | --- |
| `sampleLMoments` (`Float` form) | `data` (data unit) | data unit and unitless L-skewness |
| `gevFitPwm` (`Float` form) | `data` (data unit) | data unit and unitless shape |
| `gpdFitPwm` (`Float` form) | `data` (data unit), `threshold` (data unit) | data unit and unitless shape |
| `gevFitMle` (`Float` form) | `data` (data unit) | data unit and unitless shape |
| `gpdFitMle` (`Float` form) | `data` (data unit), `threshold` (data unit) | data unit and unitless shape |
| `gevLogLikelihood` (`Float` form) | `data` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | log inverse data unit |
| `gpdLogLikelihood` (`Float` form) | `data` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | log inverse data unit |
| `meanExcess` (`Float` form) | `data` (data unit), `threshold` (data unit) | data unit |
| `gevReturnLevel` (`Float` and `Measured` forms) | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | data unit |
| `gpdReturnLevel` (`Float` and `Measured` forms) | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | data unit |
| `gpdMeanExcess` (`Float` and `Measured` forms) | `level` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | data unit |
| `gevReturnLevelGradient` (`Float` and `Measured` forms) | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | unitless, unitless and data unit, respectively |
| `gevReturnLevelVariance` (`Float` form) | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance) | squared data unit |
| `gpdReturnLevelGradient` (`Float` and `Measured` forms) | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | data unit, unitless and data unit, respectively |
| `gpdReturnLevelVariance` (`Float` form) | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance) | squared data unit |
| `gevPdf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | inverse data unit |
| `gevLnPdf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | log inverse data unit |
| `gevCdf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | unitless probability |
| `gevSf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | unitless probability |
| `gevQuantile` (`Float` and `Measured` forms) | `p` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | data unit |
| `gpdPdf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | inverse data unit |
| `gpdLnPdf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | log inverse data unit |
| `gpdCdf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | unitless probability |
| `gpdSf` (`Float` and `Measured` forms) | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | unitless probability |
| `gpdQuantile` (`Float` and `Measured` forms) | `p` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | data unit |
| `gevMean` (`Float` and `Measured` forms) | `loc` (data unit), `scale` (data unit), `shape` (no unit) | data unit |
| `gevVariance` (`Float` and `Measured` forms) | `loc` (data unit), `scale` (data unit), `shape` (no unit) | squared data unit |
| `gpdMean` (`Float` and `Measured` forms) | `loc` (data unit), `scale` (data unit), `shape` (no unit) | data unit |
| `gpdVariance` (`Float` and `Measured` forms) | `loc` (data unit), `scale` (data unit), `shape` (no unit) | squared data unit |
| `gevLMoments` (`Float` and `Measured` forms) | `loc` (data unit), `scale` (data unit), `shape` (no unit) | data unit and unitless L-skewness |
| `gpdLMoments` (`Float` and `Measured` forms) | `loc` (data unit), `scale` (data unit), `shape` (no unit) | data unit and unitless L-skewness |
| `gevRLargestLogLikelihood` (`Float` form) | `data` (data unit), `r` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | log inverse data unit; data holds blocks of r values |
| `pointProcessLogLikelihood` (`Float` form) | `data` (data unit), `threshold` (data unit), `blocks` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | log inverse data unit |
| `gevScore` (`Float` form) | `data` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | loc, scale, shape order |
| `gevObservedInformation` (`Float` form) | `data` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | loc, scale, shape order |
| `gpdScore` (`Float` form) | `data` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | scale, shape order |
| `gpdObservedInformation` (`Float` form) | `data` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | scale, shape order |
| `gpdProfileLogLikelihood` (`Float` form) | `data` (data unit), `threshold` (data unit), `shape` (no unit) | no unit |
| `gpdShapeProfileInterval` (`Float` form) | `data` (data unit), `threshold` (data unit), `critical` (no unit) | no unit |
| `gevLKurtosis` (`Float` and `Measured` forms) | `shape` (no unit) | no unit |
| `gpdLKurtosis` (`Float` and `Measured` forms) | `shape` (no unit) | no unit |
| `gevReturnPeriod` (`Float` and `Measured` forms) | `level` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | no unit |
| `gpdReturnPeriod` (`Float` and `Measured` forms) | `level` (data unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | no unit |
| `gevReturnLevelInterval` (`Float` form) | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance), `z` (no unit) | data unit |
| `gpdReturnLevelInterval` (`Float` form) | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance), `z` (no unit) | data unit |
| `runsClusterCount` (`Float` form) | `data` (data unit), `threshold` (data unit), `run` (no unit) | no unit |
| `runsExtremalIndex` (`Float` form) | `data` (data unit), `threshold` (data unit), `run` (no unit) | no unit |
| `intervalsExtremalIndex` (`Float` form) | `data` (data unit), `threshold` (data unit) | no unit |
| `hillEstimator` (`Float` form) | `data` (data unit), `k` (no unit) | no unit |
| `momentEstimator` (`Float` form) | `data` (data unit), `k` (no unit) | no unit |
| `pickandsEstimator` (`Float` form) | `data` (data unit), `k` (no unit) | no unit |
<!-- function-table:end -->

The signatures below show the `Double` form.

<!-- function-sections:begin -->
### sampleLMoments

```swift
func sampleLMoments(_ data: [Double]) throws -> LMoments<Double>
```

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

### gevFitPwm

```swift
func gevFitPwm(_ data: [Double]) throws -> Params<Double>
```

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

### gpdFitPwm

```swift
func gpdFitPwm(_ data: [Double], threshold: Double) throws -> Params<Double>
```

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

### gevFitMle

```swift
func gevFitMle(_ data: [Double]) throws -> Params<Double>
```

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

### gpdFitMle

```swift
func gpdFitMle(_ data: [Double], threshold: Double) throws -> Params<Double>
```

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

### gevLogLikelihood

```swift
func gevLogLikelihood(_ data: [Double], loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

### gpdLogLikelihood

```swift
func gpdLogLikelihood(_ data: [Double], threshold: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

### meanExcess

```swift
func meanExcess(_ data: [Double], threshold: Double) throws -> Double
```

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

### gevReturnLevel

```swift
func gevReturnLevel(period: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

### gpdReturnLevel

```swift
func gpdReturnLevel(period: Double, rate: Double, threshold: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

### gpdMeanExcess

```swift
func gpdMeanExcess(level: Double, threshold: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

### gevReturnLevelGradient

```swift
func gevReturnLevelGradient(period: Double, loc: Double, scale: Double, shape: Double) throws -> [Double]
```

**In plain words:** The GEV return level gradient in unitless, unitless and data units, respectively.

### gevReturnLevelVariance

```swift
func gevReturnLevelVariance(period: Double, loc: Double, scale: Double, shape: Double, cov: [Double]) throws -> Double
```

**In plain words:** The GEV return level variance in squared data units.

### gpdReturnLevelGradient

```swift
func gpdReturnLevelGradient(period: Double, rate: Double, threshold: Double, scale: Double, shape: Double) throws -> [Double]
```

**In plain words:** The GPD return level gradient in data units, unitless and data units, respectively.

### gpdReturnLevelVariance

```swift
func gpdReturnLevelVariance(period: Double, rate: Double, threshold: Double, scale: Double, shape: Double, cov: [Double]) throws -> Double
```

**In plain words:** The GPD return level variance in squared data units.

### gevPdf

```swift
func gevPdf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

### gevLnPdf

```swift
func gevLnPdf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

### gevCdf

```swift
func gevCdf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

### gevSf

```swift
func gevSf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

### gevQuantile

```swift
func gevQuantile(p: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

### gpdPdf

```swift
func gpdPdf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

### gpdLnPdf

```swift
func gpdLnPdf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

### gpdCdf

```swift
func gpdCdf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

### gpdSf

```swift
func gpdSf(x: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

### gpdQuantile

```swift
func gpdQuantile(p: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

### gevMean

```swift
func gevMean(loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

### gevVariance

```swift
func gevVariance(loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

### gpdMean

```swift
func gpdMean(loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

### gpdVariance

```swift
func gpdVariance(loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

### gevLMoments

```swift
func gevLMoments(loc: Double, scale: Double, shape: Double) throws -> LMoments<Double>
```

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

### gpdLMoments

```swift
func gpdLMoments(loc: Double, scale: Double, shape: Double) throws -> LMoments<Double>
```

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

### gevRLargestLogLikelihood

```swift
func gevRLargestLogLikelihood(_ data: [Double], r: Int, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.

### pointProcessLogLikelihood

```swift
func pointProcessLogLikelihood(_ data: [Double], threshold: Double, blocks: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** The point process log-likelihood of exceedances in log inverse data units.

### gevScore

```swift
func gevScore(_ data: [Double], loc: Double, scale: Double, shape: Double) throws -> [Double]
```

**In plain words:** The GEV score, 3 values in loc, scale, shape order.

### gevObservedInformation

```swift
func gevObservedInformation(_ data: [Double], loc: Double, scale: Double, shape: Double) throws -> [Double]
```

**In plain words:** The GEV observed information, 9 values row by row in loc, scale, shape order.

### gpdScore

```swift
func gpdScore(_ data: [Double], threshold: Double, scale: Double, shape: Double) throws -> [Double]
```

**In plain words:** The GPD score, 2 values in scale, shape order.

### gpdObservedInformation

```swift
func gpdObservedInformation(_ data: [Double], threshold: Double, scale: Double, shape: Double) throws -> [Double]
```

**In plain words:** The GPD observed information, 4 values row by row in scale, shape order.

### gpdProfileLogLikelihood

```swift
func gpdProfileLogLikelihood(_ data: [Double], threshold: Double, shape: Double) throws -> [Double]
```

**In plain words:** The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.

### gpdShapeProfileInterval

```swift
func gpdShapeProfileInterval(_ data: [Double], threshold: Double, critical: Double) throws -> [Double]
```

**In plain words:** The GPD shape profile interval, 2 values: lower and upper shape.

### gevLKurtosis

```swift
func gevLKurtosis(shape: Double) throws -> Double
```

**In plain words:** The gev l kurtosis result.

### gpdLKurtosis

```swift
func gpdLKurtosis(shape: Double) throws -> Double
```

**In plain words:** The gpd l kurtosis result.

### gevReturnPeriod

```swift
func gevReturnPeriod(level: Double, loc: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** The gev return period result.

### gpdReturnPeriod

```swift
func gpdReturnPeriod(level: Double, rate: Double, threshold: Double, scale: Double, shape: Double) throws -> Double
```

**In plain words:** The gpd return period result.

### gevReturnLevelInterval

```swift
func gevReturnLevelInterval(period: Double, loc: Double, scale: Double, shape: Double, cov: [Double], z: Double) throws -> [Double]
```

**In plain words:** The gev return level interval result.

### gpdReturnLevelInterval

```swift
func gpdReturnLevelInterval(period: Double, rate: Double, threshold: Double, scale: Double, shape: Double, cov: [Double], z: Double) throws -> [Double]
```

**In plain words:** The gpd return level interval result.

### runsClusterCount

```swift
func runsClusterCount(_ data: [Double], threshold: Double, run: Int) throws -> Int
```

**In plain words:** The runs cluster count result.

### runsExtremalIndex

```swift
func runsExtremalIndex(_ data: [Double], threshold: Double, run: Int) throws -> Double
```

**In plain words:** The runs extremal index result.

### intervalsExtremalIndex

```swift
func intervalsExtremalIndex(_ data: [Double], threshold: Double) throws -> Double
```

**In plain words:** The intervals extremal index result.

### hillEstimator

```swift
func hillEstimator(_ data: [Double], k: Int) throws -> Double
```

**In plain words:** The hill estimator result.

### momentEstimator

```swift
func momentEstimator(_ data: [Double], k: Int) throws -> Double
```

**In plain words:** The moment estimator result.

### pickandsEstimator

```swift
func pickandsEstimator(_ data: [Double], k: Int) throws -> Double
```

**In plain words:** The pickands estimator result.

### gevPdfU

```swift
func gevPdf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_pdf](#gev_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevPdfPropagate

```swift
func gevPdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_pdf_u](#gev_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevLnPdfU

```swift
func gevLnPdf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_ln_pdf](#gev_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevLnPdfPropagate

```swift
func gevLnPdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_ln_pdf_u](#gev_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevCdfU

```swift
func gevCdf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_cdf](#gev_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevCdfPropagate

```swift
func gevCdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_cdf_u](#gev_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevSfU

```swift
func gevSf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_sf](#gev_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevSfPropagate

```swift
func gevSfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_sf_u](#gev_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevQuantileU

```swift
func gevQuantile(p: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_quantile](#gev_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevQuantilePropagate

```swift
func gevQuantilePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_quantile_u](#gev_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdPdfU

```swift
func gpdPdf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_pdf](#gpd_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdPdfPropagate

```swift
func gpdPdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_pdf_u](#gpd_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdLnPdfU

```swift
func gpdLnPdf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_ln_pdf](#gpd_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdLnPdfPropagate

```swift
func gpdLnPdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_ln_pdf_u](#gpd_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdCdfU

```swift
func gpdCdf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_cdf](#gpd_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdCdfPropagate

```swift
func gpdCdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_cdf_u](#gpd_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdSfU

```swift
func gpdSf(x: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_sf](#gpd_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdSfPropagate

```swift
func gpdSfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_sf_u](#gpd_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdQuantileU

```swift
func gpdQuantile(p: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_quantile](#gpd_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdQuantilePropagate

```swift
func gpdQuantilePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_quantile_u](#gpd_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevMeanU

```swift
func gevMean(loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_mean](#gev_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevMeanPropagate

```swift
func gevMeanPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_mean_u](#gev_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevVarianceU

```swift
func gevVariance(loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_variance](#gev_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevVariancePropagate

```swift
func gevVariancePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_variance_u](#gev_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdMeanU

```swift
func gpdMean(loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_mean](#gpd_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdMeanPropagate

```swift
func gpdMeanPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_mean_u](#gpd_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdVarianceU

```swift
func gpdVariance(loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_variance](#gpd_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdVariancePropagate

```swift
func gpdVariancePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_variance_u](#gpd_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevLKurtosisU

```swift
func gevLKurtosis(shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_l_kurtosis](#gev_l_kurtosis), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevLKurtosisPropagate

```swift
func gevLKurtosisPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_l_kurtosis_u](#gev_l_kurtosis_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdLKurtosisU

```swift
func gpdLKurtosis(shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_l_kurtosis](#gpd_l_kurtosis), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdLKurtosisPropagate

```swift
func gpdLKurtosisPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_l_kurtosis_u](#gpd_l_kurtosis_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevReturnLevelU

```swift
func gevReturnLevel(period: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_return_level](#gev_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevReturnLevelPropagate

```swift
func gevReturnLevelPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_return_level_u](#gev_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdReturnLevelU

```swift
func gpdReturnLevel(period: Measured<Double>, rate: Measured<Double>, threshold: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_return_level](#gpd_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdReturnLevelPropagate

```swift
func gpdReturnLevelPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_return_level_u](#gpd_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevReturnPeriodU

```swift
func gevReturnPeriod(level: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gev_return_period](#gev_return_period), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevReturnPeriodPropagate

```swift
func gevReturnPeriodPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_return_period_u](#gev_return_period_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdReturnPeriodU

```swift
func gpdReturnPeriod(level: Measured<Double>, rate: Measured<Double>, threshold: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_return_period](#gpd_return_period), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdReturnPeriodPropagate

```swift
func gpdReturnPeriodPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_return_period_u](#gpd_return_period_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdMeanExcessU

```swift
func gpdMeanExcess(level: Measured<Double>, threshold: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> MeasuredResult<Double>
```

**In plain words:** Same as [gpd_mean_excess](#gpd_mean_excess), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdMeanExcessPropagate

```swift
func gpdMeanExcessPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_mean_excess_u](#gpd_mean_excess_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevLMomentsU

```swift
func gevLMoments(loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> [MeasuredResult<Double>]
```

**In plain words:** Same as [gev_l_moments](#gev_l_moments), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevLMomentsPropagate

```swift
func gevLMomentsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_l_moments_u](#gev_l_moments_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdLMomentsU

```swift
func gpdLMoments(loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> [MeasuredResult<Double>]
```

**In plain words:** Same as [gpd_l_moments](#gpd_l_moments), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdLMomentsPropagate

```swift
func gpdLMomentsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_l_moments_u](#gpd_l_moments_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevReturnLevelGradientU

```swift
func gevReturnLevelGradient(period: Measured<Double>, loc: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> [MeasuredResult<Double>]
```

**In plain words:** Same as [gev_return_level_gradient](#gev_return_level_gradient), but each input comes with its `std_dev` and each of the three gradient components is one answer that also tells you how sure it is.

### gevReturnLevelGradientPropagate

```swift
func gevReturnLevelGradientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gev_return_level_gradient_u](#gev_return_level_gradient_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient of each component.

### gpdReturnLevelGradientU

```swift
func gpdReturnLevelGradient(period: Measured<Double>, rate: Measured<Double>, threshold: Measured<Double>, scale: Measured<Double>, shape: Measured<Double>) throws -> [MeasuredResult<Double>]
```

**In plain words:** Same as [gpd_return_level_gradient](#gpd_return_level_gradient), but each input comes with its `std_dev` and each of the three gradient components is one answer that also tells you how sure it is.

### gpdReturnLevelGradientPropagate

```swift
func gpdReturnLevelGradientPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation<Double>
```

**In plain words:** Same as [gpd_return_level_gradient_u](#gpd_return_level_gradient_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient of each component.
<!-- function-sections:end -->

## Release notes

Version 0.1.2: the first Swift package. It has all functions of the C library, in `Double` and `Float` forms, with `Measured` forms where the library has them. It is for Swift 6 on Linux.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
