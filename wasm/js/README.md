# @ricemath/extreme, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

This package runs the library in JavaScript and TypeScript, in Node and in the browser. It has the types for TypeScript. It works with `f64` (double precision) and `f32` (single precision) numbers.

## Install

```sh
npm install @ricemath/extreme
```

- Use Node 22 or later, or a browser that runs WebAssembly.
- The package runs on every platform that has Node 22 or a modern browser. It has no native part.
- The package is an ES module only. It has no dependencies.
- The package includes the TypeScript types (`extreme.d.ts`).
- The package is on npm.

Import it like this:

```js
import {load, ExtremeError, STATUS} from "@ricemath/extreme";
```

## Quick start

This program loads the module in Node and prints three results.

```js
import {load} from "@ricemath/extreme";

const m = await load();
console.log(m.f64.gevCdf(0.4, 0.2, 1.3, 0.1));
console.log(m.f64.gevReturnLevel(100, 10, 2, 0.1));
const fit = m.f64.gevFitPwm([2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]);
console.log(fit.loc, fit.scale, fit.shape);
// > 0.42383591205356347
// > 21.681952475926458
// > 3.5456565186428777 1.4259058761408114 -0.1918266079617189
```

Data for a fit must be in ascending order.

This program shows an error. The scale is below 0, so the call throws `ExtremeError`.

```js
import {load, ExtremeError} from "@ricemath/extreme";

const m = await load();
try {
  m.f64.gevPdf(0.4, 0.2, -1, 0.1);
} catch (e) {
  console.log(e instanceof ExtremeError, e.code, e.status, e.input);
}
// > true invalid_input 769 scale
```

### Browser

With no argument, `load()` fetches `ricemath_extreme.wasm` from the URL next to `extreme.js`. When a bundler moves the .wasm file, pass the bytes or a compiled `WebAssembly.Module`.

```js
import {load} from "@ricemath/extreme";

const bytes = await (await fetch("/assets/ricemath_extreme.wasm")).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.gevCdf(0.4, 0.2, 1.3, 0.1));
```

The browser block prints the same number as the Node program above.

### Measured inputs

A call with plain numbers gives one number. Use it as before:

```js
console.log(m.f64.gevReturnLevel(100, 10, 2, 0.1));
// > 21.681952475926458
```

When some inputs come from measurements, pass `{ value, stdDev }` records in place of those numbers, in the same argument order. A plain number stays exact. Every record is independent of the others. The call gives `value`, `stdDev` and `gradient`:

```js
const r = m.f64.gevReturnLevel(100, { value: 10, stdDev: 0.5 }, { value: 2, stdDev: 0.2 }, 0.1);
console.log(r.value, r.stdDev);
console.log(r.gradient);
// > 21.681952475926458 1.270700647870317
// > [ 0.0318416943118934, 1, 5.840976237963229, 28.922184425640857 ]
```

- Plain calls do not change: the same signatures, errors, return types and result bits.
- `r.value` is the plain result. `r.gradient` has one slope for each input, in call order, also for an exact input.
- The inputs are independent. If two inputs are correlated, use the gradient `g`: the variance is the sum over `i` and `j` of `g[i] * g[j] * u[i] * u[j] * c[i][j]`, with `u` the standard deviations and `c` the correlation matrix.

```js
// loc and scale have correlation 0.8; the other inputs are exact.
const r = m.f64.gevReturnLevel(100, { value: 10, stdDev: 0.5 }, { value: 2, stdDev: 0.2 }, 0.1);
const u = [0, 0.5, 0.2, 0];
const c = (i, j) => (i === j ? 1 : i + j === 3 && i * j === 2 ? 0.8 : 0);
let variance = 0;
for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) variance += r.gradient[i] * r.gradient[j] * u[i] * u[j] * c(i, j);
console.log(Math.sqrt(variance));
// > 1.596632811441679
```

- A bad `stdDev` (negative, infinite or NaN) throws `ExtremeError` with `input` set to `stdDev`. An object with other fields, such as a RiceMath Uncertain object, throws `bad_call`, because it would lose the correlation.
- `near_limit` lists the inputs whose interval of two deviations leaves the allowed range. The call also prints them with `console.warn`.
- A function with three results (`gevLMoments`, `gpdLMoments`, `gevReturnLevelGradient`, `gpdReturnLevelGradient`) gives one such record for each result. A result that cannot be given is `null`, and `unavailable` holds the reason. The call throws when no result is available.

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` and `f32` objects have the same functions. In the sections below, each call uses `m.f64`. For single precision, use `m.f32` with the same arguments. Each example assumes the line `const m = await load();`.

Each function name is the snake_case name of the library in camelCase. The call `m.f64.call(name, args)` calls a function by its snake_case name, for example `m.f64.call("gev_cdf", [0.4, 0.2, 1.3, 0.1])`. It returns an array of numbers.

| Function | What it does |
| --- | --- |
| [`gevPdf`](#gevpdf) | Tells you how tightly the probability packs near a value. |
| [`gevLnPdf`](#gevlnpdf) | Gives the natural logarithm of the density at a value. |
| [`gevCdf`](#gevcdf) | Tells you the chance that a block maximum is at most a value. |
| [`gevSf`](#gevsf) | Tells you the chance that a block maximum is above a value. |
| [`gevQuantile`](#gevquantile) | Tells you which value has a given cumulative probability. |
| [`gpdPdf`](#gpdpdf) | Tells you how tightly the probability packs near a value above the threshold. |
| [`gpdLnPdf`](#gpdlnpdf) | Gives the natural logarithm of the density at a value. |
| [`gpdCdf`](#gpdcdf) | Tells you the chance that a value above the threshold is at most `x`. |
| [`gpdSf`](#gpdsf) | Tells you the chance that a value above the threshold is also above `x`. |
| [`gpdQuantile`](#gpdquantile) | Tells you which value has a given cumulative probability. |
| [`gevMean`](#gevmean) | Tells you the average value of a GEV curve. |
| [`gevVariance`](#gevvariance) | Tells you how much a GEV curve spreads. |
| [`gpdMean`](#gpdmean) | Tells you the average value of a GPD curve. |
| [`gpdVariance`](#gpdvariance) | Tells you how much a GPD curve spreads. |
| [`gevLMoments`](#gevlmoments) | Tells you the L-moments of a GEV curve. |
| [`gpdLMoments`](#gpdlmoments) | Tells you the L-moments of a GPD curve. |
| [`sampleLMoments`](#samplelmoments) | Tells you the L-moments of your own data. |
| [`gevFitPwm`](#gevfitpwm) | Finds the GEV curve that suits your block maxima. |
| [`gpdFitPwm`](#gpdfitpwm) | Finds the GPD curve that suits the values above a threshold. |
| [`gevFitMle`](#gevfitmle) | Finds the GEV curve that gets the best likelihood score on your block maxima. |
| [`gpdFitMle`](#gpdfitmle) | Finds the GPD curve that gets the best likelihood score on the values above a threshold. |
| [`gevLogLikelihood`](#gevloglikelihood) | Scores how well a GEV curve fits your block maxima. |
| [`gpdLogLikelihood`](#gpdloglikelihood) | Scores how well a GPD curve fits your values above a threshold. |
| [`gevReturnLevel`](#gevreturnlevel) | Tells you how high a level is that a block maximum passes once in a given number of blocks. |
| [`gpdReturnLevel`](#gpdreturnlevel) | Tells you how high a level is that your data pass once in a given number of observations. |
| [`meanExcess`](#meanexcess) | Tells you the average distance of your values above a threshold. |
| [`gpdMeanExcess`](#gpdmeanexcess) | Tells you the average distance above a level for a GPD curve. |
| [`gevRLargestLogLikelihood`](#gevrlargestloglikelihood) | Scores how well a GEV curve fits the r largest values of each block. |
| [`pointProcessLogLikelihood`](#pointprocessloglikelihood) | Scores how well a point-process curve fits the values above a threshold. |
| [`gevScore`](#gevscore) | Gives the slope of the GEV log-likelihood for each of the three curve numbers. |
| [`gpdScore`](#gpdscore) | Gives the slope of the GPD log-likelihood for `scale` and `shape`. |
| [`gevObservedInformation`](#gevobservedinformation) | Gives the observed information matrix of the GEV log-likelihood. You use it to find the spread of a fit. |
| [`gpdObservedInformation`](#gpdobservedinformation) | Gives the observed information matrix of the GPD log-likelihood. You use it to find the spread of a fit. |
| [`gpdProfileLogLikelihood`](#gpdprofileloglikelihood) | Gives the best GPD log-likelihood for a fixed shape. |
| [`gpdShapeProfileInterval`](#gpdshapeprofileinterval) | Gives a confidence interval for the GPD shape from the profile log-likelihood. |
| [`gevLKurtosis`](#gevlkurtosis) | Gives the L-kurtosis of a GEV curve, a number for how heavy the tails are. |
| [`gpdLKurtosis`](#gpdlkurtosis) | Gives the L-kurtosis of a GPD curve, a number for how heavy the tail is. |
| [`gevReturnPeriod`](#gevreturnperiod) | Gives the return period of a level for a GEV curve. It is the reverse of `gevReturnLevel`. |
| [`gpdReturnPeriod`](#gpdreturnperiod) | Gives the return period of a level for a GPD curve. It is the reverse of `gpdReturnLevel`. |
| [`gevReturnLevelGradient`](#gevreturnlevelgradient) | Gives the slope of the GEV return level for `loc`, `scale` and `shape`. |
| [`gpdReturnLevelGradient`](#gpdreturnlevelgradient) | Gives the slope of the GPD return level for `scale` and `shape` (and the rate). |
| [`gevReturnLevelVariance`](#gevreturnlevelvariance) | Gives the variance of a GEV return level, from the covariance of the fit. |
| [`gpdReturnLevelVariance`](#gpdreturnlevelvariance) | Gives the variance of a GPD return level, from the covariance of the fit. |
| [`gevReturnLevelInterval`](#gevreturnlevelinterval) | Gives a confidence interval for a GEV return level. |
| [`gpdReturnLevelInterval`](#gpdreturnlevelinterval) | Gives a confidence interval for a GPD return level. |
| [`runsClusterCount`](#runsclustercount) | Counts the clusters of values above a threshold. A run of `run` values below the threshold ends a cluster. |
| [`runsExtremalIndex`](#runsextremalindex) | Gives the extremal index by the runs method. A value near 1 means the extremes come alone. A smaller value means they come in clusters. |
| [`intervalsExtremalIndex`](#intervalsextremalindex) | Gives the extremal index by the intervals method, from the gaps between values above a threshold. |
| [`hillEstimator`](#hillestimator) | Gives the Hill estimate of the tail index from the `k` largest values. It works for heavy tails. |
| [`momentEstimator`](#momentestimator) | Gives the moment estimate of the tail index from the `k` largest values. |
| [`pickandsEstimator`](#pickandsestimator) | Gives the Pickands estimate of the tail index from the order statistics. |

### `gevPdf`

- **In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.
- **Call:** `m.f64.gevPdf(x, loc, scale, shape)`. For single precision, use `m.f32.gevPdf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The density, in 1 / (data unit). It is 0 beyond the end of the curve.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevPdf(0.4, 0.2, 1.3, 0.1));
  // > 0.2756246351684483
  ```

- **Method:** Evaluates the GEV density formula.

### `gevLnPdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `m.f64.gevLnPdf(x, loc, scale, shape)`. For single precision, use `m.f32.gevLnPdf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The log of the density (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevLnPdf(0.4, 0.2, 1.3, 0.1));
  // > -1.2887153564337912
  ```

- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### `gevCdf`

- **In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.
- **Call:** `m.f64.gevCdf(x, loc, scale, shape)`. For single precision, use `m.f32.gevCdf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. A probability from 0 to 1.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevCdf(0.4, 0.2, 1.3, 0.1));
  // > 0.42383591205356347
  ```

- **Method:** Evaluates the GEV cumulative formula.

### `gevSf`

- **In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.
- **Call:** `m.f64.gevSf(x, loc, scale, shape)`. For single precision, use `m.f32.gevSf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. A probability from 0 to 1.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevSf(0.4, 0.2, 1.3, 0.1));
  // > 0.5761640879464365
  ```

- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### `gevQuantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `m.f64.gevQuantile(p, loc, scale, shape)`. For single precision, use `m.f32.gevQuantile`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `number` | no unit | the cumulative probability. | From 0 to 1, with 0 and 1 allowed. |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The value (data unit) that a block maximum stays below with probability `p`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevQuantile(0.9, 0.2, 1.3, 0.1));
  // > 3.4807933375167015
  ```

- **Method:** Inverts the GEV cumulative formula.

### `gpdPdf`

- **In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.
- **Call:** `m.f64.gpdPdf(x, loc, scale, shape)`. For single precision, use `m.f32.gpdPdf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdPdf(3.5, 2, 1.3, 0.1));
  // > 0.2314117989564335
  ```

- **Method:** Evaluates the GPD density formula.

### `gpdLnPdf`

- **In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.
- **Call:** `m.f64.gpdLnPdf(x, loc, scale, shape)`. For single precision, use `m.f32.gpdLnPdf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The log of the density (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdLnPdf(3.5, 2, 1.3, 0.1));
  // > -1.4635564760824027
  ```

- **Method:** Takes the log of the GPD density in one step.

### `gpdCdf`

- **In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.
- **Call:** `m.f64.gpdCdf(x, loc, scale, shape)`. For single precision, use `m.f32.gpdCdf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdCdf(3.5, 2, 1.3, 0.1));
  // > 0.6644528915131714
  ```

- **Method:** Evaluates the GPD cumulative formula.

### `gpdSf`

- **In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.
- **Call:** `m.f64.gpdSf(x, loc, scale, shape)`. For single precision, use `m.f32.gpdSf`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | data unit | the value to look at. | Finite. |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdSf(3.5, 2, 1.3, 0.1));
  // > 0.33554710848682856
  ```

- **Method:** Evaluates the GPD survival formula.

### `gpdQuantile`

- **In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.
- **Call:** `m.f64.gpdQuantile(p, loc, scale, shape)`. For single precision, use `m.f32.gpdQuantile`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `number` | no unit | the cumulative probability. | From 0 to 1, with 0 and 1 allowed. |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The value (data unit) that an excess stays below with probability `p`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above). It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdQuantile(0.9, 2, 1.3, 0.1));
  // > 5.366030353324175
  ```

- **Method:** Inverts the GPD cumulative formula.

### `gevMean`

- **In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.
- **Call:** `m.f64.gevMean(loc, scale, shape)`. For single precision, use `m.f32.gevMean`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite, below 1. |

- **Result:** number. The mean (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevMean(0.2, 1.3, 0.1));
  // > 1.0921731275511517
  ```

- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### `gevVariance`

- **In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.
- **Call:** `m.f64.gevVariance(loc, scale, shape)`. For single precision, use `m.f32.gevVariance`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite, below 1/2. |

- **Result:** number. The variance (data unit squared).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevVariance(0.2, 1.3, 0.1));
  // > 3.7623474137219253
  ```

- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### `gpdMean`

- **In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.
- **Call:** `m.f64.gpdMean(loc, scale, shape)`. For single precision, use `m.f32.gpdMean`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite, below 1. |

- **Result:** number. The mean (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdMean(2, 1.3, 0.1));
  // > 3.4444444444444446
  ```

- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### `gpdVariance`

- **In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.
- **Call:** `m.f64.gpdVariance(loc, scale, shape)`. For single precision, use `m.f32.gpdVariance`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite, below 1/2. |

- **Result:** number. The variance (data unit squared).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdVariance(2, 1.3, 0.1));
  // > 2.6080246913580245
  ```

- **Method:** Evaluates the closed formula for the GPD variance.

### `gevLMoments`

- **In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `m.f64.gevLMoments(loc, scale, shape)`. For single precision, use `m.f32.gevLMoments`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite, below 1. |

- **Result:** object `{l1, l2, l3, t3}`, four numbers. Fields: `l1` (centre, data unit), `l2` (spread, data unit), `l3` (data unit) and `t3` (no unit). The four L-moment fields, in data units except `t3`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gevLMoments(0.2, 1.3, 0.1)));
  // > {"l1":1.0921731275511517,"l2":0.9970893675179912,"l3":0.2351383730455318,"t3":0.23582477228781507}
  ```

- **Method:** Evaluates the closed formulas for the GEV L-moments.

### `gpdLMoments`

- **In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.
- **Call:** `m.f64.gpdLMoments(loc, scale, shape)`. For single precision, use `m.f32.gpdLMoments`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | the threshold. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite, below 1. |

- **Result:** object `{l1, l2, l3, t3}`, four numbers. Fields: `l1` (centre, data unit), `l2` (spread, data unit), `l3` (data unit) and `t3` (no unit). The four L-moment fields, in data units except `t3`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdLMoments(2, 1.3, 0.1)));
  // > {"l1":3.4444444444444446,"l2":0.760233918128655,"l3":0.2883645896350071,"t3":0.37931034482758624}
  ```

- **Method:** Evaluates the closed formulas for the GPD L-moments.

### `sampleLMoments`

- **In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.
- **Call:** `m.f64.sampleLMoments(data)`. For single precision, use `m.f32.sampleLMoments`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your sample, in ascending order. | At least 3 values, all finite. |

- **Result:** object `{l1, l2, l3, t3}`, four numbers. Fields: `l1` (centre, data unit), `l2` (spread, data unit), `l3` (data unit) and `t3` (no unit). The four L-moment fields.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.sampleLMoments([2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > {"l1":4.1375,"l2":0.8517857142857143,"l3":0.044642857142856984,"t3":0.05241090146750506}
  ```

- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### `gevFitPwm`

- **In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.
- **Call:** `m.f64.gevFitPwm(data)`. For single precision, use `m.f32.gevFitPwm`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your block maxima, in ascending order. | At least 3 values, all finite. |

- **Result:** object `{loc, scale, shape}`, three numbers. Fields: `loc` (data unit), `scale` (data unit) and `shape` (no unit). The fitted `loc`, `scale` and `shape`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gevFitPwm([2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > {"loc":3.5456565186428777,"scale":1.4259058761408114,"shape":-0.1918266079617189}
  ```

- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### `gpdFitPwm`

- **In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.
- **Call:** `m.f64.gpdFitPwm(threshold, data)`. For single precision, use `m.f32.gpdFitPwm`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | the high value that you chose. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your values, in ascending order. | At least 3 values, all finite and all at least the threshold. |

- **Result:** object `{loc, scale, shape}`, three numbers. Fields: `loc` (data unit), `scale` (data unit) and `shape` (no unit). The fitted `loc` (equal to the threshold), `scale` and `shape`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdFitPwm(2, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > {"loc":2,"scale":3.226415094339623,"shape":-0.509433962264151}
  ```

- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### `gevFitMle`

- **In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.
- **Call:** `m.f64.gevFitMle(data)`. For single precision, use `m.f32.gevFitMle`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your block maxima, in any order. | At least 3 values, all finite, not all equal. |

- **Result:** object `{loc, scale, shape}`, three numbers. Fields: `loc` (data unit), `scale` (data unit) and `shape` (no unit). The fitted `loc`, `scale` and `shape`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gevFitMle([2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > {"loc":3.7073133414958375,"scale":1.3038529163180768,"shape":-0.3345841421367859}
  ```

- **Method:** Maximum likelihood, with a numerical search.

### `gpdFitMle`

- **In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.
- **Call:** `m.f64.gpdFitMle(threshold, data)`. For single precision, use `m.f32.gpdFitMle`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | the high value that you chose. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your values, in any order. | At least 3 values, all finite and all at least the threshold, not all equal. |

- **Result:** object `{loc, scale, shape}`, three numbers. Fields: `loc` (data unit), `scale` (data unit) and `shape` (no unit). The fitted `loc` (equal to the threshold), `scale` and `shape`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdFitMle(2, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > {"loc":2,"scale":4.784478964281104,"shape":-1.166946088849049}
  ```

- **Method:** Maximum likelihood, with a numerical search.

### `gevLogLikelihood`

- **In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.
- **Call:** `m.f64.gevLogLikelihood(loc, scale, shape, data)`. For single precision, use `m.f32.gevLogLikelihood`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your block maxima, in any order. | At least 1 value, all finite. |

- **Result:** number. The score (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevLogLikelihood(3.5, 1.4, -0.2, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]));
  // > -13.56333075784777
  ```

- **Method:** Adds up the log density of each value.

### `gpdLogLikelihood`

- **In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.
- **Call:** `m.f64.gpdLogLikelihood(threshold, scale, shape, data)`. For single precision, use `m.f32.gpdLogLikelihood`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | the high value that you chose. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your values, in any order. | At least 1 value, all finite and all inside the range of the curve. |

- **Result:** number. The score (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdLogLikelihood(2, 2, 0.1, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]));
  // > -14.32617789253991
  ```

- **Method:** Adds up the log density of each value.

### `gevReturnLevel`

- **In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".
- **Call:** `m.f64.gevReturnLevel(period, loc, scale, shape)`. For single precision, use `m.f32.gevReturnLevel`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of blocks, such as years | finite, above 1. | None. |
  | `loc` | `number` | data unit | where the curve sits. | Finite. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The return level (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevReturnLevel(100, 10, 2, 0.1));
  // > 21.681952475926458
  ```

- **Method:** Takes the quantile at `1 - 1 / period`.

### `gpdReturnLevel`

- **In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.
- **Call:** `m.f64.gpdReturnLevel(period, rate, threshold, scale, shape)`. For single precision, use `m.f32.gpdReturnLevel`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of observations | finite, above 0. | None. |
  | `rate` | `number` | no unit | the share of observations above the threshold. | Finite, above 0, at most 1. |
  | `threshold` | `number` | data unit | finite. | None. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite. |

- **Result:** number. The return level (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdReturnLevel(100, 0.2, 2, 1.3, 0.1));
  // > 6.540677019756323
  ```

- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### `meanExcess`

- **In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.
- **Call:** `m.f64.meanExcess(threshold, data)`. For single precision, use `m.f32.meanExcess`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | finite. | None. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | your values, in any order. | At least 1 value, all finite. |

- **Result:** number. The average excess (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.meanExcess(4, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]));
  // > 1.2750000000000001
  ```

- **Method:** Averages `x - threshold` over the values above the threshold.

### `gpdMeanExcess`

- **In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.
- **Call:** `m.f64.gpdMeanExcess(level, threshold, scale, shape)`. For single precision, use `m.f32.gpdMeanExcess`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `level` | `number` | data unit | finite, at least the threshold. | None. |
  | `threshold` | `number` | data unit | finite. | None. |
  | `scale` | `number` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | how heavy the tail is. | Finite, below 1. |

- **Result:** number. The average excess (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdMeanExcess(4, 2, 1.3, 0.1));
  // > 1.6666666666666665
  ```

- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

### `gevRLargestLogLikelihood`

- **In plain words:** Scores how well a GEV curve fits the r largest values of each block.
- **Call:** `m.f64.gevRLargestLogLikelihood(r, loc, scale, shape, data)`. For single precision, use `m.f32.gevRLargestLogLikelihood`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | `number` | count | The number of largest values in each block. | A whole number, at least 1. |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The log-likelihood of the r-largest model.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevRLargestLogLikelihood(2, 3.5, 1.4, -0.2, [4.7, 3.8, 6.1, 5.9, 3.1, 2.9]));
  // > -8.366128692923574
  ```

- **Method:** Sums the GEV r-largest log density over the blocks.

### `pointProcessLogLikelihood`

- **In plain words:** Scores how well a point-process curve fits the values above a threshold.
- **Call:** `m.f64.pointProcessLogLikelihood(threshold, blocks, loc, scale, shape, data)`. For single precision, use `m.f32.pointProcessLogLikelihood`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `blocks` | `number` | count | The number of blocks that the data cover. | A whole number, above 0. |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The log-likelihood (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.pointProcessLogLikelihood(2, 8, 3.5, 1.4, -0.2, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]));
  // > -27.593731769926073
  ```

- **Method:** Evaluates the point-process log-likelihood of the GEV parameters.

### `gevScore`

- **In plain words:** Gives the slope of the GEV log-likelihood for each of the three curve numbers.
- **Call:** `m.f64.gevScore(loc, scale, shape, data)`. For single precision, use `m.f32.gevScore`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** array of 3 numbers. The 3 values `[d loc, d scale, d shape]`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gevScore(3.5, 1.4, -0.2, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > [0.38063267284717617,-1.3481816981955905,-1.1212046931046296]
  ```

- **Method:** Takes the derivative of the log-likelihood for `loc`, `scale` and `shape`.

### `gpdScore`

- **In plain words:** Gives the slope of the GPD log-likelihood for `scale` and `shape`.
- **Call:** `m.f64.gpdScore(threshold, scale, shape, data)`. For single precision, use `m.f32.gpdScore`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** array of 2 numbers. The 2 values `[d scale, d shape]`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdScore(2, 2, 0.1, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > [0.10880077235859509,-2.3487386466232865]
  ```

- **Method:** Takes the derivative of the log-likelihood for `scale` and `shape`.

### `gevObservedInformation`

- **In plain words:** Gives the observed information matrix of the GEV log-likelihood. You use it to find the spread of a fit.
- **Call:** `m.f64.gevObservedInformation(loc, scale, shape, data)`. For single precision, use `m.f32.gevObservedInformation`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** array of 3 rows of 3 numbers. A 3 by 3 matrix, as 3 rows of 3 numbers.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gevObservedInformation(3.5, 1.4, -0.2, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > [[3.673896307937297,0.907998335409357,0.809161579821825],[0.907998335409357,5.33905600034259,3.898057890341943],[0.809161579821825,3.898057890341943,3.4940118189379765]]
  ```

- **Method:** Takes the negative second derivative of the log-likelihood.

### `gpdObservedInformation`

- **In plain words:** Gives the observed information matrix of the GPD log-likelihood. You use it to find the spread of a fit.
- **Call:** `m.f64.gpdObservedInformation(threshold, scale, shape, data)`. For single precision, use `m.f32.gpdObservedInformation`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** array of 2 rows of 2 numbers. A 2 by 2 matrix, as 2 rows of 2 numbers.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdObservedInformation(2, 2, 0.1, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > [[1.8539175760538127,1.3623904966787324],[1.3623904966787324,0.48288572229767657]]
  ```

- **Method:** Takes the negative second derivative of the log-likelihood.

### `gpdProfileLogLikelihood`

- **In plain words:** Gives the best GPD log-likelihood for a fixed shape.
- **Call:** `m.f64.gpdProfileLogLikelihood(threshold, shape, data)`. For single precision, use `m.f32.gpdProfileLogLikelihood`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** array of 2 numbers. The pair `[scale, log-likelihood]`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdProfileLogLikelihood(2, 0.1, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1])));
  // > [2.0621098532097912,-14.322863374823052]
  ```

- **Method:** Finds the best `scale` for the given `shape`, then evaluates the log-likelihood.

### `gpdShapeProfileInterval`

- **In plain words:** Gives a confidence interval for the GPD shape from the profile log-likelihood.
- **Call:** `m.f64.gpdShapeProfileInterval(threshold, critical, data)`. For single precision, use `m.f32.gpdShapeProfileInterval`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `critical` | `number` | no unit | The drop in log-likelihood that sets the interval (for example 1.92 for 95 per cent). | Finite, above 0. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** array of 2 numbers. The pair `[lower shape, upper shape]`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdShapeProfileInterval(0, 1.92, [0.05, 0.16, 0.27, 0.39, 0.52, 0.65, 0.8, 0.96, 1.14, 1.33, 1.55, 1.79, 2.06, 2.38, 2.76, 3.22, 3.81, 4.62, 5.91, 8.92])));
  // > [-0.2854463159419857,0.5034975962213676]
  ```

- **Method:** Finds the two shapes where the profile log-likelihood drops by `critical` from its best value.

### `gevLKurtosis`

- **In plain words:** Gives the L-kurtosis of a GEV curve, a number for how heavy the tails are.
- **Call:** `m.f64.gevLKurtosis(shape)`. For single precision, use `m.f32.gevLKurtosis`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |

- **Result:** number. The L-kurtosis (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevLKurtosis(0.1));
  // > 0.17974345124238847
  ```

- **Method:** Evaluates the closed formula for the GEV L-kurtosis.

### `gpdLKurtosis`

- **In plain words:** Gives the L-kurtosis of a GPD curve, a number for how heavy the tail is.
- **Call:** `m.f64.gpdLKurtosis(shape)`. For single precision, use `m.f32.gpdLKurtosis`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |

- **Result:** number. The L-kurtosis (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdLKurtosis(0.1));
  // > 0.2042440318302388
  ```

- **Method:** Evaluates the closed formula for the GPD L-kurtosis.

### `gevReturnPeriod`

- **In plain words:** Gives the return period of a level for a GEV curve. It is the reverse of `gevReturnLevel`.
- **Call:** `m.f64.gevReturnPeriod(level, loc, scale, shape)`. For single precision, use `m.f32.gevReturnPeriod`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `level` | `number` | data unit | A level. | Finite. |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |

- **Result:** number. The return period, in blocks.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevReturnPeriod(21, 10, 2, 0.1));
  // > 80.54286602011668
  ```

- **Method:** Takes `1 / (1 - cdf)` at the level.

### `gpdReturnPeriod`

- **In plain words:** Gives the return period of a level for a GPD curve. It is the reverse of `gpdReturnLevel`.
- **Call:** `m.f64.gpdReturnPeriod(level, rate, threshold, scale, shape)`. For single precision, use `m.f32.gpdReturnPeriod`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `level` | `number` | data unit | A level. | Finite. |
  | `rate` | `number` | no unit | The share of your observations that are above the threshold. | Above 0, at most 1. |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |

- **Result:** number. The return period, in blocks.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdReturnPeriod(10, 0.2, 2, 1.3, 0.1));
  // > 604.9638565780522
  ```

- **Method:** Inverts the GPD return level formula.

### `gevReturnLevelGradient`

- **In plain words:** Gives the slope of the GEV return level for `loc`, `scale` and `shape`.
- **Call:** `m.f64.gevReturnLevelGradient(period, loc, scale, shape)`. For single precision, use `m.f32.gevReturnLevelGradient`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of blocks, such as years | The return period. | Finite, above 1. |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |

- **Result:** array of 3 numbers. The 3 values `[d loc, d scale, d shape]`.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gevReturnLevelGradient(100, 10, 2, 0.1)));
  // > [1,5.840976237963229,28.92218442564086]
  ```

- **Method:** Takes the derivative of the return level formula.

### `gpdReturnLevelGradient`

- **In plain words:** Gives the slope of the GPD return level for `scale` and `shape` (and the rate).
- **Call:** `m.f64.gpdReturnLevelGradient(period, rate, threshold, scale, shape)`. For single precision, use `m.f32.gpdReturnLevelGradient`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of blocks, such as years | The return period. | Finite, above 1. |
  | `rate` | `number` | no unit | The share of your observations that are above the threshold. | Above 0, at most 1. |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |

- **Result:** array of 3 numbers. The 3 values of the gradient.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdReturnLevelGradient(100, 0.2, 2, 1.3, 0.1)));
  // > [8.770338509878162,3.492828476735633,7.140402050507624]
  ```

- **Method:** Takes the derivative of the return level formula.

### `gevReturnLevelVariance`

- **In plain words:** Gives the variance of a GEV return level, from the covariance of the fit.
- **Call:** `m.f64.gevReturnLevelVariance(period, loc, scale, shape, cov)`. For single precision, use `m.f32.gevReturnLevelVariance`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of blocks, such as years | The return period. | Finite, above 1. |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `cov` | `[[n,n,n],[n,n,n],[n,n,n]]` | unit of each pair of fitted numbers | The 3 by 3 covariance matrix of the fitted `loc`, `scale` and `shape`, as 3 rows of 3 numbers. | Finite, symmetric. |

- **Result:** number. The variance (data unit squared).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gevReturnLevelVariance(100, 10, 2, 0.1, [[0.04, 0, 0], [0, 0.02, 0], [0, 0, 0.001]]));
  // > 1.5588328201998045
  ```

- **Method:** Applies the delta method with the gradient and `cov`.

### `gpdReturnLevelVariance`

- **In plain words:** Gives the variance of a GPD return level, from the covariance of the fit.
- **Call:** `m.f64.gpdReturnLevelVariance(period, rate, threshold, scale, shape, cov)`. For single precision, use `m.f32.gpdReturnLevelVariance`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of blocks, such as years | The return period. | Finite, above 1. |
  | `rate` | `number` | no unit | The share of your observations that are above the threshold. | Above 0, at most 1. |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `cov` | `[[n,n,n],[n,n,n],[n,n,n]]` | unit of each pair of fitted numbers | The 3 by 3 covariance matrix of the fitted `loc`, `scale` and `shape`, as 3 rows of 3 numbers. | Finite, symmetric. |

- **Result:** number. The variance (data unit squared).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.gpdReturnLevelVariance(100, 0.2, 2, 1.3, 0.1, [[0.04, 0, 0], [0, 0.02, 0], [0, 0, 0.001]]));
  // > 3.3717358599148763
  ```

- **Method:** Applies the delta method with the gradient and `cov`.

### `gevReturnLevelInterval`

- **In plain words:** Gives a confidence interval for a GEV return level.
- **Call:** `m.f64.gevReturnLevelInterval(period, loc, scale, shape, cov, z)`. For single precision, use `m.f32.gevReturnLevelInterval`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of blocks, such as years | The return period. | Finite, above 1. |
  | `loc` | `number` | data unit | Where the curve sits (for a GPD: the threshold). | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `cov` | `[[n,n,n],[n,n,n],[n,n,n]]` | unit of each pair of fitted numbers | The 3 by 3 covariance matrix of the fitted `loc`, `scale` and `shape`, as 3 rows of 3 numbers. | Finite, symmetric. |
  | `z` | `number` | no unit | The normal quantile for the confidence level, for example 1.96 for 95 per cent. | Finite, above 0. |

- **Result:** array of 2 numbers. The pair `[lower, upper]` (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gevReturnLevelInterval(100, 10, 2, 0.1, [[0.04, 0, 0], [0, 0.02, 0], [0, 0, 0.001]], 1.96)));
  // > [19.234829233815518,24.1290757180374]
  ```

- **Method:** Uses the return level plus or minus `z` times the standard error from the delta method.

### `gpdReturnLevelInterval`

- **In plain words:** Gives a confidence interval for a GPD return level.
- **Call:** `m.f64.gpdReturnLevelInterval(period, rate, threshold, scale, shape, cov, z)`. For single precision, use `m.f32.gpdReturnLevelInterval`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | `number` | number of blocks, such as years | The return period. | Finite, above 1. |
  | `rate` | `number` | no unit | The share of your observations that are above the threshold. | Above 0, at most 1. |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `scale` | `number` | data unit | How wide the curve is. | Finite, above 0. |
  | `shape` | `number` | no unit | How heavy the tail is. | Finite. |
  | `cov` | `[[n,n,n],[n,n,n],[n,n,n]]` | unit of each pair of fitted numbers | The 3 by 3 covariance matrix of the fitted `loc`, `scale` and `shape`, as 3 rows of 3 numbers. | Finite, symmetric. |
  | `z` | `number` | no unit | The normal quantile for the confidence level, for example 1.96 for 95 per cent. | Finite, above 0. |

- **Result:** array of 2 numbers. The pair `[lower, upper]` (data unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.gpdReturnLevelInterval(100, 0.2, 2, 1.3, 0.1, [[0.04, 0, 0], [0, 0.02, 0], [0, 0, 0.001]], 1.96)));
  // > [2.9416687564358583,10.139685283076789]
  ```

- **Method:** Uses the return level plus or minus `z` times the standard error from the delta method.

### `runsClusterCount`

- **In plain words:** Counts the clusters of values above a threshold. A run of `run` values below the threshold ends a cluster.
- **Call:** `m.f64.runsClusterCount(threshold, run, data)`. For single precision, use `m.f32.runsClusterCount`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `run` | `number` | count | The run length: the number of values below the threshold that ends a cluster. | A whole number, at least 1. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The number of clusters.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.runsClusterCount(4, 1, [2.2, 4.4, 4.7, 3.1, 2.9, 5.9, 3.8, 6.1]));
  // > 3
  ```

- **Method:** Applies the runs method.

### `runsExtremalIndex`

- **In plain words:** Gives the extremal index by the runs method. A value near 1 means the extremes come alone. A smaller value means they come in clusters.
- **Call:** `m.f64.runsExtremalIndex(threshold, run, data)`. For single precision, use `m.f32.runsExtremalIndex`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `run` | `number` | count | The run length: the number of values below the threshold that ends a cluster. | A whole number, at least 1. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The extremal index, above 0 and at most 1.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.runsExtremalIndex(4, 1, [2.2, 4.4, 4.7, 3.1, 2.9, 5.9, 3.8, 6.1]));
  // > 0.75
  ```

- **Method:** Divides the cluster count by the number of values above the threshold.

### `intervalsExtremalIndex`

- **In plain words:** Gives the extremal index by the intervals method, from the gaps between values above a threshold.
- **Call:** `m.f64.intervalsExtremalIndex(threshold, data)`. For single precision, use `m.f32.intervalsExtremalIndex`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `threshold` | `number` | data unit | A high value. Only the data above it count. | Finite. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The extremal index, above 0 and at most 1.
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.intervalsExtremalIndex(4, [2.2, 4.4, 4.7, 3.1, 2.9, 5.9, 3.8, 6.1]));
  // > 1
  ```

- **Method:** Applies the intervals estimator of Ferro and Segers.

### `hillEstimator`

- **In plain words:** Gives the Hill estimate of the tail index from the `k` largest values. It works for heavy tails.
- **Call:** `m.f64.hillEstimator(k, data)`. For single precision, use `m.f32.hillEstimator`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `number` | count | The number of largest values that the estimator uses. | A whole number, at least 1 and below the data length. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The tail index estimate (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.hillEstimator(3, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]));
  // > 0.22866333601143518
  ```

- **Method:** Applies the Hill estimator.

### `momentEstimator`

- **In plain words:** Gives the moment estimate of the tail index from the `k` largest values.
- **Call:** `m.f64.momentEstimator(k, data)`. For single precision, use `m.f32.momentEstimator`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `number` | count | The number of largest values that the estimator uses. | A whole number, at least 1 and below the data length. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The tail index estimate (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.momentEstimator(3, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]));
  // > -1.219181331621059
  ```

- **Method:** Applies the moment estimator of Dekkers, Einmahl and de Haan.

### `pickandsEstimator`

- **In plain words:** Gives the Pickands estimate of the tail index from the order statistics.
- **Call:** `m.f64.pickandsEstimator(k, data)`. For single precision, use `m.f32.pickandsEstimator`. It rounds each input to f32 and widens the result to a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `number` | count | The number of largest values that the estimator uses. | A whole number, at least 1 and below the data length. |
  | `data` | `number[]` (or any `ArrayLike<number>`) | data unit | Your sample. | All values finite. |

- **Result:** number. The tail index estimate (no unit).
- **Errors:** The call throws `ExtremeError` with code `invalid_input` when an input is not finite or breaks a limit in the table above. It throws code `no_value` or `no_convergence` when the result does not exist or a fit does not converge. Correct the input that `e.input` names.
- **Example:**

  ```js
  console.log(m.f64.pickandsEstimator(2, [2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]));
  // > -0.5525410230287789
  ```

- **Method:** Applies the Pickands estimator.

### Measured sample forms available in Rust

| Rust function | Reason |
|---|---|
| `gev_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gpd_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gev_r_largest_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `point_process_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `mean_excess_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |

## Errors

A core error throws `ExtremeError`, a subclass of `Error`. It has these fields:

- `status`: the full C status number.
- `code`: the status name, in lower case, such as `invalid_input`.
- `input`: the name of the bad input.
- `reason`: the cause, in words.

For example, an invalid scale in a density call has status 769 and code `invalid_input`.

The `STATUS` object holds the codes: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.

- An unknown function name or a wrong argument count gives status 100 and code `bad_call`.
- A panic traps as a `WebAssembly.RuntimeError`, not as an `ExtremeError`.

## Number types

Plain calls on `m.f64` use JavaScript numbers in double precision. Calls on `m.f32`
use single precision. The suffix `F32` also selects single precision on either object:
each real input is rounded with `Math.fround`, and each real result is a single-precision
number. Arrays and matrices keep their shape. Count arguments stay integer numbers.

```js
console.log(m.f64.gpdMeanF32(10, 2, 0.5));
// > 14
```

Use `Ratio` for exact input fractions. Each real input can be a `bigint` or a record
`{ num, den }` with bigint parts, in any mixture. A denominator must not be zero.
Each input part must fit a signed 64-bit integer, from `-(2n ** 63n)` through
`2n ** 63n - 1n`. The types are `RatioInput`, `Ratio`, `RatioData` and `RatioCovariance`.
A result marked exact in the number-form table is a reduced `{ num, den }` record
with a positive denominator; arithmetic uses BigInt throughout. Other results are
numbers from the double-precision function. A whole input integer that cannot be
represented exactly as a double throws `ExtremeError` in a rounded form.

```js
console.log(m.f64.gpdMeanRatio(10n, { num: 1n, den: 3n }, { num: 1n, den: 2n }));
// > { num: 32n, den: 3n }
console.log(m.f64.gevCdfRatio(0n, 0n, 1n, 0n));
// > 0.36787944117144233
```

The suffix `I64` accepts bigint integers for real inputs, with the same range and
result rules. Count arguments such as `k`, `r` and `run` remain JavaScript numbers.

```js
console.log(m.f64.gpdMeanI64(10n, 2n, 0n));
// > { num: 12n, den: 1n }
```

Lists and covariance matrices accept the same nested layout as the plain calls;
use bigint or ratio elements for their ratio forms. Conversion buffers belong to the
JavaScript adapter. These forms add no allocation in the core statistical library.
The existing `Params`, `LMoments`, pair and matrix output layouts stay the same.
For all forms, return levels are in the units of the data.

The functions `gpd_mean_batch`, `gpd_variance_batch` and `gpd_mean_excess_batch`
have no forms in JavaScript: the current wasm ABI has no batch entry point or
per-lane result buffer. Use the scalar functions on each lane. Internal kernel
selectors have no numeric forms in the table.

## Accuracy

The validation report compares 27 functions with reference values. The references come from mpmath at 60 digits, from exact rational arithmetic, and from scipy and numpy in double precision. The error is the absolute error divided by machine epsilon and a scale for how hard the case is. The largest error in the report is 32.4 for `f64` (in `gev_l_moments`) and 65.6 for `f32` (in `gev_fit_mle`). These are measured results on the test cases, not bounds for all inputs.

The WebAssembly module gives the same bits as the Rust library on all 15,411 replayed test calls, in both precisions.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md).

### JavaScript and TypeScript 0.1.1 (2026-12-12)

First release of the npm package `@ricemath/extreme`. It runs the library as a WebAssembly module.

- Calls with `f64` and `f32` numbers.
- A checked example in `docs/wasm.md`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-extreme/issues).

## Technical notes

This part is for people who build or maintain the binding.

- Every number comes from the packaged .wasm file, built from the Rust crate `ricemath-extreme`. The JavaScript file `extreme.js` only moves numbers in and out of the module.
- The module works in f64 slots and has no imports.
- Build the package from a checkout with `bash wasm/build-npm.sh`. It builds the module and copies the licence files next to `extreme.js`.
- The checks are `wasm/tests/check-types.mjs` (types match the runtime), `wasm/tests/replay.mjs` (replays the test calls and compares the result bits), `wasm/tests/edge_parity.mjs` and `wasm/tests/readme.mjs` (runs every example of this page and compares its output).
- Full ABI, wrapper and test description: https://github.com/ricemath/ricemath-extreme/blob/main/docs/wasm.md


Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
