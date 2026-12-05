# Excel Office.js add-in

## Status

The local add-in is implemented. Nothing is published to AppSource or npm; the
package is private. The [Excel XLL chain](excel-xll.md) follows this Office.js chain
and provides the separate native Windows binding. The Office.js add-in calls the
[WebAssembly wrapper](wasm.md) and needs an Excel host with custom functions and
shared runtime support. Node checks do not need Excel and do not prove host
compatibility or successful sideloading.

## Functions

Use the namespace `EXTREME`, for example `=EXTREME.GEV_CDF(0,0,1,0)`.
Every call uses double precision (`f64`) only. There is no Excel `f32` variant.
The table gives arguments in Excel order, which can differ from Rust order:
functions with sample data take the range first. Rust names link conceptually to
the public functions exported by `src/lib.rs`; the adapter is
[excel/src/functions.ts](../excel/src/functions.ts).

All numbers must be finite. `U` means the caller's data unit; the add-in converts
no units. Location, threshold, level, scale and observations use `U`; scale is
strictly positive. Shape (`xi`), probabilities and rates are unitless. Positive
shape means a heavy upper tail. GEV shape zero is Gumbel; GPD shape zero is
exponential. With `z = (x - loc) / scale`, support requires `1 + shape*z > 0`;
GPD also requires `x >= loc`. A density is zero outside support, a log density has
no finite value there, and CDF/SF return the appropriate zero or one. An unbounded
quantile endpoint has no finite value.

A range is read row by row. The adapter does not sort it or subtract the threshold.
Pass observations in their original units. Sorted-data functions require ascending
order after flattening; time-series functions require time order. Tail estimators
also need positive tail values and nondegenerate tail spacings to have finite
results. Counts `r`, `run` and `k` are integers with the bounds in the table.

| Excel name | Arguments, units and ranges (in order) | Rust function |
| --- | --- | --- |
| `EXTREME.GEV_PDF` | `x`: Finite observation, in data units; density is zero outside the support.; `loc`: Finite location, in data units.; `scale`: Finite positive scale, in data units.; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_pdf` |
| `EXTREME.GEV_LN_PDF` | `x`: Finite observation, in data units; requires x inside the support.; `loc`: Finite location, in data units.; `scale`: Finite positive scale, in data units.; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_ln_pdf` |
| `EXTREME.GEV_CDF` | `x`: Finite observation, in data units; probability is zero or one outside the support.; `loc`: Finite location, in data units.; `scale`: Finite positive scale, in data units.; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_cdf` |
| `EXTREME.GEV_SF` | `x`: Finite observation, in data units; probability is zero or one outside the support.; `loc`: Finite location, in data units.; `scale`: Finite positive scale, in data units.; `shape`: Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0. | `gev_sf` |
| `EXTREME.GEV_QUANTILE` | `p`: Finite unitless probability in [0, 1]; endpoints require finite support ends.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; p = 0 requires shape > 0, and p = 1 requires shape < 0. | `gev_quantile` |
| `EXTREME.GPD_PDF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.; `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_pdf` |
| `EXTREME.GPD_LN_PDF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.; `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_ln_pdf` |
| `EXTREME.GPD_CDF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.; `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_cdf` |
| `EXTREME.GPD_SF` | `x`: Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.; `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_sf` |
| `EXTREME.GPD_QUANTILE` | `p`: Finite unitless probability in [0, 1]; p = 0 returns loc.; `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; p = 1 requires shape < 0 for a finite upper end. | `gpd_quantile` |
| `EXTREME.GEV_LOG_LIKELIHOOD` | `data`: Nonempty finite range in data units, read row by row, in any order.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_log_likelihood` |
| `EXTREME.GEV_SCORE` | `data`: Nonempty finite range in data units, read row by row, in any order.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_score` |
| `EXTREME.GEV_OBSERVED_INFORMATION` | `data`: Nonempty finite range in data units, read row by row, in any order.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_observed_information` |
| `EXTREME.GPD_LOG_LIKELIHOOD` | `data`: Nonempty finite range in data units, read row by row, in any order.; `threshold`: Finite known threshold in data units; pass observations in original units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_log_likelihood` |
| `EXTREME.GPD_SCORE` | `data`: Nonempty finite range in data units, read row by row, in any order.; `threshold`: Finite known threshold in data units; pass observations in original units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_score` |
| `EXTREME.GPD_OBSERVED_INFORMATION` | `data`: Nonempty finite range in data units, read row by row, in any order.; `threshold`: Finite known threshold in data units; pass observations in original units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gpd_observed_information` |
| `EXTREME.GEV_R_LARGEST_LOG_LIKELIHOOD` | `data`: Finite range in data units, descending within each block; length is a positive multiple of r.; `r`: Integer number of values per block, from 1 through 4294967295, unitless.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `gev_r_largest_log_likelihood` |
| `EXTREME.POINT_PROCESS_LOG_LIKELIHOOD` | `data`: Finite exceedances above threshold, in data units, row by row; may be empty.; `threshold`: Finite known threshold in data units; pass observations in original units.; `blocks`: Finite positive observation duration in blocks.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; observations must be inside the support for log densities. | `point_process_log_likelihood` |
| `EXTREME.GPD_FIT_MLE` | `data`: At least three finite, nonconstant observations >= threshold, in data units, row by row.; `threshold`: Finite known threshold in data units; pass observations in original units. | `gpd_fit_mle` |
| `EXTREME.GPD_PROFILE_LOG_LIKELIHOOD` | `data`: At least three finite, nonconstant observations >= threshold, in data units, row by row.; `threshold`: Finite known threshold in data units; pass observations in original units.; `shape`: Finite unitless shape; a finite profile requires shape > -1. | `gpd_profile_log_likelihood` |
| `EXTREME.GPD_SHAPE_PROFILE_INTERVAL` | `data`: At least three finite, nonconstant observations >= threshold, in data units, row by row.; `threshold`: Finite known threshold in data units; pass observations in original units.; `critical`: Finite positive unitless likelihood-ratio deviance. | `gpd_shape_profile_interval` |
| `EXTREME.GEV_MEAN` | `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; finite results require shape < 1. | `gev_mean` |
| `EXTREME.GEV_VARIANCE` | `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; finite results require shape < 0.5. | `gev_variance` |
| `EXTREME.GEV_L_MOMENTS` | `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; finite results require shape < 1. | `gev_l_moments` |
| `EXTREME.GPD_MEAN` | `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; finite results require shape < 1. | `gpd_mean` |
| `EXTREME.GPD_VARIANCE` | `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; finite results require shape < 0.5. | `gpd_variance` |
| `EXTREME.GPD_L_MOMENTS` | `loc`: Finite known threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape; finite results require shape < 1. | `gpd_l_moments` |
| `EXTREME.GEV_L_KURTOSIS` | `shape`: Finite unitless shape; finite results require shape < 1. | `gev_l_kurtosis` |
| `EXTREME.GPD_L_KURTOSIS` | `shape`: Finite unitless shape below 1. | `gpd_l_kurtosis` |
| `EXTREME.GEV_RETURN_LEVEL` | `period`: Finite blocks > 1.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape. | `gev_return_level` |
| `EXTREME.GEV_RETURN_LEVEL_GRADIENT` | `period`: Finite blocks > 1.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape. | `gev_return_level_gradient` |
| `EXTREME.GEV_RETURN_LEVEL_VARIANCE` | `period`: Finite blocks > 1.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape.; `cov`: Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units. | `gev_return_level_variance` |
| `EXTREME.GEV_RETURN_LEVEL_INTERVAL` | `period`: Finite blocks > 1.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape.; `cov`: Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units.; `z`: Finite positive unitless normal critical value. | `gev_return_level_interval` |
| `EXTREME.GEV_RETURN_PERIOD` | `level`: Finite level in data units.; `loc`: Finite location in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape. | `gev_return_period` |
| `EXTREME.GPD_RETURN_LEVEL` | `period`: Finite observations > 0; period * rate >= 1.; `rate`: Finite unitless exceedance probability in (0, 1].; `threshold`: Finite threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape. | `gpd_return_level` |
| `EXTREME.GPD_RETURN_LEVEL_GRADIENT` | `period`: Finite observations > 0; period * rate >= 1.; `rate`: Finite unitless exceedance probability in (0, 1].; `threshold`: Finite threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape. | `gpd_return_level_gradient` |
| `EXTREME.GPD_RETURN_LEVEL_VARIANCE` | `period`: Finite observations > 0; period * rate >= 1.; `rate`: Finite unitless exceedance probability in (0, 1].; `threshold`: Finite threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape.; `cov`: Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units. | `gpd_return_level_variance` |
| `EXTREME.GPD_RETURN_LEVEL_INTERVAL` | `period`: Finite observations > 0; period * rate >= 1.; `rate`: Finite unitless exceedance probability in (0, 1].; `threshold`: Finite threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape.; `cov`: Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units.; `z`: Finite positive unitless normal critical value. | `gpd_return_level_interval` |
| `EXTREME.GPD_RETURN_PERIOD` | `level`: Finite level in data units; at least threshold.; `rate`: Finite unitless exceedance probability in (0, 1].; `threshold`: Finite threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape. | `gpd_return_period` |
| `EXTREME.SAMPLE_L_MOMENTS` | `data`: At least 3 finite ascending values with positive L2, in data units, row by row. | `sample_l_moments` |
| `EXTREME.GEV_FIT_PWM` | `data`: At least 3 finite ascending values with positive L2, in data units, row by row. | `gev_fit_pwm` |
| `EXTREME.GPD_FIT_PWM` | `data`: At least 3 finite ascending values >= threshold with positive L2, in data units, row by row.; `threshold`: Finite threshold in data units. | `gpd_fit_pwm` |
| `EXTREME.GEV_FIT_MLE` | `data`: At least 3 finite nonconstant values in any order, in data units, row by row. | `gev_fit_mle` |
| `EXTREME.RUNS_CLUSTER_COUNT` | `data`: At least 2 finite values in time order, in data units, row by row.; `threshold`: Finite threshold in data units.; `run`: Integer non-exceedance count in [1, 4294967295]. | `runs_cluster_count` |
| `EXTREME.RUNS_EXTREMAL_INDEX` | `data`: At least 2 finite values in time order, in data units, row by row.; `threshold`: Finite threshold in data units.; `run`: Integer non-exceedance count in [1, 4294967295]. | `runs_extremal_index` |
| `EXTREME.INTERVALS_EXTREMAL_INDEX` | `data`: At least 2 finite values in time order, in data units, row by row.; `threshold`: Finite threshold in data units. | `intervals_extremal_index` |
| `EXTREME.MEAN_EXCESS` | `data`: At least 1 finite value in any order, in data units, row by row.; `threshold`: Finite threshold in data units. | `mean_excess` |
| `EXTREME.HILL_ESTIMATOR` | `data`: At least 2 finite ascending values, in data units, row by row.; `k`: Integer tail count, 1 <= k < data length; at most 4294967295. | `hill_estimator` |
| `EXTREME.MOMENT_ESTIMATOR` | `data`: At least 2 finite ascending values, in data units, row by row.; `k`: Integer tail count, 1 <= k < data length; at most 4294967295. | `moment_estimator` |
| `EXTREME.PICKANDS_ESTIMATOR` | `data`: At least 4 finite ascending values, in data units, row by row.; `k`: Integer tail count >= 1, 4k <= data length; at most 4294967295. | `pickands_estimator` |
| `EXTREME.GPD_MEAN_EXCESS` | `level`: Finite level >= threshold, below the upper endpoint, in data units.; `threshold`: Finite threshold in data units.; `scale`: Finite positive scale in data units.; `shape`: Finite unitless shape below 1. | `gpd_mean_excess` |

Scalar functions return a single cell. Fits spill a row `[loc, scale, shape]`;
`loc` and `scale` use `U`, shape is unitless. L-moments spill a row
`[l1, l2, l3, t3]`; the first three use `U` and `t3` is unitless.
L-kurtosis is unitless. Densities use `1/U`, means and levels use `U`, variances
use `U²`, and probabilities are unitless. Log densities and log-likelihoods use
densities measured in the chosen `1/U`.

Scores spill columns and observed information spills square matrices: GEV uses
`loc, scale, shape` order, GPD uses `scale, shape` order with threshold fixed.
Derivative units follow the parameters. Return-level gradients spill columns in
`loc, scale, shape` order for GEV (units `1, 1, U`) and `rate, scale, shape` order
for GPD (units `U, 1, U`). Covariance input is a symmetric 3 by 3 range in that
same parameter order, with parameter-product units. Return-level intervals spill
columns `[lower, upper]` in `U`.
`GPD_PROFILE_LOG_LIKELIHOOD` spills a row `[scale, log_likelihood]`, and
`GPD_SHAPE_PROFILE_INTERVAL` spills a column `[lower, upper]` of unitless shapes.
Return periods count blocks for GEV and observations for GPD; rate is the
probability of exceeding the threshold per observation. A finite return period
or interval is not guaranteed merely by passing valid inputs.

## Errors

| Condition | Excel cell | Hover message |
| --- | --- | --- |
| Core `invalid_input` | `#NUM!` | Input name followed by the core reason. |
| Core `no_value` (including divergent moments, overflow and unbounded endpoints) | `#NUM!` | Input name when supplied, followed by the core reason. |
| Other core errors, including `no_convergence` and wrapper `bad_call` | `#VALUE!` | Input name when supplied, followed by the reason. |

The shared runtime creates `CustomFunctions.Error` with the cell code and this
message. For example, a negative scale gives `#NUM!` with hover message
`scale: must be finite and greater than 0`. A covariance range of the wrong
size gives `#VALUE!` with `cov: must be a 3 by 3 range`. `#N/A` has an Office.js
adapter entry but no current statistical error maps to it. Ordinary JavaScript
exceptions are rethrown by the adapter. Use the hover message to identify the
argument or numerical limitation; the cell code alone does not give that detail.

## How it works

The manifest selects a long-lived shared runtime page,
[functions.html](../excel/src/functions.html). It loads Office.js and the compiled
`excel/src/register.js`. After `Office.onReady`, registration fetches
`ricemath_extreme_wasm.wasm`, loads the wrapper, calls `setEngine`, installs the
Office.js error factory, and associates every function id with its implementation.

[functions.json](../excel/generated/functions.json) is generated from the
`@customfunction`, `@param` and `@returns` JSDoc in `excel/src/functions.ts` by
`excel/tools/addin.mjs`. Do not hand-edit it. The manifest declares namespace
`EXTREME` and points to the page, registration script and metadata. The build
emits those files, compiled TypeScript, the JavaScript wrapper and the wasm module
when it has been built. There is no runtime npm dependency.

The Rust statistical code runs in the wasm module using `libm`. The Excel adapter
calls the wrapper's `f64` members, flattens input ranges, and converts result
structures to rows or columns as described above. The Node tests replay native
Rust results through the same adapter, including error codes and result layout.

## Build and sideload

These are owner steps, not deployment or installation actions run by the gate.
Use a supported Excel host, Node 22 or later with TypeScript stripping, the Rust
wasm target, and the host tools described below. From the repository root:

```sh
rustup target add wasm32-unknown-unknown
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm target/wasm/ricemath_extreme_wasm.wasm
node excel/tools/addin.mjs functions-json --check
node excel/tools/addin.mjs check-manifest
node excel/tools/addin.mjs build target/excel/dist
```

The gate also performs the offline checks and builds. For manual sideloading,
the owner serves `target/excel/dist` over HTTPS on `localhost:3000` with a
certificate trusted by the host. Serve the entire output directory so relative
JavaScript imports and the wasm fetch resolve. The URLs in
[manifest.xml](../excel/manifest.xml) are placeholders for local sideloading;
they are not deployed service addresses.

In Excel, use **Insert > Add-ins > Upload My Add-in**, select the built
`target/excel/dist/manifest.xml`, then enter a formula such as
`=EXTREME.GEV_CDF(0,0,1,0)`. The host must allow custom functions and shared
runtimes. Host and account policies may determine whether upload is available.

Online manifest validation is a separate owner check, not a gate step:

```sh
office-addin-manifest validate target/excel/dist/manifest.xml
```

The owner supplies that validator separately. The local manifest checker verifies
namespace, version, well-formed nesting and local output URLs; it does not replace
the online validator or a real Excel sideload check.

## Lint and tests

The owner installs host JavaScript tools outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. No `npm install` runs in
the gate. The TypeScript is erasable, with strict types and no runtime dependency.
The lint exception syntax is
`// eslint-disable-next-line <rule> -- <reason>`; keep any exception on the smallest
necessary line. No exception is needed for this example or its documentation test.

Run the declared project gate from the checkout:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps check that generated `functions.json` matches JSDoc, run
`tsc --strict --noEmit` for sources and tests, run the strict typescript-eslint
configuration and `prettier --check`, check the manifest, run the Node custom
function tests over wasm, and build `target/excel/dist`. The gate requires its
host tools and targets; a successful run ends with `GATE GREEN`.

The Node step discovers every `excel/tests/*.test.ts`. It checks function coverage,
f64 native-result replay, range order, spill layouts, error translation, generated
metadata, manifest checks and this document. Focused documentation checks need the
built module but no Excel:

```sh
RICEMATH_EXTREME_WASM="$PWD/target/wasm/ricemath_extreme_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

Each documentation test runs in less than one minute. `docs.test.ts` runs the
example and compares every output line with the following text block. It also
mutates each expected line in memory to prove a mismatch names its document line,
checks missing and extra lines, compares the `ts` block with the source file, and
checks every metadata id, required section and the README link.

## Example

[excel/examples/example.ts](../excel/examples/example.ts) loads the module from
its first argument and calls `setEngine`. The displayed formulas use Excel's
comma argument separator and array-constant syntax; a localized Excel setup may
use different separators. Numeric cells are printed to 12 significant digits.
Parentheses after an error show its hover message rather than cell text.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_extreme_wasm.wasm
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

The checked source:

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
