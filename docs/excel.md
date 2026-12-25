# ricemath-extreme, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

This page is for Excel. The library gives you 51 worksheet functions. Each name starts with `EXTREME.`, for example `=EXTREME.GEV_CDF(0,0,1,0)`. Excel can load them in two ways: as an Office add-in or as an XLL file. The [XLL page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel-xll.md) has the technical text for the XLL.

## Install

The library is in this repository only. It is in no package registry and no add-in store. You build it from a checkout. Choose one of two ways. Load only one of them at a time, or the function names clash.

| Way | Use it when | Platforms |
| --- | --- | --- |
| Office add-in (Office.js) | You use Excel on the web, on a Mac or on Windows. | Excel with custom functions and shared runtime support |
| XLL file | You use desktop Excel on Windows and want no web server. | 64-bit Excel for Windows only |

### Office add-in

1. Install Node 22 or later. Install the Rust toolchain with the `wasm32-unknown-unknown` target.
2. Build the WebAssembly module and the add-in from the repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release -p ricemath-extreme-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm target/wasm/ricemath_extreme_wasm.wasm
node excel/tools/addin.mjs build target/excel/dist
```

3. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. Excel must trust the certificate.
4. In Excel, choose **Insert > Add-ins > Upload My Add-in**. Select `target/excel/dist/manifest.xml`.
5. Type a formula, for example `=EXTREME.GEV_CDF(0,0,1,0)`. Your account or host policy can block the upload.

The addresses in the manifest are local addresses for this set-up. They are not a deployed service.

### XLL file

1. Build the XLL on a machine with the Rust toolchain and the `x86_64-pc-windows-gnu` target. The [XLL page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel-xll.md#build) lists the steps. The file is `target/xll/ricemath_extreme.xll`.
2. Copy the file to a folder that you trust and keep.
3. If you downloaded the file, right-click it, choose **Properties** and tick **Unblock**.
4. In 64-bit Excel, choose **File > Options > Add-ins**. In **Manage**, choose **Excel Add-ins**, then **Go > Browse**. Select the file and enable it.

The XLL is not signed. Windows or Excel can warn about it. Follow the policy of your organisation.

### Import line

You need no import line. After Excel loads the add-in, type `=EXTREME.` in a cell. Excel lists the functions. Some Excel settings need a semicolon in place of a comma between arguments.

## Quick start

A formula goes in one cell. The first four formulas give a result. The last two show an error. A cell range such as `A1:A10` works in place of an array such as `{1,2,4,8,10}`.

- `=EXTREME.GEV_CDF(0,0,1,0)` gives the chance that a yearly maximum is at most 0 on the standard curve.
- `=EXTREME.GPD_QUANTILE(0.9,0,2,0.1)` gives the level that 90% of the excesses stay under.
- `=EXTREME.GEV_RETURN_LEVEL(100,10,2,0.1)` gives the level that a 100-block event passes once.
- `=EXTREME.MEAN_EXCESS({1,2,4,8,10},3)` gives the mean amount by which values pass 3.
- `=EXTREME.GEV_PDF(0,0,-1,0)` gives `#NUM!`, because the scale is below 0.
- `=EXTREME.GEV_RETURN_LEVEL_VARIANCE(10,0,1,0,{1,0;0,1})` gives `#VALUE!`, because the covariance is not 3 by 3.

The program below prints these formulas with their results. A test runs it and compares the output.

```ts
/** Print Excel formulas using the same f64 dispatch as the add-in. */
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/extreme.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number): void {
  let value: string;
  try {
    value = calculate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    if (error.code !== "#NUM!" && error.code !== "#VALUE!") throw error;
    value = `${error.code} (${error.message})`;
  }
  console.log(`${formula.padEnd(65)} | ${value}`);
}

console.log(`${"Formula".padEnd(65)} | Value (12 significant digits) or error (hover message)`);
cell("=EXTREME.GEV_CDF(0,0,1,0)", (): number => f.gev_cdf(0, 0, 1, 0));
cell("=EXTREME.GPD_QUANTILE(0.9,0,2,0.1)", (): number => f.gpd_quantile(0.9, 0, 2, 0.1));
cell("=EXTREME.GEV_RETURN_LEVEL(100,10,2,0.1)", (): number => f.gev_return_level(100, 10, 2, 0.1));
cell("=EXTREME.GPD_MEAN(0,2,0.1)", (): number => f.gpd_mean(0, 2, 0.1));
cell("=EXTREME.MEAN_EXCESS({1,2,4,8,10},3)", (): number => f.mean_excess([[1, 2, 4, 8, 10]], 3));
cell("=EXTREME.GEV_PDF(0,0,-1,0)", (): number => f.gev_pdf(0, 0, -1, 0));
cell("=EXTREME.GEV_RETURN_LEVEL_VARIANCE(10,0,1,0,{1,0;0,1})", (): number =>
  f.gev_return_level_variance(10, 0, 1, 0, [
    [1, 0],
    [0, 1],
  ]),
);
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula                                                           | Value (12 significant digits) or error (hover message)
=EXTREME.GEV_CDF(0,0,1,0)                                         | 0.367879441171
=EXTREME.GPD_QUANTILE(0.9,0,2,0.1)                                | 5.17850823588
=EXTREME.GEV_RETURN_LEVEL(100,10,2,0.1)                           | 21.6819524759
=EXTREME.GPD_MEAN(0,2,0.1)                                        | 2.22222222222
=EXTREME.MEAN_EXCESS({1,2,4,8,10},3)                              | 4.33333333333
=EXTREME.GEV_PDF(0,0,-1,0)                                        | #NUM! (scale: must be finite and greater than 0)
=EXTREME.GEV_RETURN_LEVEL_VARIANCE(10,0,1,0,{1,0;0,1})            | #VALUE! (cov: must be a 3 by 3 range)
```

## Functions

All inputs must be finite numbers. `U` is the unit of your data. The library does not convert units. The shape (`xi`) has no unit. A positive shape means a heavy upper tail. At shape 0, GEV is the Gumbel curve and GPD is the exponential curve. A range is read row by row. The library does not sort it and does not subtract the threshold. Functions on sorted data need ascending order. Functions on time series need time order. Tail estimators need positive tail values and tail gaps that are not all equal.

| Function | What it gives |
| --- | --- |
| [`EXTREME.GEV_PDF`](#gevpdf) | The GEV probability density of block maxima at x. |
| [`EXTREME.GEV_LN_PDF`](#gevlnpdf) | The natural logarithm of the GEV probability density at x. |
| [`EXTREME.GEV_CDF`](#gevcdf) | The GEV cumulative probability P(X <= x) for block maxima. |
| [`EXTREME.GEV_SF`](#gevsf) | The GEV exceedance probability P(X > x), computed directly for upper tails. |
| [`EXTREME.GEV_QUANTILE`](#gevquantile) | The GEV quantile. |
| [`EXTREME.GPD_PDF`](#gpdpdf) | The GPD probability density. |
| [`EXTREME.GPD_LN_PDF`](#gpdlnpdf) | The GPD natural log density. |
| [`EXTREME.GPD_CDF`](#gpdcdf) | The GPD cumulative probability. |
| [`EXTREME.GPD_SF`](#gpdsf) | The GPD exceedance probability. |
| [`EXTREME.GPD_QUANTILE`](#gpdquantile) | The GPD quantile. |
| [`EXTREME.GEV_LOG_LIKELIHOOD`](#gevloglikelihood) | Sum of natural log densities for the GEV. |
| [`EXTREME.GEV_SCORE`](#gevscore) | Log-likelihood gradient for the GEV. |
| [`EXTREME.GEV_OBSERVED_INFORMATION`](#gevobservedinformation) | Negative log-likelihood Hessian for the GEV. |
| [`EXTREME.GPD_LOG_LIKELIHOOD`](#gpdloglikelihood) | Sum of natural log densities for the GPD. |
| [`EXTREME.GPD_SCORE`](#gpdscore) | Log-likelihood gradient for the GPD. |
| [`EXTREME.GPD_OBSERVED_INFORMATION`](#gpdobservedinformation) | Negative log-likelihood Hessian for the GPD. |
| [`EXTREME.GEV_R_LARGEST_LOG_LIKELIHOOD`](#gevrlargestloglikelihood) | GEV log-likelihood of descending r-largest blocks. |
| [`EXTREME.POINT_PROCESS_LOG_LIKELIHOOD`](#pointprocessloglikelihood) | Point process log-likelihood of threshold exceedances. |
| [`EXTREME.GPD_FIT_MLE`](#gpdfitmle) | Maximum likelihood GPD fit at a known threshold. |
| [`EXTREME.GPD_PROFILE_LOG_LIKELIHOOD`](#gpdprofileloglikelihood) | GPD log-likelihood maximized over scale at fixed shape. |
| [`EXTREME.GPD_SHAPE_PROFILE_INTERVAL`](#gpdshapeprofileinterval) | Shape endpoints at a profile likelihood-ratio deviance. |
| [`EXTREME.GEV_MEAN`](#gevmean) | Population mean of the GEV. |
| [`EXTREME.GEV_VARIANCE`](#gevvariance) | Population variance of the GEV. |
| [`EXTREME.GEV_L_MOMENTS`](#gevlmoments) | Population l-moments of the GEV. |
| [`EXTREME.GPD_MEAN`](#gpdmean) | Population mean of the GPD. |
| [`EXTREME.GPD_VARIANCE`](#gpdvariance) | Population variance of the GPD. |
| [`EXTREME.GPD_L_MOMENTS`](#gpdlmoments) | Population l-moments of the GPD. |
| [`EXTREME.GEV_L_KURTOSIS`](#gevlkurtosis) | Population GEV L-kurtosis. |
| [`EXTREME.GPD_L_KURTOSIS`](#gpdlkurtosis) | Population GPD L-kurtosis. |
| [`EXTREME.GEV_RETURN_LEVEL`](#gevreturnlevel) | GEV return level. |
| [`EXTREME.GEV_RETURN_LEVEL_GRADIENT`](#gevreturnlevelgradient) | GEV return level gradient. |
| [`EXTREME.GEV_RETURN_LEVEL_VARIANCE`](#gevreturnlevelvariance) | GEV return level variance. |
| [`EXTREME.GEV_RETURN_LEVEL_INTERVAL`](#gevreturnlevelinterval) | GEV return level interval. |
| [`EXTREME.GEV_RETURN_PERIOD`](#gevreturnperiod) | GEV return period. |
| [`EXTREME.GPD_RETURN_LEVEL`](#gpdreturnlevel) | GPD return level. |
| [`EXTREME.GPD_RETURN_LEVEL_GRADIENT`](#gpdreturnlevelgradient) | GPD return level gradient. |
| [`EXTREME.GPD_RETURN_LEVEL_VARIANCE`](#gpdreturnlevelvariance) | GPD return level variance. |
| [`EXTREME.GPD_RETURN_LEVEL_INTERVAL`](#gpdreturnlevelinterval) | GPD return level interval. |
| [`EXTREME.GPD_RETURN_PERIOD`](#gpdreturnperiod) | GPD return period. |
| [`EXTREME.SAMPLE_L_MOMENTS`](#samplelmoments) | Sample L-moments. |
| [`EXTREME.GEV_FIT_PWM`](#gevfitpwm) | Fit GEV parameters by PWM. |
| [`EXTREME.GPD_FIT_PWM`](#gpdfitpwm) | Fit GPD parameters by PWM. |
| [`EXTREME.GEV_FIT_MLE`](#gevfitmle) | Fit GEV parameters by maximum likelihood. |
| [`EXTREME.RUNS_CLUSTER_COUNT`](#runsclustercount) | Runs cluster count. |
| [`EXTREME.RUNS_EXTREMAL_INDEX`](#runsextremalindex) | Runs extremal index. |
| [`EXTREME.INTERVALS_EXTREMAL_INDEX`](#intervalsextremalindex) | Intervals extremal index. |
| [`EXTREME.MEAN_EXCESS`](#meanexcess) | Mean excess. |
| [`EXTREME.HILL_ESTIMATOR`](#hillestimator) | Hill estimator. |
| [`EXTREME.MOMENT_ESTIMATOR`](#momentestimator) | Moment estimator. |
| [`EXTREME.PICKANDS_ESTIMATOR`](#pickandsestimator) | Pickands estimator. |
| [`EXTREME.GPD_MEAN_EXCESS`](#gpdmeanexcess) | Theoretical GPD mean excess. |

### `GEV_PDF`

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

- **Call:** `=EXTREME.GEV_PDF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation, in data units; density is zero outside the support. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location, in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale, in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. |

- **Result:** A number in one cell. Density, in inverse data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_PDF -->
```excel
=EXTREME.GEV_PDF(12,10,2,0.1)
```

```text
0.119182130460
```

- **Method:** Evaluates the GEV density formula.

### `GEV_LN_PDF`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:** `=EXTREME.GEV_LN_PDF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation, in data units; requires x inside the support. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location, in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale, in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. |

- **Result:** A number in one cell. Natural log density, with density measured in inverse data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_LN_PDF -->
```excel
=EXTREME.GEV_LN_PDF(12,10,2,0.1)
```

```text
-2.12710244784
```

- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### `GEV_CDF`

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

- **Call:** `=EXTREME.GEV_CDF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation, in data units; probability is zero or one outside the support. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location, in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale, in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. |

- **Result:** A number in one cell. Unitless probability in [0, 1].

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_CDF -->
```excel
=EXTREME.GEV_CDF(12,10,2,0.1)
```

```text
0.680081054970
```

- **Method:** Evaluates the GEV cumulative formula.

### `GEV_SF`

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

- **Call:** `=EXTREME.GEV_SF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation, in data units; probability is zero or one outside the support. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location, in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale, in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. |

- **Result:** A number in one cell. Unitless probability in [0, 1].

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_SF -->
```excel
=EXTREME.GEV_SF(12,10,2,0.1)
```

```text
0.319918945030
```

- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### `GEV_QUANTILE`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:** `=EXTREME.GEV_QUANTILE(p, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (one cell) | none | The probability. | Finite unitless probability in [0, 1]; endpoints require finite support ends. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; p = 0 requires shape > 0, and p = 1 requires shape < 0. |

- **Result:** A number in one cell. Value in data units; an unbounded endpoint has no value.

- **Errors:** `#NUM!` has this cause: `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_QUANTILE -->
```excel
=EXTREME.GEV_QUANTILE(0.99,10,2,0.1)
```

```text
21.6819524759
```

- **Method:** Inverts the GEV cumulative formula.

### `GPD_PDF`

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

- **Call:** `=EXTREME.GPD_PDF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Density in inverse data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_PDF -->
```excel
=EXTREME.GPD_PDF(14,10,2,0.1)
```

```text
0.0672939928708
```

- **Method:** Evaluates the GPD density formula.

### `GPD_LN_PDF`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:** `=EXTREME.GPD_LN_PDF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Log density, with density in inverse data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_LN_PDF -->
```excel
=EXTREME.GPD_LN_PDF(14,10,2,0.1)
```

```text
-2.69868430529
```

- **Method:** Takes the log of the GPD density in one step.

### `GPD_CDF`

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

- **Call:** `=EXTREME.GPD_CDF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Unitless probability in [0, 1].

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_CDF -->
```excel
=EXTREME.GPD_CDF(14,10,2,0.1)
```

```text
0.838494417110
```

- **Method:** Evaluates the GPD cumulative formula.

### `GPD_SF`

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

- **Call:** `=EXTREME.GPD_SF(x, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number (one cell) | data unit | The value to look at. | Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Unitless probability in [0, 1].

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_SF -->
```excel
=EXTREME.GPD_SF(14,10,2,0.1)
```

```text
0.161505582890
```

- **Method:** Evaluates the GPD survival formula.

### `GPD_QUANTILE`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:** `=EXTREME.GPD_QUANTILE(p, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number (one cell) | none | The probability. | Finite unitless probability in [0, 1]; p = 0 returns loc. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; p = 1 requires shape < 0 for a finite upper end. |

- **Result:** A number in one cell. Value in data units; an unbounded endpoint has no value.

- **Errors:** `#NUM!` has this cause: `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above). The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_QUANTILE -->
```excel
=EXTREME.GPD_QUANTILE(0.9,10,2,0.1)
```

```text
15.1785082359
```

- **Method:** Inverts the GPD cumulative formula.

### `GEV_LOG_LIKELIHOOD`

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

- **Call:** `=EXTREME.GEV_LOG_LIKELIHOOD(data, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Nonempty finite range in data units, read row by row, in any order. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Sum of log densities, with densities in inverse data units.

- **Errors:** `#NUM!` has this cause: `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_LOG_LIKELIHOOD -->
```excel
=EXTREME.GEV_LOG_LIKELIHOOD({12,15,11,18,25,14,30,16,13,22},15,5,0.1)
```

```text
-30.7861720871
```

- **Method:** Adds up the log density of each value.

### `GEV_SCORE`

**In plain words:** Tells you which way to move each parameter to fit your data better. A score of 0 means the fit is at its best point.

- **Call:** `=EXTREME.GEV_SCORE(data, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Nonempty finite range in data units, read row by row, in any order. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A block of numbers. It spills over several cells. Column in loc, scale, shape order; derivative units follow these parameters.

- **Errors:** `#NUM!` has this cause: An input is not finite, the data are empty, `scale` is 0 or below, or a value lies outside the range of the curve. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_SCORE -->
```excel
=EXTREME.GEV_SCORE({12,15,11,18,25,14,30,16,13,22},15,5,0.1)
```

```text
0.105387016160
-0.592370186142
0.404350011615
```

- **Method:** Takes the first derivatives of the GEV log-likelihood.

### `GEV_OBSERVED_INFORMATION`

**In plain words:** Tells you how sharply your data pin down the fit. A sharp peak means a small uncertainty.

- **Call:** `=EXTREME.GEV_OBSERVED_INFORMATION(data, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Nonempty finite range in data units, read row by row, in any order. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A block of numbers. It spills over several cells. Matrix in loc, scale, shape order; derivative units follow these parameters.

- **Errors:** `#NUM!` has this cause: An input is not finite, the data are empty, `scale` is 0 or below, or a value lies outside the range of the curve. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_OBSERVED_INFORMATION -->
```excel
=EXTREME.GEV_OBSERVED_INFORMATION({12,15,11,18,25,14,30,16,13,22},15,5,0.1)
```

```text
0.415402167133 | -0.133576796477 | -0.255409968797
-0.133576796477 | 0.300619260447 | 0.931932306648
-0.255409968797 | 0.931932306648 | 4.27486661238
```

- **Method:** Takes the negative second derivatives of the GEV log-likelihood.

### `GPD_LOG_LIKELIHOOD`

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

- **Call:** `=EXTREME.GPD_LOG_LIKELIHOOD(data, threshold, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Nonempty finite range in data units, read row by row, in any order. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite known threshold in data units; pass observations in original units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Sum of log densities, with densities in inverse data units.

- **Errors:** `#NUM!` has this cause: `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_LOG_LIKELIHOOD -->
```excel
=EXTREME.GPD_LOG_LIKELIHOOD({12,15,11,18,25,14,30,16,13,22},10,5,0.1)
```

```text
-31.1122395714
```

- **Method:** Adds up the log density of each value.

### `GPD_SCORE`

**In plain words:** Tells you which way to move the scale and shape to fit your data better. A score of 0 means the fit is at its best point.

- **Call:** `=EXTREME.GPD_SCORE(data, threshold, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Nonempty finite range in data units, read row by row, in any order. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite known threshold in data units; pass observations in original units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A block of numbers. It spills over several cells. Column in scale, shape order; derivative units follow these parameters.

- **Errors:** `#NUM!` has this cause: An input is not finite, the data are empty, `scale` is 0 or below, or a value lies outside the range of the curve. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_SCORE -->
```excel
=EXTREME.GPD_SCORE({12,15,11,18,25,14,30,16,13,22},10,5,0.1)
```

```text
0.716476653820
0.702171373477
```

- **Method:** Takes the first derivatives of the GPD log-likelihood.

### `GPD_OBSERVED_INFORMATION`

**In plain words:** Tells you how sharply your data pin down the fit. A sharp peak means a small uncertainty.

- **Call:** `=EXTREME.GPD_OBSERVED_INFORMATION(data, threshold, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Nonempty finite range in data units, read row by row, in any order. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite known threshold in data units; pass observations in original units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A block of numbers. It spills over several cells. Matrix in scale, shape order; derivative units follow these parameters.

- **Errors:** `#NUM!` has this cause: An input is not finite, the data are empty, `scale` is 0 or below, or a value lies outside the range of the curve. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_OBSERVED_INFORMATION -->
```excel
=EXTREME.GPD_OBSERVED_INFORMATION({12,15,11,18,25,14,30,16,13,22},10,5,0.1)
```

```text
0.589055066410 | 2.40725552515
2.40725552515 | 17.1568627492
```

- **Method:** Takes the negative second derivatives of the GPD log-likelihood.

### `GEV_R_LARGEST_LOG_LIKELIHOOD`

**In plain words:** Scores how well a GEV curve fits blocks that each hold their `r` largest values. It uses more of your data than the yearly maximum alone.

- **Call:** `=EXTREME.GEV_R_LARGEST_LOG_LIKELIHOOD(data, r, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Finite range in data units, descending within each block; length is a positive multiple of r. |
| `r` | number (one cell) | count | How many values each block holds. | Integer number of values per block, from 1 through 4294967295, unitless. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Sum of log densities, with densities in inverse data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, `r` is not a whole number of 1 or more, the number of values is not a multiple of `r`, a block is not in descending order, `scale` is 0 or below, or a value lies outside the range of the curve. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_R_LARGEST_LOG_LIKELIHOOD -->
```excel
=EXTREME.GEV_R_LARGEST_LOG_LIKELIHOOD({30,25;22,18;16,15},2,15,5,0.1)
```

```text
-18.5681696444
```

- **Method:** Sums the r-largest order statistics log-likelihood over the blocks.

### `POINT_PROCESS_LOG_LIKELIHOOD`

**In plain words:** Scores how well a curve fits the values that pass a threshold, counted over a known number of blocks.

- **Call:** `=EXTREME.POINT_PROCESS_LOG_LIKELIHOOD(data, threshold, blocks, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | Finite exceedances above threshold, in data units, row by row; may be empty. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite known threshold in data units; pass observations in original units. |
| `blocks` | number (one cell) | blocks | How many blocks the record covers. | Finite positive observation duration in blocks. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; observations must be inside the support for log densities. |

- **Result:** A number in one cell. Log-likelihood, with observations in data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, `blocks` or `scale` is 0 or below, or a value is not above the threshold. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: POINT_PROCESS_LOG_LIKELIHOOD -->
```excel
=EXTREME.POINT_PROCESS_LOG_LIKELIHOOD({18,25,30,22},15,10,15,5,0.1)
```

```text
-23.4115645594
```

- **Method:** Evaluates the point-process log-likelihood of the exceedances.

### `GPD_FIT_MLE`

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

- **Call:** `=EXTREME.GPD_FIT_MLE(data, threshold)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least three finite, nonconstant observations >= threshold, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite known threshold in data units; pass observations in original units. |

- **Result:** A block of numbers. It spills over several cells. Row [loc, scale, shape]; loc and scale in data units, shape unitless.

- **Errors:** `#NUM!` has this cause: `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_FIT_MLE -->
```excel
=EXTREME.GPD_FIT_MLE({12,15,11,18,25,14,30,16,13,22},10)
```

```text
10.0000000000 | 11.8977981749 | -0.508379229756
```

- **Method:** Maximum likelihood, with a numerical search.

### `GPD_PROFILE_LOG_LIKELIHOOD`

**In plain words:** Tells you the best scale, and the score it gives, when you fix the shape. Use it to see how the fit changes with the shape.

- **Call:** `=EXTREME.GPD_PROFILE_LOG_LIKELIHOOD(data, threshold, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least three finite, nonconstant observations >= threshold, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite known threshold in data units; pass observations in original units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; a finite profile requires shape > -1. |

- **Result:** A block of numbers. It spills over several cells. Column [scale_hat, log_likelihood]; scale in data units, log density sum.

- **Errors:** `#NUM!` has this cause: An input is not finite, there are fewer than 3 values, the values are all equal, a value is below the threshold, or `shape` is -1 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_PROFILE_LOG_LIKELIHOOD -->
```excel
=EXTREME.GPD_PROFILE_LOG_LIKELIHOOD({12,15,11,18,25,14,30,16,13,22},10,0.1)
```

```text
7.18888753795
-30.4893308846
```

- **Method:** Maximises the GPD log-likelihood over the scale at the fixed shape.

### `GPD_SHAPE_PROFILE_INTERVAL`

**In plain words:** Gives a low and a high value for the shape that your data cannot rule out.

- **Call:** `=EXTREME.GPD_SHAPE_PROFILE_INTERVAL(data, threshold, critical)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least three finite, nonconstant observations >= threshold, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite known threshold in data units; pass observations in original units. |
| `critical` | number (one cell) | none | The drop of the deviance that sets the interval. | Finite positive unitless likelihood-ratio deviance. |

- **Result:** A block of numbers. It spills over several cells. Column [lower, upper] of unitless shapes within [-0.99, 3].

- **Errors:** `#NUM!` has this cause: An input is not finite, there are fewer than 3 values, the values are all equal, a value is below the threshold, `critical` is 0 or below, or the search does not converge. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_SHAPE_PROFILE_INTERVAL -->
```excel
=EXTREME.GPD_SHAPE_PROFILE_INTERVAL({12,15,11,18,25,14,30,16,13,22},10,0.5)
```

```text
-0.870961224654
-0.197861032541
```

- **Method:** Finds the shape values where the profile likelihood drops by the `critical` deviance.

### `GEV_MEAN`

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

- **Call:** `=EXTREME.GEV_MEAN(loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; finite results require shape < 1. |

- **Result:** A number in one cell. Mean in data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_MEAN -->
```excel
=EXTREME.GEV_MEAN(10,2,0.1)
```

```text
11.3725740424
```

- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### `GEV_VARIANCE`

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

- **Call:** `=EXTREME.GEV_VARIANCE(loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; finite results require shape < 0.5. |

- **Result:** A number in one cell. Variance in squared data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_VARIANCE -->
```excel
=EXTREME.GEV_VARIANCE(10,2,0.1)
```

```text
8.90496429283
```

- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### `GEV_L_MOMENTS`

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

- **Call:** `=EXTREME.GEV_L_MOMENTS(loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; finite results require shape < 1. |

- **Result:** A block of numbers. It spills over several cells. Row [l1, l2, l3, t3]; first three in data units, t3 unitless.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_L_MOMENTS -->
```excel
=EXTREME.GEV_L_MOMENTS(10,2,0.1)
```

```text
11.3725740424 | 1.53398364234 | 0.361751343147 | 0.235824772288
```

- **Method:** Evaluates the closed formulas for the GEV L-moments.

### `GPD_MEAN`

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

- **Call:** `=EXTREME.GPD_MEAN(loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; finite results require shape < 1. |

- **Result:** A number in one cell. Mean in data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_MEAN -->
```excel
=EXTREME.GPD_MEAN(10,2,0.1)
```

```text
12.2222222222
```

- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### `GPD_VARIANCE`

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

- **Call:** `=EXTREME.GPD_VARIANCE(loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; finite results require shape < 0.5. |

- **Result:** A number in one cell. Variance in squared data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_VARIANCE -->
```excel
=EXTREME.GPD_VARIANCE(10,2,0.1)
```

```text
6.17283950617
```

- **Method:** Evaluates the closed formula for the GPD variance.

### `GPD_L_MOMENTS`

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

- **Call:** `=EXTREME.GPD_L_MOMENTS(loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite known threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; finite results require shape < 1. |

- **Result:** A block of numbers. It spills over several cells. Row [l1, l2, l3, t3]; first three in data units, t3 unitless.

- **Errors:** `#NUM!` has this cause: An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_L_MOMENTS -->
```excel
=EXTREME.GPD_L_MOMENTS(10,2,0.1)
```

```text
12.2222222222 | 1.16959064327 | 0.443637830208 | 0.379310344828
```

- **Method:** Evaluates the closed formulas for the GPD L-moments.

### `GEV_L_KURTOSIS`

**In plain words:** Tells you how heavy the tails of the GEV curve are, as one number with no unit.

- **Call:** `=EXTREME.GEV_L_KURTOSIS(shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape; finite results require shape < 1. |

- **Result:** A number in one cell. Unitless L-kurtosis.

- **Errors:** `#NUM!` has this cause: `shape` is not finite or is 1 or above. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_L_KURTOSIS -->
```excel
=EXTREME.GEV_L_KURTOSIS(0.1)
```

```text
0.179743451242
```

- **Method:** Evaluates the closed-form GEV L-kurtosis.

### `GPD_L_KURTOSIS`

**In plain words:** Tells you how heavy the tails of the GPD curve are, as one number with no unit.

- **Call:** `=EXTREME.GPD_L_KURTOSIS(shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape below 1. |

- **Result:** A number in one cell. Unitless L-kurtosis.

- **Errors:** `#NUM!` has this cause: `shape` is not finite or is 1 or above. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_L_KURTOSIS -->
```excel
=EXTREME.GPD_L_KURTOSIS(0.1)
```

```text
0.204244031830
```

- **Method:** Evaluates the closed-form GPD L-kurtosis.

### `GEV_RETURN_LEVEL`

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

- **Call:** `=EXTREME.GEV_RETURN_LEVEL(period, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | blocks | The return period. | Finite blocks > 1. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |

- **Result:** A number in one cell. Level in data units.

- **Errors:** `#NUM!` has this cause: `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_RETURN_LEVEL -->
```excel
=EXTREME.GEV_RETURN_LEVEL(100,10,2,0.1)
```

```text
21.6819524759
```

- **Method:** Takes the quantile at `1 - 1 / period`.

### `GEV_RETURN_LEVEL_GRADIENT`

**In plain words:** Tells you how much the return level changes when each parameter changes a little.

- **Call:** `=EXTREME.GEV_RETURN_LEVEL_GRADIENT(period, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | blocks | The return period. | Finite blocks > 1. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |

- **Result:** A block of numbers. It spills over several cells. Column in loc, scale, shape order; derivative units are 1, 1, data.

- **Errors:** `#NUM!` has this cause: An input is not finite, `period` is 1 or below, or `scale` is 0 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_RETURN_LEVEL_GRADIENT -->
```excel
=EXTREME.GEV_RETURN_LEVEL_GRADIENT(100,10,2,0.1)
```

```text
1.00000000000
5.84097623796
28.9221844256
```

- **Method:** Takes the derivatives of the GEV return level with respect to loc, scale and shape.

### `GEV_RETURN_LEVEL_VARIANCE`

**In plain words:** Tells you the uncertainty of the return level, as a variance, from the uncertainty of the fitted parameters.

- **Call:** `=EXTREME.GEV_RETURN_LEVEL_VARIANCE(period, loc, scale, shape, cov)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | blocks | The return period. | Finite blocks > 1. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |
| `cov` | range of numbers | parameter units squared | The 3 by 3 covariance of the fitted parameters. | Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units. |

- **Result:** A number in one cell. Variance in squared data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, `period` is 1 or below, `scale` is 0 or below, or `cov` is not a symmetric 3 by 3 range. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_RETURN_LEVEL_VARIANCE -->
```excel
=EXTREME.GEV_RETURN_LEVEL_VARIANCE(100,10,2,0.1,{4,0,0;0,1,0;0,0,0.01})
```

```text
46.4819309320
```

- **Method:** Applies the delta method to the return-level gradient and the covariance.

### `GEV_RETURN_LEVEL_INTERVAL`

**In plain words:** Gives a low and a high value around the return level. The number `z` sets the width.

- **Call:** `=EXTREME.GEV_RETURN_LEVEL_INTERVAL(period, loc, scale, shape, cov, z)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | blocks | The return period. | Finite blocks > 1. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |
| `cov` | range of numbers | parameter units squared | The 3 by 3 covariance of the fitted parameters. | Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units. |
| `z` | number (one cell) | none | The number of standard errors for the interval. | Finite positive unitless normal critical value. |

- **Result:** A block of numbers. It spills over several cells. Column [lower, upper], in data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, `period` is 1 or below, `scale` is 0 or below, `z` is 0 or below, or `cov` is not a symmetric 3 by 3 range. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_RETURN_LEVEL_INTERVAL -->
```excel
=EXTREME.GEV_RETURN_LEVEL_INTERVAL(100,10,2,0.1,{4,0,0;0,1,0;0,0,0.01},1.96)
```

```text
8.31913144636
35.0447735055
```

- **Method:** Adds and subtracts `z` standard errors from the return level (delta method).

### `GEV_RETURN_PERIOD`

**In plain words:** Tells you how many blocks pass, on average, before a level is passed once. It is the inverse of the return level.

- **Call:** `=EXTREME.GEV_RETURN_PERIOD(level, loc, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | number (one cell) | data unit | The level to look at. | Finite level in data units. |
| `loc` | number (one cell) | data unit | Where the curve sits. | Finite location in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |

- **Result:** A number in one cell. Return period in blocks.

- **Errors:** `#NUM!` has this cause: An input is not finite, `scale` is 0 or below, or the level has no finite return period. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_RETURN_PERIOD -->
```excel
=EXTREME.GEV_RETURN_PERIOD(22,10,2,0.1)
```

```text
110.451920689
```

- **Method:** Inverts the GEV return-level formula.

### `GPD_RETURN_LEVEL`

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

- **Call:** `=EXTREME.GPD_RETURN_LEVEL(period, rate, threshold, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | observations | The return period. | Finite observations > 0; period * rate >= 1. |
| `rate` | number (one cell) | none | The chance that one observation passes the threshold. | Finite unitless exceedance probability in (0, 1]. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |

- **Result:** A number in one cell. Level in data units.

- **Errors:** `#NUM!` has this cause: An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_RETURN_LEVEL -->
```excel
=EXTREME.GPD_RETURN_LEVEL(1000,0.1,10,2,0.1)
```

```text
21.6978638492
```

- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### `GPD_RETURN_LEVEL_GRADIENT`

**In plain words:** Tells you how much the return level changes when each parameter changes a little.

- **Call:** `=EXTREME.GPD_RETURN_LEVEL_GRADIENT(period, rate, threshold, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | observations | The return period. | Finite observations > 0; period * rate >= 1. |
| `rate` | number (one cell) | none | The chance that one observation passes the threshold. | Finite unitless exceedance probability in (0, 1]. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |

- **Result:** A block of numbers. It spills over several cells. Column in rate, scale, shape order; derivative units are data, 1, data.

- **Errors:** `#NUM!` has this cause: An input is not finite, `period` times `rate` is below 1, `rate` is not in (0, 1], or `scale` is 0 or below. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_RETURN_LEVEL_GRADIENT -->
```excel
=EXTREME.GPD_RETURN_LEVEL_GRADIENT(1000,0.1,10,2,0.1)
```

```text
31.6978638492
5.84893192461
28.9954190657
```

- **Method:** Takes the derivatives of the GPD return level with respect to rate, scale and shape.

### `GPD_RETURN_LEVEL_VARIANCE`

**In plain words:** Tells you the uncertainty of the return level, as a variance, from the uncertainty of the fitted parameters.

- **Call:** `=EXTREME.GPD_RETURN_LEVEL_VARIANCE(period, rate, threshold, scale, shape, cov)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | observations | The return period. | Finite observations > 0; period * rate >= 1. |
| `rate` | number (one cell) | none | The chance that one observation passes the threshold. | Finite unitless exceedance probability in (0, 1]. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |
| `cov` | range of numbers | parameter units squared | The 3 by 3 covariance of the fitted parameters. | Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units. |

- **Result:** A number in one cell. Variance in squared data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, `period` times `rate` is below 1, `scale` is 0 or below, or `cov` is not a symmetric 3 by 3 range. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_RETURN_LEVEL_VARIANCE -->
```excel
=EXTREME.GPD_RETURN_LEVEL_VARIANCE(1000,0.1,10,2,0.1,{4,0,0;0,1,0;0,0,0.01})
```

```text
4061.63563834
```

- **Method:** Applies the delta method to the return-level gradient and the covariance.

### `GPD_RETURN_LEVEL_INTERVAL`

**In plain words:** Gives a low and a high value around the return level. The number `z` sets the width.

- **Call:** `=EXTREME.GPD_RETURN_LEVEL_INTERVAL(period, rate, threshold, scale, shape, cov, z)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | number (one cell) | observations | The return period. | Finite observations > 0; period * rate >= 1. |
| `rate` | number (one cell) | none | The chance that one observation passes the threshold. | Finite unitless exceedance probability in (0, 1]. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |
| `cov` | range of numbers | parameter units squared | The 3 by 3 covariance of the fitted parameters. | Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units. |
| `z` | number (one cell) | none | The number of standard errors for the interval. | Finite positive unitless normal critical value. |

- **Result:** A block of numbers. It spills over several cells. Column [lower, upper], in data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, `period` times `rate` is below 1, `scale` is 0 or below, `z` is 0 or below, or `cov` is not a symmetric 3 by 3 range. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_RETURN_LEVEL_INTERVAL -->
```excel
=EXTREME.GPD_RETURN_LEVEL_INTERVAL(1000,0.1,10,2,0.1,{4,0,0;0,1,0;0,0,0.01},1.96)
```

```text
-103.214823530
146.610551228
```

- **Method:** Adds and subtracts `z` standard errors from the return level (delta method).

### `GPD_RETURN_PERIOD`

**In plain words:** Tells you how many observations pass, on average, before a level is passed once. It is the inverse of the return level.

- **Call:** `=EXTREME.GPD_RETURN_PERIOD(level, rate, threshold, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | number (one cell) | data unit | The level to look at. | Finite level in data units; at least threshold. |
| `rate` | number (one cell) | none | The chance that one observation passes the threshold. | Finite unitless exceedance probability in (0, 1]. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape. |

- **Result:** A number in one cell. Return period in observations.

- **Errors:** `#NUM!` has this cause: An input is not finite, `rate` is not in (0, 1], `scale` is 0 or below, or `level` is below the threshold. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_RETURN_PERIOD -->
```excel
=EXTREME.GPD_RETURN_PERIOD(22,0.1,10,2,0.1)
```

```text
1099.51162778
```

- **Method:** Inverts the GPD return-level formula.

### `SAMPLE_L_MOMENTS`

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

- **Call:** `=EXTREME.SAMPLE_L_MOMENTS(data)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 3 finite ascending values with positive L2, in data units, row by row. |

- **Result:** A block of numbers. It spills over several cells. Row [l1, l2, l3, t3]; l1, l2, l3 in data units; t3 unitless.

- **Errors:** `#NUM!` has this cause: `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: SAMPLE_L_MOMENTS -->
```excel
=EXTREME.SAMPLE_L_MOMENTS({11,12,13,14,15,16,18,22,25,30})
```

```text
17.6000000000 | 3.55555555556 | 1.08333333333 | 0.304687500000
```

- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### `GEV_FIT_PWM`

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

- **Call:** `=EXTREME.GEV_FIT_PWM(data)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 3 finite ascending values with positive L2, in data units, row by row. |

- **Result:** A block of numbers. It spills over several cells. Row [loc, scale, shape]; loc and scale in data units; shape unitless.

- **Errors:** `#NUM!` has this cause: `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_FIT_PWM -->
```excel
=EXTREME.GEV_FIT_PWM({11,12,13,14,15,16,18,22,25,30})
```

```text
14.2280202042 | 4.11073733225 | 0.199428934604
```

- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### `GPD_FIT_PWM`

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

- **Call:** `=EXTREME.GPD_FIT_PWM(data, threshold)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 3 finite ascending values >= threshold with positive L2, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |

- **Result:** A block of numbers. It spills over several cells. Row [loc, scale, shape]; loc and scale in data units; shape unitless.

- **Errors:** `#NUM!` has this cause: `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_FIT_PWM -->
```excel
=EXTREME.GPD_FIT_PWM({11,12,13,14,15,16,18,22,25,30},10)
```

```text
10.0000000000 | 8.64500000000 | -0.137500000000
```

- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### `GEV_FIT_MLE`

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

- **Call:** `=EXTREME.GEV_FIT_MLE(data)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 3 finite nonconstant values in any order, in data units, row by row. |

- **Result:** A block of numbers. It spills over several cells. Row [loc, scale, shape]; loc and scale in data units; shape unitless.

- **Errors:** `#NUM!` has this cause: `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GEV_FIT_MLE -->
```excel
=EXTREME.GEV_FIT_MLE({12,15,11,18,25,14,30,16,13,22})
```

```text
14.1880433212 | 3.39389449483 | 0.382156214836
```

- **Method:** Maximum likelihood, with a numerical search.

### `RUNS_CLUSTER_COUNT`

**In plain words:** Counts the groups of high values in a time series. A group ends after `run` values below the threshold.

- **Call:** `=EXTREME.RUNS_CLUSTER_COUNT(data, threshold, run)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 2 finite values in time order, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `run` | number (one cell) | count | How many values below the threshold end a group. | Integer non-exceedance count in [1, 4294967295]. |

- **Result:** A number in one cell. Unitless cluster count; zero without exceedances.

- **Errors:** `#NUM!` has this cause: An input is not finite, there are fewer than 2 values, or `run` is not a whole number of 1 or more. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: RUNS_CLUSTER_COUNT -->
```excel
=EXTREME.RUNS_CLUSTER_COUNT({3,18,5,2,25,4,30,1,19,6},15,2)
```

```text
2.00000000000
```

- **Method:** Applies the runs declustering rule to the exceedances.

### `RUNS_EXTREMAL_INDEX`

**In plain words:** Tells you how much high values come in groups. 1 means they come alone. A smaller number means long groups.

- **Call:** `=EXTREME.RUNS_EXTREMAL_INDEX(data, threshold, run)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 2 finite values in time order, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `run` | number (one cell) | count | How many values below the threshold end a group. | Integer non-exceedance count in [1, 4294967295]. |

- **Result:** A number in one cell. Unitless index in (0, 1].

- **Errors:** `#NUM!` has this cause: An input is not finite, there are fewer than 2 values, `run` is not a whole number of 1 or more, or no value is above the threshold. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: RUNS_EXTREMAL_INDEX -->
```excel
=EXTREME.RUNS_EXTREMAL_INDEX({3,18,5,2,25,4,30,1,19,6},15,2)
```

```text
0.500000000000
```

- **Method:** Divides the runs cluster count by the number of exceedances.

### `INTERVALS_EXTREMAL_INDEX`

**In plain words:** Tells you how much high values come in groups, from the gaps between them. 1 means they come alone.

- **Call:** `=EXTREME.INTERVALS_EXTREMAL_INDEX(data, threshold)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 2 finite values in time order, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |

- **Result:** A number in one cell. Unitless index at most 1; requires two exceedances.

- **Errors:** `#NUM!` has this cause: An input is not finite, there are fewer than 2 values, or no value is above the threshold. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: INTERVALS_EXTREMAL_INDEX -->
```excel
=EXTREME.INTERVALS_EXTREMAL_INDEX({3,18,5,2,25,4,30,1,19,6},15)
```

```text
1.00000000000
```

- **Method:** Uses the intervals estimator of the extremal index on the gaps between exceedances.

### `MEAN_EXCESS`

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

- **Call:** `=EXTREME.MEAN_EXCESS(data, threshold)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 1 finite value in any order, in data units, row by row. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |

- **Result:** A number in one cell. Mean strict excess in data units.

- **Errors:** `#NUM!` has this cause: `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: MEAN_EXCESS -->
```excel
=EXTREME.MEAN_EXCESS({12,15,11,18,25,14,30,16,13,22},15)
```

```text
7.20000000000
```

- **Method:** Averages `x - threshold` over the values above the threshold.

### `HILL_ESTIMATOR`

**In plain words:** Estimates how heavy the upper tail is, from the `k` largest values. It works for heavy tails with positive values.

- **Call:** `=EXTREME.HILL_ESTIMATOR(data, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 2 finite ascending values, in data units, row by row. |
| `k` | number (one cell) | count | How many of the largest values to use. | Integer tail count, 1 <= k < data length; at most 4294967295. |

- **Result:** A number in one cell. Unitless tail index; requires a positive tail threshold.

- **Errors:** `#NUM!` has this cause: An input is not finite, `k` is not in 1 to the length minus 1, the data are not in ascending order, or the tail values are not positive. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: HILL_ESTIMATOR -->
```excel
=EXTREME.HILL_ESTIMATOR({11,12,13,14,15,16,18,22,25,30},3)
```

```text
0.346666795400
```

- **Method:** Averages the log-ratios of the `k` largest values to the next one (Hill estimator).

### `MOMENT_ESTIMATOR`

**In plain words:** Estimates the tail shape from the `k` largest values. It works for light and heavy tails.

- **Call:** `=EXTREME.MOMENT_ESTIMATOR(data, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 2 finite ascending values, in data units, row by row. |
| `k` | number (one cell) | count | How many of the largest values to use. | Integer tail count, 1 <= k < data length; at most 4294967295. |

- **Result:** A number in one cell. Unitless tail index; requires positive threshold and nondegenerate log moments.

- **Errors:** `#NUM!` has this cause: An input is not finite, `k` is not in 1 to the length minus 1, the data are not in ascending order, or the tail values are not positive. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: MOMENT_ESTIMATOR -->
```excel
=EXTREME.MOMENT_ESTIMATOR({11,12,13,14,15,16,18,22,25,30},3)
```

```text
-2.86307112096
```

- **Method:** Combines two moments of the log-ratios of the `k` largest values (moment estimator).

### `PICKANDS_ESTIMATOR`

**In plain words:** Estimates the tail shape from spaced values of the upper tail. It works for any tail, with less precision.

- **Call:** `=EXTREME.PICKANDS_ESTIMATOR(data, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | range of numbers | data unit | Your sample, as a cell range or array. | At least 4 finite ascending values, in data units, row by row. |
| `k` | number (one cell) | count | How many of the largest values to use. | Integer tail count >= 1, 4k <= data length; at most 4294967295. |

- **Result:** A number in one cell. Unitless tail index; requires positive adjacent rank gaps.

- **Errors:** `#NUM!` has this cause: An input is not finite, `k` is below 1, `4k` is more than the length, or the data are not in ascending order. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: PICKANDS_ESTIMATOR -->
```excel
=EXTREME.PICKANDS_ESTIMATOR({11,12,13,14,15,16,18,22,25,30},2)
```

```text
0.485426827170
```

- **Method:** Uses the log-ratio of the spacings of the order statistics at k, 2k and 4k (Pickands estimator).

### `GPD_MEAN_EXCESS`

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

- **Call:** `=EXTREME.GPD_MEAN_EXCESS(level, threshold, scale, shape)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | number (one cell) | data unit | The level to look at. | Finite level >= threshold, below the upper endpoint, in data units. |
| `threshold` | number (one cell) | data unit | The level above which a value counts as extreme. | Finite threshold in data units. |
| `scale` | number (one cell) | data unit | How wide the curve is. | Finite positive scale in data units. |
| `shape` | number (one cell) | none | How heavy the tail is. | Finite unitless shape below 1. |

- **Result:** A number in one cell. Mean excess in data units.

- **Errors:** `#NUM!` has this cause: An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`. The hover message names the input. `#VALUE!` when a range has the wrong size or a fit does not converge. Correct the input and enter the formula again.

- **Example:** the array constant stands for a cell range.

<!-- example: GPD_MEAN_EXCESS -->
```excel
=EXTREME.GPD_MEAN_EXCESS(20,10,2,0.1)
```

```text
3.33333333333
```

- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

## Uncertainty

Existing formulas do not change. `=EXTREME.GEV_RETURN_LEVEL(100, 10, 2, 0.1)` gives the same number as before.

Some inputs come from measurements. For each function that has an uncertain form, add `_U` to the name. The arguments are the same inputs in the same order. Then add one standard deviation for each input, in the same order. The same name cannot work, because a cell holds one number. The `_U` function gives a row of three cells: value, std_dev and note.

| Plain formula | Uncertain formula |
| --- | --- |
| `=EXTREME.GEV_RETURN_LEVEL(100, 10, 2, 0.1)` | `=EXTREME.GEV_RETURN_LEVEL_U(100, 10, 2, 0.1, 0, 0.5, 0.2, 0)` |
| 21.681952475926458 | 21.681952475926458 \| 1.270700647870317 \| (empty) |

- The value is the same as the plain result, bit for bit.
- An empty standard deviation cell counts as 0, which means an exact input. If all inputs are exact, std_dev is 0.
- The std_dev has the unit of its input. For a temperature it is a difference.
- The inputs are independent of each other.
- The note cell is empty. It holds `near_limit: shape` when the input `shape`, plus or minus 2 standard deviations, leaves its range. The result is complete. The nominal value must still be in the range.
- A function with three results (`GEV_L_MOMENTS_U`, `GPD_L_MOMENTS_U`, `GEV_RETURN_LEVEL_GRADIENT_U`, `GPD_RETURN_LEVEL_GRADIENT_U`) gives three rows. A result that cannot be given has `#N/A` in the first two cells and the reason in the note cell. A function with one result gives an error in that case.
- A negative, infinite or NaN standard deviation gives the error that the add-in uses for bad input. The text names `stdDev`.
- Every function that the library marks in scope has a `_U` form. No in-scope function is missing from Excel.

| Function | What it gives |
| --- | --- |
| `EXTREME.GEV_CDF_U` | `EXTREME.GEV_CDF` with standard deviations. |
| `EXTREME.GEV_L_KURTOSIS_U` | `EXTREME.GEV_L_KURTOSIS` with standard deviations. |
| `EXTREME.GEV_L_MOMENTS_U` | `EXTREME.GEV_L_MOMENTS` with standard deviations. |
| `EXTREME.GEV_LN_PDF_U` | `EXTREME.GEV_LN_PDF` with standard deviations. |
| `EXTREME.GEV_MEAN_U` | `EXTREME.GEV_MEAN` with standard deviations. |
| `EXTREME.GEV_PDF_U` | `EXTREME.GEV_PDF` with standard deviations. |
| `EXTREME.GEV_QUANTILE_U` | `EXTREME.GEV_QUANTILE` with standard deviations. |
| `EXTREME.GEV_RETURN_LEVEL_U` | `EXTREME.GEV_RETURN_LEVEL` with standard deviations. |
| `EXTREME.GEV_RETURN_LEVEL_GRADIENT_U` | `EXTREME.GEV_RETURN_LEVEL_GRADIENT` with standard deviations. |
| `EXTREME.GEV_RETURN_PERIOD_U` | `EXTREME.GEV_RETURN_PERIOD` with standard deviations. |
| `EXTREME.GEV_SF_U` | `EXTREME.GEV_SF` with standard deviations. |
| `EXTREME.GEV_VARIANCE_U` | `EXTREME.GEV_VARIANCE` with standard deviations. |
| `EXTREME.GPD_CDF_U` | `EXTREME.GPD_CDF` with standard deviations. |
| `EXTREME.GPD_L_KURTOSIS_U` | `EXTREME.GPD_L_KURTOSIS` with standard deviations. |
| `EXTREME.GPD_L_MOMENTS_U` | `EXTREME.GPD_L_MOMENTS` with standard deviations. |
| `EXTREME.GPD_LN_PDF_U` | `EXTREME.GPD_LN_PDF` with standard deviations. |
| `EXTREME.GPD_MEAN_U` | `EXTREME.GPD_MEAN` with standard deviations. |
| `EXTREME.GPD_MEAN_EXCESS_U` | `EXTREME.GPD_MEAN_EXCESS` with standard deviations. |
| `EXTREME.GPD_PDF_U` | `EXTREME.GPD_PDF` with standard deviations. |
| `EXTREME.GPD_QUANTILE_U` | `EXTREME.GPD_QUANTILE` with standard deviations. |
| `EXTREME.GPD_RETURN_LEVEL_U` | `EXTREME.GPD_RETURN_LEVEL` with standard deviations. |
| `EXTREME.GPD_RETURN_LEVEL_GRADIENT_U` | `EXTREME.GPD_RETURN_LEVEL_GRADIENT` with standard deviations. |
| `EXTREME.GPD_RETURN_PERIOD_U` | `EXTREME.GPD_RETURN_PERIOD` with standard deviations. |
| `EXTREME.GPD_SF_U` | `EXTREME.GPD_SF` with standard deviations. |
| `EXTREME.GPD_VARIANCE_U` | `EXTREME.GPD_VARIANCE` with standard deviations. |

## Errors

| Condition | Excel cell | Hover message |
| --- | --- | --- |
| The input is wrong or has no finite value (for example a negative scale, a divergent moment, an overflow or an unbounded end) | `#NUM!` | The input name, then the reason. |
| Any other error, such as a fit that does not converge or a range of the wrong size | `#VALUE!` | The input name when known, then the reason. |

A negative scale gives `#NUM!` with the message `scale: must be finite and greater than 0`. A covariance range of the wrong size gives `#VALUE!` with the message `cov: must be a 3 by 3 range`. Move the pointer over the cell to see the message.

## Number types

Excel gives the library double precision (`f64`) numbers. Single precision (`f32`) is not available in Excel.

## Accuracy

The library was compared with independent reference values computed with mpmath at 60 digits. Sample L-moments were compared with exact rational arithmetic. The [validation report](https://github.com/ricemath/ricemath-extreme/blob/main/docs/validation-report.json) covers 27 functions of the Rust core, in double and single precision. It lists the largest measured difference of each function. In every compared row the result stayed inside its allowed error. These are measured results, not limits for all inputs. A test also checks that the Excel code gives the numbers on this page.

## Release notes

Newest first. Only the changes that you can see in Excel are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md).

- No release of the Excel add-in or the XLL exists. Both are built from a checkout of this repository.
- The Rust core, crate `ricemath-extreme` 0.1.1 (2026-12-08), is the code that the add-in calls. It has the same functions as 0.1.0.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-extreme/issues).

## Technical notes

### Status

The add-in is implemented and private. Nothing is published to AppSource or npm. The native Windows [Excel XLL chain](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel-xll.md) follows this Office.js chain. This add-in calls the [WebAssembly wrapper](https://github.com/ricemath/ricemath-extreme/blob/main/docs/wasm.md) and needs Excel custom functions and shared runtime support. Node checks do not prove host compatibility.

### Function index with Rust names

All inputs must be finite numbers. `U` is the unit of your data. The library does not convert units. The shape (`xi`) has no unit. A positive shape means a heavy upper tail. At shape 0, GEV is the Gumbel curve and GPD is the exponential curve. A range is read row by row. The library does not sort it and does not subtract the threshold. Functions on sorted data need ascending order. Functions on time series need time order. Tail estimators need positive tail values and tail gaps that are not all equal.

| Excel name | Arguments, units and ranges (in order) | Rust function |
| --- | --- | --- |
| `EXTREME.GEV_PDF` | `x`: Finite observation, in data units; density is zero outside the support; `loc`: Finite location, in data units; `scale`: Finite positive scale, in data units; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_pdf` |
| `EXTREME.GEV_LN_PDF` | `x`: Finite observation, in data units; requires x inside the support; `loc`: Finite location, in data units; `scale`: Finite positive scale, in data units; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_ln_pdf` |
| `EXTREME.GEV_CDF` | `x`: Finite observation, in data units; probability is zero or one outside the support; `loc`: Finite location, in data units; `scale`: Finite positive scale, in data units; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_cdf` |
| `EXTREME.GEV_SF` | `x`: Finite observation, in data units; probability is zero or one outside the support; `loc`: Finite location, in data units; `scale`: Finite positive scale, in data units; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_sf` |
| `EXTREME.GEV_QUANTILE` | `p`: Finite unitless probability in [0, 1]; endpoints require finite support ends; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; p = 0 requires shape > 0, and p = 1 requires shape < 0. | `gev_quantile` |
| `EXTREME.GPD_PDF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0; `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_pdf` |
| `EXTREME.GPD_LN_PDF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0; `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_ln_pdf` |
| `EXTREME.GPD_CDF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0; `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_cdf` |
| `EXTREME.GPD_SF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0; `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_sf` |
| `EXTREME.GPD_QUANTILE` | `p`: Finite unitless probability in [0, 1]; p = 0 returns loc; `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; p = 1 requires shape < 0 for a finite upper end. | `gpd_quantile` |
| `EXTREME.GEV_LOG_LIKELIHOOD` | `data`: Nonempty finite range in data units, read row by row, in any order; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_log_likelihood` |
| `EXTREME.GEV_SCORE` | `data`: Nonempty finite range in data units, read row by row, in any order; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_score` |
| `EXTREME.GEV_OBSERVED_INFORMATION` | `data`: Nonempty finite range in data units, read row by row, in any order; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_observed_information` |
| `EXTREME.GPD_LOG_LIKELIHOOD` | `data`: Nonempty finite range in data units, read row by row, in any order; `threshold`: Finite known threshold in data units; pass observations in original units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_log_likelihood` |
| `EXTREME.GPD_SCORE` | `data`: Nonempty finite range in data units, read row by row, in any order; `threshold`: Finite known threshold in data units; pass observations in original units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_score` |
| `EXTREME.GPD_OBSERVED_INFORMATION` | `data`: Nonempty finite range in data units, read row by row, in any order; `threshold`: Finite known threshold in data units; pass observations in original units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_observed_information` |
| `EXTREME.GEV_R_LARGEST_LOG_LIKELIHOOD` | `data`: Finite range in data units, descending within each block; length is a positive multiple of r; `r`: Integer number of values per block, from 1 through 4294967295, unitless; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_r_largest_log_likelihood` |
| `EXTREME.POINT_PROCESS_LOG_LIKELIHOOD` | `data`: Finite exceedances above threshold, in data units, row by row; may be empty; `threshold`: Finite known threshold in data units; pass observations in original units; `blocks`: Finite positive observation duration in blocks; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `point_process_log_likelihood` |
| `EXTREME.GPD_FIT_MLE` | `data`: At least three finite, nonconstant observations >= threshold, in data units, row by row; `threshold`: Finite known threshold in data units; pass observations in original units. | `gpd_fit_mle` |
| `EXTREME.GPD_PROFILE_LOG_LIKELIHOOD` | `data`: At least three finite, nonconstant observations >= threshold, in data units, row by row; `threshold`: Finite known threshold in data units; pass observations in original units; `shape`: Finite unitless shape; a finite profile requires shape > -1. | `gpd_profile_log_likelihood` |
| `EXTREME.GPD_SHAPE_PROFILE_INTERVAL` | `data`: At least three finite, nonconstant observations >= threshold, in data units, row by row; `threshold`: Finite known threshold in data units; pass observations in original units; `critical`: Finite positive unitless likelihood-ratio deviance. | `gpd_shape_profile_interval` |
| `EXTREME.GEV_MEAN` | `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; finite results require shape < 1. | `gev_mean` |
| `EXTREME.GEV_VARIANCE` | `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; finite results require shape < 0.5. | `gev_variance` |
| `EXTREME.GEV_L_MOMENTS` | `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; finite results require shape < 1. | `gev_l_moments` |
| `EXTREME.GPD_MEAN` | `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; finite results require shape < 1. | `gpd_mean` |
| `EXTREME.GPD_VARIANCE` | `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; finite results require shape < 0.5. | `gpd_variance` |
| `EXTREME.GPD_L_MOMENTS` | `loc`: Finite known threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; finite results require shape < 1. | `gpd_l_moments` |
| `EXTREME.GEV_L_KURTOSIS` | `shape`: Finite unitless shape; finite results require shape < 1. | `gev_l_kurtosis` |
| `EXTREME.GPD_L_KURTOSIS` | `shape`: Finite unitless shape below 1. | `gpd_l_kurtosis` |
| `EXTREME.GEV_RETURN_LEVEL` | `period`: Finite blocks > 1; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape. | `gev_return_level` |
| `EXTREME.GEV_RETURN_LEVEL_GRADIENT` | `period`: Finite blocks > 1; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape. | `gev_return_level_gradient` |
| `EXTREME.GEV_RETURN_LEVEL_VARIANCE` | `period`: Finite blocks > 1; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; `cov`: Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units. | `gev_return_level_variance` |
| `EXTREME.GEV_RETURN_LEVEL_INTERVAL` | `period`: Finite blocks > 1; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; `cov`: Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units; `z`: Finite positive unitless normal critical value. | `gev_return_level_interval` |
| `EXTREME.GEV_RETURN_PERIOD` | `level`: Finite level in data units; `loc`: Finite location in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape. | `gev_return_period` |
| `EXTREME.GPD_RETURN_LEVEL` | `period`: Finite observations > 0; period * rate >= 1; `rate`: Finite unitless exceedance probability in (0, 1]; `threshold`: Finite threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape. | `gpd_return_level` |
| `EXTREME.GPD_RETURN_LEVEL_GRADIENT` | `period`: Finite observations > 0; period * rate >= 1; `rate`: Finite unitless exceedance probability in (0, 1]; `threshold`: Finite threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape. | `gpd_return_level_gradient` |
| `EXTREME.GPD_RETURN_LEVEL_VARIANCE` | `period`: Finite observations > 0; period * rate >= 1; `rate`: Finite unitless exceedance probability in (0, 1]; `threshold`: Finite threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; `cov`: Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units. | `gpd_return_level_variance` |
| `EXTREME.GPD_RETURN_LEVEL_INTERVAL` | `period`: Finite observations > 0; period * rate >= 1; `rate`: Finite unitless exceedance probability in (0, 1]; `threshold`: Finite threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape; `cov`: Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units; `z`: Finite positive unitless normal critical value. | `gpd_return_level_interval` |
| `EXTREME.GPD_RETURN_PERIOD` | `level`: Finite level in data units; at least threshold; `rate`: Finite unitless exceedance probability in (0, 1]; `threshold`: Finite threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape. | `gpd_return_period` |
| `EXTREME.SAMPLE_L_MOMENTS` | `data`: At least 3 finite ascending values with positive L2, in data units, row by row. | `sample_l_moments` |
| `EXTREME.GEV_FIT_PWM` | `data`: At least 3 finite ascending values with positive L2, in data units, row by row. | `gev_fit_pwm` |
| `EXTREME.GPD_FIT_PWM` | `data`: At least 3 finite ascending values >= threshold with positive L2, in data units, row by row; `threshold`: Finite threshold in data units. | `gpd_fit_pwm` |
| `EXTREME.GEV_FIT_MLE` | `data`: At least 3 finite nonconstant values in any order, in data units, row by row. | `gev_fit_mle` |
| `EXTREME.RUNS_CLUSTER_COUNT` | `data`: At least 2 finite values in time order, in data units, row by row; `threshold`: Finite threshold in data units; `run`: Integer non-exceedance count in [1, 4294967295]. | `runs_cluster_count` |
| `EXTREME.RUNS_EXTREMAL_INDEX` | `data`: At least 2 finite values in time order, in data units, row by row; `threshold`: Finite threshold in data units; `run`: Integer non-exceedance count in [1, 4294967295]. | `runs_extremal_index` |
| `EXTREME.INTERVALS_EXTREMAL_INDEX` | `data`: At least 2 finite values in time order, in data units, row by row; `threshold`: Finite threshold in data units. | `intervals_extremal_index` |
| `EXTREME.MEAN_EXCESS` | `data`: At least 1 finite value in any order, in data units, row by row; `threshold`: Finite threshold in data units. | `mean_excess` |
| `EXTREME.HILL_ESTIMATOR` | `data`: At least 2 finite ascending values, in data units, row by row; `k`: Integer tail count, 1 <= k < data length; at most 4294967295. | `hill_estimator` |
| `EXTREME.MOMENT_ESTIMATOR` | `data`: At least 2 finite ascending values, in data units, row by row; `k`: Integer tail count, 1 <= k < data length; at most 4294967295. | `moment_estimator` |
| `EXTREME.PICKANDS_ESTIMATOR` | `data`: At least 4 finite ascending values, in data units, row by row; `k`: Integer tail count >= 1, 4k <= data length; at most 4294967295. | `pickands_estimator` |
| `EXTREME.GPD_MEAN_EXCESS` | `level`: Finite level >= threshold, below the upper endpoint, in data units; `threshold`: Finite threshold in data units; `scale`: Finite positive scale in data units; `shape`: Finite unitless shape below 1. | `gpd_mean_excess` |

### How it works

The manifest selects [functions.html](https://github.com/ricemath/ricemath-extreme/blob/main/excel/src/functions.html), a shared runtime page that loads Office.js and the compiled `excel/src/register.js`. After `Office.onReady`, registration fetches the wasm module, loads the wrapper, calls `setEngine`, installs the error factory and associates every function id. Rust runs in wasm and uses `libm`. `excel/tools/addin.mjs` generates [functions.json](https://github.com/ricemath/ricemath-extreme/blob/main/excel/generated/functions.json) from the `@customfunction`, `@param` and `@returns` JSDoc. Do not edit that file by hand. The build writes the manifest, the page, the metadata, the compiled TypeScript, the wrapper and the wasm module. The adapter uses `f64`, flattens ranges and converts result structures. There is no runtime npm dependency.

### Build and sideload

These are owner steps. The gate does not run them. Use a supported Excel host, Node 22 or later with TypeScript stripping, and the Rust wasm target. From the repository root:

```sh
rustup target add wasm32-unknown-unknown
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm target/wasm/ricemath_extreme_wasm.wasm
node excel/tools/addin.mjs build target/excel/dist
```

Serve the whole `target/excel/dist` folder over HTTPS on `localhost:3000` with a certificate that Excel trusts. The URLs in [manifest.xml](https://github.com/ricemath/ricemath-extreme/blob/main/excel/manifest.xml) are local sideloading placeholders, not deployed addresses.

In Excel, use **Insert > Add-ins > Upload My Add-in**, select `target/excel/dist/manifest.xml`, then enter `=EXTREME.GEV_CDF(0,0,1,0)`. Host and account policies can decide whether upload is available.

Online manifest validation is a separate owner check. The gate does not run it:

```sh
office-addin-manifest validate target/excel/dist/manifest.xml
```

### Lint and tests

The owner installs the host JavaScript tools outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` selects another host tool prefix. The gate never runs `npm install`. TypeScript is erasable and strictly typed. Lint exceptions use `// eslint-disable-next-line <rule> -- <reason>` on the smallest necessary line.

Run the declared project gate from the checkout:

```sh
nice -n 10 tools/gate.sh
```

The Excel gate steps check the generated metadata, `tsc --strict --noEmit`, strict typescript-eslint, `prettier --check`, the manifest, the Node tests and the add-in build. Success ends with `GATE GREEN`. Every `excel/tests/*.test.ts` runs: native f64 replay, ranges, spill layouts, errors, metadata, manifest and documentation. Focused checks need wasm but no Excel:

```sh
RICEMATH_EXTREME_WASM="$PWD/target/wasm/ricemath_extreme_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

Documentation tests take less than one minute.


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
