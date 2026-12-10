# @ricemath/extreme

This package calculates extreme value statistics: the GEV and GPD distribution functions, return levels, L-moments, PWM fits and maximum likelihood fits, in f64 and f32.
Every number comes from the packaged .wasm file, built from the Rust crate `ricemath-extreme`.
The JavaScript file only moves numbers in and out of the module.

## Install

```sh
npm install @ricemath/extreme
```

Use Node 22 or later.
The package is an ES module only.
The package has no dependencies.

## Example (Node)

```js
import {load} from "@ricemath/extreme";

const m = await load();
console.log(m.f64.gevCdf(0.4, 0.2, 1.3, 0.1));
// > 0.42383591205356347
console.log(m.f64.gevReturnLevel(100, 10, 2, 0.1));
// > 21.681952475926458
const fit = m.f64.gevFitPwm([2.2, 2.9, 3.1, 3.8, 4.4, 4.7, 5.9, 6.1]);
console.log(fit.loc, fit.scale, fit.shape);
// > 3.5456565186428777 1.4259058761408114 -0.1918266079617189
```

Data for a fit must be sorted in ascending order.

## Example (browser)

With no argument, `load()` fetches `ricemath_extreme.wasm` from the URL next to `extreme.js`.
When a bundler moves the .wasm file, pass the bytes or a compiled `WebAssembly.Module`.

```js
import {load} from "@ricemath/extreme";

const bytes = await (await fetch("/assets/ricemath_extreme.wasm")).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The `f64` and `f32` objects have the same functions.

| Function or group | What it does |
| --- | --- |
| `call(name, args)` | Calls a module function by its snake_case name. |
| `gevPdf`, `gevLnPdf`, `gevCdf`, `gevSf`, `gevQuantile` | GEV density, log density, distribution, survival and quantile. |
| `gpdPdf`, `gpdLnPdf`, `gpdCdf`, `gpdSf`, `gpdQuantile` | The same five functions for the GPD. |
| `gevMean`, `gevVariance`, `gpdMean`, `gpdVariance` | Mean and variance of the distributions. |
| `gevLMoments`, `gpdLMoments`, `gevLKurtosis`, `gpdLKurtosis` | L-moments of the distributions. |
| `sampleLMoments` | L-moments of a sorted sample. |
| `gevFitPwm`, `gpdFitPwm` | Probability-weighted moment fits. |
| `gevFitMle`, `gpdFitMle` | Maximum likelihood fits. |
| `gevLogLikelihood`, `gpdLogLikelihood`, `gevRLargestLogLikelihood`, `pointProcessLogLikelihood` | Log-likelihoods of a sample. |
| `gevScore`, `gpdScore`, `gevObservedInformation`, `gpdObservedInformation` | Score vectors and observed information matrices. |
| `gpdProfileLogLikelihood`, `gpdShapeProfileInterval` | Profile likelihood and the shape interval. |
| `meanExcess`, `gpdMeanExcess` | Mean excess of a sample and of a GPD. |
| `gevReturnLevel`, `gpdReturnLevel`, `gevReturnPeriod`, `gpdReturnPeriod` | Return levels and return periods. |
| `gevReturnLevelGradient`, `gpdReturnLevelGradient`, `gevReturnLevelVariance`, `gpdReturnLevelVariance`, `gevReturnLevelInterval`, `gpdReturnLevelInterval` | Gradient, variance and confidence interval of a return level. |
| `runsClusterCount`, `runsExtremalIndex`, `intervalsExtremalIndex` | Clusters and the extremal index. |
| `hillEstimator`, `momentEstimator`, `pickandsEstimator` | Tail index estimators. |

## Errors

A core error throws `ExtremeError`, a subclass of `Error`.
It has `status` (the full C code), `code` (the status name), `input` (the name of the bad input) and `reason`.
For example, an invalid scale in a density call has status 769 and code `invalid_input`.
The `STATUS` object holds these codes: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
An unknown function name or a wrong argument count gives status 100 and code `bad_call`.
A panic traps as a `WebAssembly.RuntimeError`, not as an `ExtremeError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers.
The module works in f64 slots.
An f32 call rounds each input to f32 and widens the f32 result to a JavaScript number.
Return levels are in the units of your data.
The validation report of the repository checks values against mpmath at 60 digits and against scipy and numpy in float64.
These are measured fixture results, not error bounds over the full input domain.

## Documentation

Full API, error codes and f32 rules: https://github.com/ricemath/ricemath-extreme/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
