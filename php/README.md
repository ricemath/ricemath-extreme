# ricemath-extreme for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

The package `ricemath/extreme` gives PHP programs access to the C library of this project with the FFI extension of PHP.
It needs PHP 8.2 or later and the `ffi` extension. It has no other package to install.
All code uses `declare(strict_types=1)`. The namespace is `RiceMath\Extreme`.

## What it does

- Fits a GEV curve (block maxima) or a GPD curve (values above a threshold) to your data.
- Gives the density, the probability, the quantile, the mean and the variance of a curve.
- Gives return levels and return periods, with gradients and intervals.
- Gives each result with a standard deviation when your inputs have one.
- Each function has a `float` form (the name ends in `F32`) and a form with measured inputs (the name ends in `U` or `Propagate`).

## Install

The package is not on a package index. Build it from the source. You need the Rust toolchain, PHP 8.2 or later with the `ffi` extension, and Composer. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-extreme-capi
```

This makes the C library `target/release/libricemath_extreme_capi.so` (the file is `libricemath_extreme_capi.dylib` on macOS and `ricemath_extreme_capi.dll` on Windows).

Copy the `php/` folder into your project, for example to `libs/ricemath-extreme/`. Then use a Composer path repository. Put this in the `composer.json` of your project and run `composer update`:

```json
{
    "repositories": [{ "type": "path", "url": "libs/ricemath-extreme" }],
    "require": { "ricemath/extreme": "@dev" }
}
```

The package looks for the C library in this order. It uses the first place that works:

1. The file that the environment variable `RICEMATH_EXTREME_LIB` names.
2. The folder `lib/` of the package (copy the C library to `libs/ricemath-extreme/lib/`).
3. The system search of the operating system (for example `LD_LIBRARY_PATH` on Linux).

When no place works, `ExtremeException` has the kind `LibraryNotFound`. Its message names each place that was tried.

### Turn on FFI

PHP has the setting `ffi.enable`. Its default value is `preload`. With `preload`, FFI works only in the command line and in files that `opcache.preload` loads at server start. It does not work in a web request. Use these values:

- Command line: run `php -d ffi.enable=1 script.php`, or set `ffi.enable=1` in `php.ini`.
- Web server (PHP-FPM or Apache): set `ffi.enable=1` in `php.ini` (`ffi.enable=true` has the same effect). Restart the server.
- Preloading: you can list the files of `php/src/` in `opcache.preload` to load the classes at server start. This does not replace `ffi.enable=1` for web requests.

Only turn FFI on for code that you trust. FFI lets a PHP program call any C function.

## Quick start

Save this as `example.php` in the folder that has the `vendor/` folder of Composer:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Extreme\Extreme;

$level = Extreme::gevReturnLevel(100.0, 10.0, 2.0, 0.1);
printf("return level: %.6f\n", $level);
printf("exceedance probability: %.6f\n", Extreme::gevSf($level, 10.0, 2.0, 0.1));
```

Run it with the C library in the environment:

```sh
RICEMATH_EXTREME_LIB=target/release/libricemath_extreme_capi.so php -d ffi.enable=1 example.php
```

Output:

```text
return level: 21.681952
exceedance probability: 0.010000
```

## Read an error

A rejected call throws `RiceMath\Extreme\ExtremeException`. A C status code is never a return value.

```php
use RiceMath\Extreme\Extreme;
use RiceMath\Extreme\ExtremeException;

try {
    Extreme::gevMean(0.0, -1.0, 0.0);
} catch (ExtremeException $error) {
    echo $error->kind->name, "\n";   // InvalidInput
    echo $error->field(), "\n";      // scale
    echo $error->reason(), "\n";     // the reason from the C library
}
```

- `kind` is the enum `ErrorKind`: `Ok`, `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `InvalidStdDev`, `LibraryNotFound` or `InvalidArgument`.
- `position` is the zero-based position of the C argument, or -1 when no argument applies.
- `status` is the status code of the C call.
- `detail` is an array with the fields of the C error detail: `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`. `set` tells which of the optional numbers are present: 1 for `expected`, 2 for `found`, 4 for `index`, 8 for `expectedValue` and 16 for `foundValue`.
- `InvalidArgument` is for a mistake that PHP finds before the call: an array of the wrong length or a negative count.

You can keep the exception and go on with other calls.

## Numbers, arrays and results

- Numbers are PHP `float` values. A whole number is also accepted. Counts (`r`, `run`, `k`) are `int` values and must not be negative.
- A sample is a PHP `array` of numbers. The library copies it. It does not sort or change your array.
- A covariance `cov` has exactly nine numbers, row by row, in the order `loc`, `scale`, `shape` (or `rate`, `scale`, `shape`).
- The `F32` form does the work with `float` numbers of 32 bits. The result is a PHP `float` with the precision of 32 bits.
- Fits return `Params` (`loc`, `scale`, `shape`). L-moments return `LMoments` (`l1`, `l2`, `l3`, `t3`). Both are read-only objects.
- A call with several outputs that have no object returns a list or an array with names (for example `loc`, `scale`, `shape` for a gradient).
- A cluster count is an `int`.
- All locations, scales, thresholds, levels and sample values use your data unit. Shapes, probabilities, rates, indices and periods have no unit. A period counts blocks for GEV and observations for GPD. The scale must be above 0. The shape is xi: a positive shape means a heavy upper tail.

## Measured inputs and standard deviations

A function whose name ends in `U` takes `Measured` inputs and returns a `MeasuredOut` (or an array or list of them). Use it when your inputs have a standard deviation.

```php
use RiceMath\Extreme\Extreme;
use RiceMath\Extreme\Measured;

$result = Extreme::gevPdfU(
    new Measured(0.5, 0.01),   // x with its standard deviation
    new Measured(0.0, 0.02),   // loc
    new Measured(1.0, 0.03),   // scale
    new Measured(0.1, 0.01),   // shape
);
echo $result->value, "\n";     // 0.316445 (the same value as Extreme::gevPdf)
echo $result->stdDev, "\n";    // 0.008113
echo $result->noteText(), "\n"; // empty: there is no note
```

- `new Measured($value, $stdDev)` takes a standard deviation in the unit of the value. It is not a variance. `Measured::exact($value)` has the standard deviation 0.
- The measured inputs have the same order as the plain arguments.
- A standard deviation must be finite and not negative. If not, the call throws `ExtremeException` with the kind `InvalidStdDev`.
- `$result->note` is 0 when there is nothing to report. Else the kind is `$result->noteKind()`: 1 is `near_limit` (an input is near a limit; the value is still given) and 2 is `unavailable` (the value and the standard deviation are NAN, and `isAvailable()` is false). `inputPosition()` gives the input that the note names. `noteText()` gives the text of the note.
- A function whose name ends in `Propagate` takes a list of values, a list of standard deviations and, as an option, a correlation matrix (a list of rows, one row and one column for each input). It returns a `Propagation`: the list `outputs` of `MeasuredOut` objects and the list `gradient` (one row for each output). `partial($output, $input)` gives the partial derivative of an output with respect to an input.
- Without a correlation matrix the inputs are independent.

## Functions

These functions have no input:

- `Extreme::version()` gives the version of the C library as a string.
- `Extreme::errorKind(int $code)` gives the `ErrorKind` of a status code.
- `Extreme::errorKindName(int $code)` gives the name of the kind of a status code.
- `Extreme::noteText(int $note)` gives the text of a note code.

Each line of this table is a function. The `F32` form and the forms with measured inputs are on the same line. In the `U` and `Propagate` forms, each input is a measured number in the same unit, and each result is a `MeasuredOut` with the same unit.

<!-- BEGIN GENERATED function table: tools/gen_php.py -->

| Function | Forms | Inputs | Result |
| --- | --- | --- | --- |
| `sampleLMoments` | `sampleLMoments`, `sampleLMomentsF32` | `data` (data unit) | `LMoments`: `l1`, `l2`, `l3` (data unit), `t3` (no unit) |
| `gevFitPwm` | `gevFitPwm`, `gevFitPwmF32` | `data` (data unit) | `Params`: `loc`, `scale` (data unit), `shape` (no unit) |
| `gpdFitPwm` | `gpdFitPwm`, `gpdFitPwmF32` | `data` (data unit), `threshold` (data unit) | `Params`: `loc`, `scale` (data unit), `shape` (no unit) |
| `gevFitMle` | `gevFitMle`, `gevFitMleF32` | `data` (data unit) | `Params`: `loc`, `scale` (data unit), `shape` (no unit) |
| `gpdFitMle` | `gpdFitMle`, `gpdFitMleF32` | `data` (data unit), `threshold` (data unit) | `Params`: `loc`, `scale` (data unit), `shape` (no unit) |
| `gevLogLikelihood` | `gevLogLikelihood`, `gevLogLikelihoodF32` | `data` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (log(1 / data unit)) |
| `gpdLogLikelihood` | `gpdLogLikelihood`, `gpdLogLikelihoodF32` | `data` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | number (log(1 / data unit)) |
| `meanExcess` | `meanExcess`, `meanExcessF32` | `data` (data unit), `threshold` (data unit) | average excess (data unit) |
| `gevReturnLevel` | `gevReturnLevel`, `gevReturnLevelF32`, `gevReturnLevelU`, `gevReturnLevelPropagate`, `gevReturnLevelF32U`, `gevReturnLevelF32Propagate` | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit) |
| `gpdReturnLevel` | `gpdReturnLevel`, `gpdReturnLevelF32`, `gpdReturnLevelU`, `gpdReturnLevelPropagate`, `gpdReturnLevelF32U`, `gpdReturnLevelF32Propagate` | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit) |
| `gpdMeanExcess` | `gpdMeanExcess`, `gpdMeanExcessF32`, `gpdMeanExcessU`, `gpdMeanExcessPropagate`, `gpdMeanExcessF32U`, `gpdMeanExcessF32Propagate` | `level` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | average excess (data unit) |
| `gevReturnLevelGradient` | `gevReturnLevelGradient`, `gevReturnLevelGradientF32`, `gevReturnLevelGradientU`, `gevReturnLevelGradientPropagate`, `gevReturnLevelGradientF32U`, `gevReturnLevelGradientF32Propagate` | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | array `loc`, `scale`, `shape`: no unit, no unit, data unit |
| `gevReturnLevelVariance` | `gevReturnLevelVariance`, `gevReturnLevelVarianceF32` | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance) | variance (data unit squared) |
| `gpdReturnLevelGradient` | `gpdReturnLevelGradient`, `gpdReturnLevelGradientF32`, `gpdReturnLevelGradientU`, `gpdReturnLevelGradientPropagate`, `gpdReturnLevelGradientF32U`, `gpdReturnLevelGradientF32Propagate` | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | array `rate`, `scale`, `shape`: data unit, no unit, data unit |
| `gpdReturnLevelVariance` | `gpdReturnLevelVariance`, `gpdReturnLevelVarianceF32` | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance) | variance (data unit squared) |
| `gevPdf` | `gevPdf`, `gevPdfF32`, `gevPdfU`, `gevPdfPropagate`, `gevPdfF32U`, `gevPdfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (1 / data unit) |
| `gevLnPdf` | `gevLnPdf`, `gevLnPdfF32`, `gevLnPdfU`, `gevLnPdfPropagate`, `gevLnPdfF32U`, `gevLnPdfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (log(1 / data unit)) |
| `gevCdf` | `gevCdf`, `gevCdfF32`, `gevCdfU`, `gevCdfPropagate`, `gevCdfF32U`, `gevCdfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (no unit (probability)) |
| `gevSf` | `gevSf`, `gevSfF32`, `gevSfU`, `gevSfPropagate`, `gevSfF32U`, `gevSfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (no unit (probability)) |
| `gevQuantile` | `gevQuantile`, `gevQuantileF32`, `gevQuantileU`, `gevQuantilePropagate`, `gevQuantileF32U`, `gevQuantileF32Propagate` | `p` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit) |
| `gpdPdf` | `gpdPdf`, `gpdPdfF32`, `gpdPdfU`, `gpdPdfPropagate`, `gpdPdfF32U`, `gpdPdfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (1 / data unit) |
| `gpdLnPdf` | `gpdLnPdf`, `gpdLnPdfF32`, `gpdLnPdfU`, `gpdLnPdfPropagate`, `gpdLnPdfF32U`, `gpdLnPdfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (log(1 / data unit)) |
| `gpdCdf` | `gpdCdf`, `gpdCdfF32`, `gpdCdfU`, `gpdCdfPropagate`, `gpdCdfF32U`, `gpdCdfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (no unit (probability)) |
| `gpdSf` | `gpdSf`, `gpdSfF32`, `gpdSfU`, `gpdSfPropagate`, `gpdSfF32U`, `gpdSfF32Propagate` | `x` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (no unit (probability)) |
| `gpdQuantile` | `gpdQuantile`, `gpdQuantileF32`, `gpdQuantileU`, `gpdQuantilePropagate`, `gpdQuantileF32U`, `gpdQuantileF32Propagate` | `p` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit) |
| `gevMean` | `gevMean`, `gevMeanF32`, `gevMeanU`, `gevMeanPropagate`, `gevMeanF32U`, `gevMeanF32Propagate` | `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit) |
| `gevVariance` | `gevVariance`, `gevVarianceF32`, `gevVarianceU`, `gevVariancePropagate`, `gevVarianceF32U`, `gevVarianceF32Propagate` | `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit squared) |
| `gpdMean` | `gpdMean`, `gpdMeanF32`, `gpdMeanU`, `gpdMeanPropagate`, `gpdMeanF32U`, `gpdMeanF32Propagate` | `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit) |
| `gpdVariance` | `gpdVariance`, `gpdVarianceF32`, `gpdVarianceU`, `gpdVariancePropagate`, `gpdVarianceF32U`, `gpdVarianceF32Propagate` | `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (data unit squared) |
| `gevLMoments` | `gevLMoments`, `gevLMomentsF32`, `gevLMomentsU`, `gevLMomentsPropagate`, `gevLMomentsF32U`, `gevLMomentsF32Propagate` | `loc` (data unit), `scale` (data unit), `shape` (no unit) | `LMoments`: `l1`, `l2`, `l3` (data unit), `t3` (no unit) |
| `gpdLMoments` | `gpdLMoments`, `gpdLMomentsF32`, `gpdLMomentsU`, `gpdLMomentsPropagate`, `gpdLMomentsF32U`, `gpdLMomentsF32Propagate` | `loc` (data unit), `scale` (data unit), `shape` (no unit) | `LMoments`: `l1`, `l2`, `l3` (data unit), `t3` (no unit) |
| `gevRLargestLogLikelihood` | `gevRLargestLogLikelihood`, `gevRLargestLogLikelihoodF32` | `data` (data unit), `r` (count), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (log(1 / data unit)) |
| `pointProcessLogLikelihood` | `pointProcessLogLikelihood`, `pointProcessLogLikelihoodF32` | `data` (data unit), `threshold` (data unit), `blocks` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (log(1 / data unit)) |
| `gevScore` | `gevScore`, `gevScoreF32` | `data` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | list of 3 numbers: `loc`, `scale`, `shape` (log(1 / data unit) per unit) |
| `gevObservedInformation` | `gevObservedInformation`, `gevObservedInformationF32` | `data` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | list of 9 numbers, row by row (no unit for the curve) |
| `gpdScore` | `gpdScore`, `gpdScoreF32` | `data` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | list of 2 numbers: `scale`, `shape` (log(1 / data unit) per unit) |
| `gpdObservedInformation` | `gpdObservedInformation`, `gpdObservedInformationF32` | `data` (data unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | list of 4 numbers, row by row (no unit for the curve) |
| `gpdProfileLogLikelihood` | `gpdProfileLogLikelihood`, `gpdProfileLogLikelihoodF32` | `data` (data unit), `threshold` (data unit), `shape` (no unit) | list of 2 numbers: `scale` (data unit), log-likelihood |
| `gpdShapeProfileInterval` | `gpdShapeProfileInterval`, `gpdShapeProfileIntervalF32` | `data` (data unit), `threshold` (data unit), `critical` (no unit) | list of 2 numbers: lower and upper `shape` (no unit) |
| `gevLKurtosis` | `gevLKurtosis`, `gevLKurtosisF32`, `gevLKurtosisU`, `gevLKurtosisPropagate`, `gevLKurtosisF32U`, `gevLKurtosisF32Propagate` | `shape` (no unit) | number (no unit) |
| `gpdLKurtosis` | `gpdLKurtosis`, `gpdLKurtosisF32`, `gpdLKurtosisU`, `gpdLKurtosisPropagate`, `gpdLKurtosisF32U`, `gpdLKurtosisF32Propagate` | `shape` (no unit) | number (no unit) |
| `gevReturnPeriod` | `gevReturnPeriod`, `gevReturnPeriodF32`, `gevReturnPeriodU`, `gevReturnPeriodPropagate`, `gevReturnPeriodF32U`, `gevReturnPeriodF32Propagate` | `level` (data unit), `loc` (data unit), `scale` (data unit), `shape` (no unit) | number (no unit) |
| `gpdReturnPeriod` | `gpdReturnPeriod`, `gpdReturnPeriodF32`, `gpdReturnPeriodU`, `gpdReturnPeriodPropagate`, `gpdReturnPeriodF32U`, `gpdReturnPeriodF32Propagate` | `level` (data unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit) | number (no unit) |
| `gevReturnLevelInterval` | `gevReturnLevelInterval`, `gevReturnLevelIntervalF32` | `period` (no unit), `loc` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance), `z` (no unit) | list of 2 numbers: lower and upper level (data unit) |
| `gpdReturnLevelInterval` | `gpdReturnLevelInterval`, `gpdReturnLevelIntervalF32` | `period` (no unit), `rate` (no unit), `threshold` (data unit), `scale` (data unit), `shape` (no unit), `cov` (covariance), `z` (no unit) | list of 2 numbers: lower and upper level (data unit) |
| `runsClusterCount` | `runsClusterCount`, `runsClusterCountF32` | `data` (data unit), `threshold` (data unit), `run` (count) | number of clusters (count) |
| `runsExtremalIndex` | `runsExtremalIndex`, `runsExtremalIndexF32` | `data` (data unit), `threshold` (data unit), `run` (count) | number (no unit) |
| `intervalsExtremalIndex` | `intervalsExtremalIndex`, `intervalsExtremalIndexF32` | `data` (data unit), `threshold` (data unit) | number (no unit) |
| `hillEstimator` | `hillEstimator`, `hillEstimatorF32` | `data` (data unit), `k` (count) | number (no unit) |
| `momentEstimator` | `momentEstimator`, `momentEstimatorF32` | `data` (data unit), `k` (count) | number (no unit) |
| `pickandsEstimator` | `pickandsEstimator`, `pickandsEstimatorF32` | `data` (data unit), `k` (count) | number (no unit) |

<!-- END GENERATED function table -->

The text of each function follows. The `F32`, `U` and `Propagate` forms work like the plain form.

<!-- BEGIN GENERATED function reference: tools/gen_php.py -->

### gevPdf

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

### gevLnPdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### gevCdf

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gevSf

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gevQuantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

### gpdPdf

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gpdLnPdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### gpdCdf

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gpdSf

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### gpdQuantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

### gevMean

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### gevVariance

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### gpdMean

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### gpdVariance

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### gevLMoments

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### gpdLMoments

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### sampleLMoments

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

### gevFitPwm

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

### gpdFitPwm

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

### gevFitMle

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

### gpdFitMle

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

### gevLogLikelihood

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

### gpdLogLikelihood

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

### gevReturnLevel

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

### gpdReturnLevel

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**Inputs:**
- `period` (number of observations): finite, above 0.
- `rate` (no unit): the share of observations above the threshold. Finite, above 0, at most 1.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold.

### meanExcess

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

### gpdMeanExcess

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**Inputs:**
- `level` (data unit): finite, at least the threshold.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The average excess (data unit).

**It fails when:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`.

### gevPdfU

**In plain words:** Same as [gev_pdf](#gev_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevPdfPropagate

**In plain words:** Same as [gev_pdf_u](#gev_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevLnPdfU

**In plain words:** Same as [gev_ln_pdf](#gev_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevLnPdfPropagate

**In plain words:** Same as [gev_ln_pdf_u](#gev_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevCdfU

**In plain words:** Same as [gev_cdf](#gev_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevCdfPropagate

**In plain words:** Same as [gev_cdf_u](#gev_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevSfU

**In plain words:** Same as [gev_sf](#gev_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevSfPropagate

**In plain words:** Same as [gev_sf_u](#gev_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevQuantileU

**In plain words:** Same as [gev_quantile](#gev_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevQuantilePropagate

**In plain words:** Same as [gev_quantile_u](#gev_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevMeanU

**In plain words:** Same as [gev_mean](#gev_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevMeanPropagate

**In plain words:** Same as [gev_mean_u](#gev_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevVarianceU

**In plain words:** Same as [gev_variance](#gev_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevVariancePropagate

**In plain words:** Same as [gev_variance_u](#gev_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdPdfU

**In plain words:** Same as [gpd_pdf](#gpd_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdPdfPropagate

**In plain words:** Same as [gpd_pdf_u](#gpd_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdLnPdfU

**In plain words:** Same as [gpd_ln_pdf](#gpd_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdLnPdfPropagate

**In plain words:** Same as [gpd_ln_pdf_u](#gpd_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdCdfU

**In plain words:** Same as [gpd_cdf](#gpd_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdCdfPropagate

**In plain words:** Same as [gpd_cdf_u](#gpd_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdSfU

**In plain words:** Same as [gpd_sf](#gpd_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdSfPropagate

**In plain words:** Same as [gpd_sf_u](#gpd_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdQuantileU

**In plain words:** Same as [gpd_quantile](#gpd_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdQuantilePropagate

**In plain words:** Same as [gpd_quantile_u](#gpd_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdMeanU

**In plain words:** Same as [gpd_mean](#gpd_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdMeanPropagate

**In plain words:** Same as [gpd_mean_u](#gpd_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevLKurtosisPropagate

**In plain words:** Same as [gev_l_kurtosis_u](#gev_l_kurtosis_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevLKurtosisU

**In plain words:** Same as [gev_l_kurtosis](#gev_l_kurtosis), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevLMomentsPropagate

**In plain words:** Same as [gev_l_moments_u](#gev_l_moments_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevLMomentsU

**In plain words:** Same as [gev_l_moments](#gev_l_moments), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevReturnLevelPropagate

**In plain words:** Same as [gev_return_level_u](#gev_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevReturnLevelU

**In plain words:** Same as [gev_return_level](#gev_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevReturnPeriodPropagate

**In plain words:** Same as [gev_return_period_u](#gev_return_period_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gevReturnPeriodU

**In plain words:** Same as [gev_return_period](#gev_return_period), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdLKurtosisPropagate

**In plain words:** Same as [gpd_l_kurtosis_u](#gpd_l_kurtosis_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdLKurtosisU

**In plain words:** Same as [gpd_l_kurtosis](#gpd_l_kurtosis), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdLMomentsPropagate

**In plain words:** Same as [gpd_l_moments_u](#gpd_l_moments_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdLMomentsU

**In plain words:** Same as [gpd_l_moments](#gpd_l_moments), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdMeanExcessPropagate

**In plain words:** Same as [gpd_mean_excess_u](#gpd_mean_excess_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdMeanExcessU

**In plain words:** Same as [gpd_mean_excess](#gpd_mean_excess), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdReturnLevelPropagate

**In plain words:** Same as [gpd_return_level_u](#gpd_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdReturnLevelU

**In plain words:** Same as [gpd_return_level](#gpd_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gevReturnLevelGradientPropagate

**In plain words:** Same as [gev_return_level_gradient_u](#gev_return_level_gradient_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient of each component.

### gevReturnLevelGradientU

**In plain words:** Same as [gev_return_level_gradient](#gev_return_level_gradient), but each input comes with its `std_dev` and each of the three gradient components is one answer that also tells you how sure it is.

### gpdReturnLevelGradientPropagate

**In plain words:** Same as [gpd_return_level_gradient_u](#gpd_return_level_gradient_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient of each component.

### gpdReturnLevelGradientU

**In plain words:** Same as [gpd_return_level_gradient](#gpd_return_level_gradient), but each input comes with its `std_dev` and each of the three gradient components is one answer that also tells you how sure it is.

### gpdReturnPeriodPropagate

**In plain words:** Same as [gpd_return_period_u](#gpd_return_period_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdReturnPeriodU

**In plain words:** Same as [gpd_return_period](#gpd_return_period), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpdVariancePropagate

**In plain words:** Same as [gpd_variance_u](#gpd_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpdVarianceU

**In plain words:** Same as [gpd_variance](#gpd_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

<!-- END GENERATED function reference -->

## Functions not exposed

None. Each function in `ricemath_extreme.h` and `ricemath_extreme_uncertain.h` has a PHP method.
The file `php/not-in-this-package.tsv` lists the exceptions on purpose. It has no line now.

## Release notes

### 0.1.2

- PHP 8.2 or later package over the C library with FFI.
- A method for each C function, in the plain, `F32`, `U` and `Propagate` forms.
- Read-only result objects and one exception class with the C error detail.

## Technical notes

The generator `tools/gen_php.py` writes `php/src/declarations.h` (the C declarations for `FFI::cdef`), `php/src/Extreme.php` and the function table of this page from the C headers.
The package calls `new` on the FFI object, so it has no deprecation message on PHP 8.3 to 8.5.
The package loads the C library one time for each PHP process. PHP frees the memory of each call when the call ends.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
