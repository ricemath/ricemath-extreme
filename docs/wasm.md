# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | `wasm/` crate, calls 4-6, 15-28, 31-38 | done |
| 2 | other calls | done |
| 3 | JavaScript wrapper and declarations | done |
| 4 | wrapper gate step and fixture replay | done |
| 5 | example | done |

## Module ABI

The module has no import and no wasm-bindgen. All lists are `f64`; the `f32` call rounds each
argument to `f32`. An integer wider than 53 bits travels as its bit pattern in an `f64` slot.

Call order: `rm_extreme_wasm_args(count)` sizes the argument list and returns its address; write
the arguments there; call `rm_extreme_wasm_call(function)` or `rm_extreme_wasm_call_f32(function)`;
read the status; read `rm_extreme_wasm_result_len()` values at `rm_extreme_wasm_result_ptr()`.
Other exports: `rm_extreme_wasm_error_ptr` (the error record, the detail struct of
`docs/c-api.md`), `rm_extreme_wasm_function_count`, `rm_extreme_wasm_function_name(function)`,
`rm_extreme_wasm_status_name(status)`, `rm_extreme_wasm_version`. Addresses are `u32`.

Status: 0 is success; the C code of a core error (`docs/c-api.md`); 100 (`bad_call`) is a wrong
argument count, an unknown number, a number that a later part adds, or more than 16777216 values.
The result list is empty after an error.

A data slice is the rest of the argument list. A result struct gives its fields in order; a
matrix gives its rows.

| No. | Function | Arguments | Result |
| --- | --- | --- | --- |
| 4 | `gpd_fit_mle` | threshold, data | loc, scale, shape |
| 5 | `gev_log_likelihood` | loc, scale, shape, data | 1 value |
| 6 | `gpd_log_likelihood` | threshold, scale, shape, data | 1 value |
| 15-24 | `gev_*` (15-19), `gpd_*` (20-24): `pdf`, `ln_pdf`, `cdf`, `sf`, `quantile` | x (p), loc, scale, shape | 1 value |
| 25-28 | `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance` | loc, scale, shape | 1 value |
| 31 | `gpd_profile_log_likelihood` | threshold, shape, data | 2 values |
| 32 | `gpd_shape_profile_interval` | threshold, critical, data | 2 values |
| 33 | `gev_r_largest_log_likelihood` | r, loc, scale, shape, data | 1 value |
| 34 | `point_process_log_likelihood` | threshold, blocks, loc, scale, shape, data | 1 value |
| 35, 36 | `gev_score`, `gev_observed_information` | loc, scale, shape, data | 3, 9 values |
| 37, 38 | `gpd_score`, `gpd_observed_information` | threshold, scale, shape, data | 2, 4 values |

## JavaScript wrapper

`wasm/js/extreme.js` is an ES module for Node 22 and browsers. It exports `STATUS`,
`ExtremeError`, and `load`. The private package has no dependencies. Its hand-written
`extreme.d.ts` exports the result types and the `Functions` interface.

`await load(source)` accepts an `ArrayBuffer`, a typed array (including a view with a
nonzero byte offset), or a compiled `WebAssembly.Module`. It performs no network access.
The returned object has exactly `version`, `exports`, `functionNames`, `f64`, and `f32`.
`exports` exposes the raw module ABI; `functionNames` lists its names in number order.
Each precision has `call(name, args)`, which accepts a flat numeric list and returns a
frozen result list. Numbers are resolved from `functionNames`, never hard-coded.
The named members below take positional arguments in the listed order. `data` accepts
an array or typed array; `cov` is a three-by-three array in row order. Inputs are not
sorted or changed. The module rounds inputs and results for `f32`.

Named scalar results are numbers. Fits return frozen `Params` objects with `loc`,
`scale`, `shape`; L-moments return frozen `LMoments` objects with `l1`, `l2`, `l3`, `t3`.
Other lists are frozen arrays; information matrices have frozen rows. Results are
copied, so later calls and memory growth do not change them. Views are created after
export calls, since those calls may grow memory.

| Member | Module function | Arguments |
| --- | --- | --- |
| sampleLMoments | sample_l_moments | data |
| gevFitPwm | gev_fit_pwm | data |
| gpdFitPwm | gpd_fit_pwm | threshold, data |
| gevFitMle | gev_fit_mle | data |
| gpdFitMle | gpd_fit_mle | threshold, data |
| gevLogLikelihood | gev_log_likelihood | loc, scale, shape, data |
| gpdLogLikelihood | gpd_log_likelihood | threshold, scale, shape, data |
| meanExcess | mean_excess | threshold, data |
| gevReturnLevel | gev_return_level | period, loc, scale, shape |
| gpdReturnLevel | gpd_return_level | period, rate, threshold, scale, shape |
| gpdMeanExcess | gpd_mean_excess | level, threshold, scale, shape |
| gevReturnLevelGradient | gev_return_level_gradient | period, loc, scale, shape |
| gevReturnLevelVariance | gev_return_level_variance | period, loc, scale, shape, cov |
| gpdReturnLevelGradient | gpd_return_level_gradient | period, rate, threshold, scale, shape |
| gpdReturnLevelVariance | gpd_return_level_variance | period, rate, threshold, scale, shape, cov |
| gevPdf, gevLnPdf, gevCdf, gevSf | gev_pdf, gev_ln_pdf, gev_cdf, gev_sf | x, loc, scale, shape |
| gevQuantile | gev_quantile | p, loc, scale, shape |
| gpdPdf, gpdLnPdf, gpdCdf, gpdSf | gpd_pdf, gpd_ln_pdf, gpd_cdf, gpd_sf | x, loc, scale, shape |
| gpdQuantile | gpd_quantile | p, loc, scale, shape |
| gevMean, gevVariance | gev_mean, gev_variance | loc, scale, shape |
| gpdMean, gpdVariance | gpd_mean, gpd_variance | loc, scale, shape |
| gevLMoments, gpdLMoments | gev_l_moments, gpd_l_moments | loc, scale, shape |
| gpdProfileLogLikelihood | gpd_profile_log_likelihood | threshold, shape, data |
| gpdShapeProfileInterval | gpd_shape_profile_interval | threshold, critical, data |
| gevRLargestLogLikelihood | gev_r_largest_log_likelihood | r, loc, scale, shape, data |
| pointProcessLogLikelihood | point_process_log_likelihood | threshold, blocks, loc, scale, shape, data |
| gevScore, gevObservedInformation | gev_score, gev_observed_information | loc, scale, shape, data |
| gpdScore, gpdObservedInformation | gpd_score, gpd_observed_information | threshold, scale, shape, data |
| gevLKurtosis, gpdLKurtosis | gev_l_kurtosis, gpd_l_kurtosis | shape |
| gevReturnPeriod | gev_return_period | level, loc, scale, shape |
| gpdReturnPeriod | gpd_return_period | level, rate, threshold, scale, shape |
| gevReturnLevelInterval | gev_return_level_interval | period, loc, scale, shape, cov, z |
| gpdReturnLevelInterval | gpd_return_level_interval | period, rate, threshold, scale, shape, cov, z |
| runsClusterCount, runsExtremalIndex | runs_cluster_count, runs_extremal_index | threshold, run, data |
| intervalsExtremalIndex | intervals_extremal_index | threshold, data |
| hillEstimator, momentEstimator, pickandsEstimator | hill_estimator, moment_estimator, pickands_estimator | k, data |

`ExtremeError extends Error` has `status` (the full C code, including argument position),
`code` (the module's status name), `input` (the detail field), and `reason` (the detail reason).
For example, invalid scale has status 769 and code `invalid_input` in a density call.
An unknown function name throws status `STATUS.BAD_CALL` (100), code `bad_call`, and
an empty input before any module call. Wrong argument counts also give status 100.

## Measured inputs

Plain calls take numbers and give one number:

```js
console.log(module.f64.gevReturnLevel(100, 10, 2, 0.1));
// > 21.681952475926458
```

The same members accept `{ value, stdDev }` records in place of numbers, in the same argument order. The measured export is `rm_extreme_wasm_call_u` (and `rm_extreme_wasm_call_u_f32`); its argument list holds the values, then the standard deviations. Both calls side by side:

```js
const loc = { value: 10, stdDev: 0.5 }, scale = { value: 2, stdDev: 0.2 };
const plain = module.f64.gevReturnLevel(100, 10, 2, 0.1);
const r = module.f64.gevReturnLevel(100, loc, scale, 0.1);
console.log(plain, r.value, r.stdDev);
// > 21.681952475926458 21.681952475926458 1.270700647870317
```

Plain calls do not change. The inputs are independent: no correlation is assumed between records, and a plain number is exact. For correlated inputs, take `r.gradient` (one slope for each input in call order) and compute the variance `g^T C g` with your own covariance matrix. With a correlation of 0.8 between `loc` and `scale`, the standard deviation of the result is 1.596632811441679. A RiceMath Uncertain object is rejected, because it would lose the correlation.

## Install from npm

```sh
npm install @ricemath/extreme
```

Use Node 22 or later. The package is an ES module.
The npm page is https://www.npmjs.com/package/@ricemath/extreme.

## Build from source

The owner installs the target as a toolchain setup step:

```sh
rustup target add wasm32-unknown-unknown
```

From the repository root, build the module offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm`.
The gate also copies it to `target/wasm/ricemath_extreme_wasm.wasm`.

## Use from Node

Use Node 22 or later. Load caller-supplied bytes with the local ES module wrapper:

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/extreme.js";
const module = await load(await readFile("target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm"));
console.log(module.f64.gevCdf(0, 0, 1, 0));
```

Run this code from the repository root with `node --input-type=module`, or save
it as an `.mjs` file at that root. The wrapper does not fetch the module.

## Rules

- Use one instance per thread. Calls share the instance's argument, result and
  error buffers; do not overlap raw ABI calls on the same instance.
- The import list is empty (`[]`): no WASI, JavaScript imports or wasm-bindgen
  runtime is required. The wrapper instantiates with `{}`.
- Both precisions use JavaScript numbers and `f64` ABI slots. An `f32` call
  rounds each input to `f32` and widens the `f32` result to a JavaScript number.
- A flat call accepts at most 16,777,216 argument values, including scalar
  prefixes before sample data. Larger lists give `bad_call`.
- A panic traps as a `WebAssembly.RuntimeError`; it is not an `ExtremeError`.
  Normal core errors throw `ExtremeError` with `status`, `code`, `input` and `reason`.
- The JavaScript package has no dependencies. Install it from npm as `@ricemath/extreme`.

## Example

[wasm/js/example.mjs](../wasm/js/example.mjs) reads the module path from its first
argument. It calls distribution, return-level, sample L-moment and threshold
members, then prints the details of an invalid scale error. Every printed
numeric result comes from the module.

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm
```

The gate runs this example and compares its output with the following block.
Missing Node or the target prints `SKIPPED:` under the same conditions as replay.

<!-- expected output of wasm/js/example.mjs -->
```text
gevCdf: 0.36787944117144233
gpdQuantile (f32): 5.178508281707764
gevReturnLevel: 21.681952475926458
sampleLMoments: {"l1":5,"l2":2.5,"l3":0.7000000000000002,"t3":0.2800000000000001}
meanExcess: 4.333333333333333
gevPdf error: status=769 code=invalid_input input=scale reason=must be finite and greater than 0
```

### Focused checks

Focused checks (Node scripts, each below one minute): given the built module, loading
and calling two members prints core results; invalid input and an unknown name throw
the stated errors; declaration members equal runtime members, including `call`.

```sh
node --input-type=module -e 'import {readFileSync as read} from "node:fs"; import {load} from "./wasm/js/extreme.js"; const m=await load(read("target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm")); console.log(m.f64.gevCdf(0,0,1,0),m.f32.gpdMean(0,1,0));'
node --input-type=module <<'JS'
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import {load, ExtremeError, STATUS} from "./wasm/js/extreme.js";
const m = await load(read("target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm"));
for (const f of [m.f64, m.f32]) {
  assert.throws(() => f.gevPdf(0,0,-1,0), e => e instanceof ExtremeError && e.status === 769 && e.code === "invalid_input" && e.input === "scale" && !!e.reason);
  f.call("gpd_mean", [0,1,0]);
  assert.throws(() => f.call("unknown", []), e => e instanceof ExtremeError && e.status === STATUS.BAD_CALL && e.code === "bad_call");
  assert.equal(m.exports.rm_extreme_wasm_result_len(), 1);
  assert.equal(new Float64Array(m.exports.memory.buffer, m.exports.rm_extreme_wasm_result_ptr(), 1)[0], 1);
}
const declared = [...read("wasm/js/extreme.d.ts", "utf8").split("export interface Functions {")[1].split("\n}")[0].matchAll(/^  (\w+)\(/gm)].map(m => m[1]).sort();
assert.deepEqual(declared, Object.keys(m.f64).sort());
assert.deepEqual(declared, Object.keys(m.f32).sort());
console.log("errors and declaration members: PASS");
const rows = [...read("wasm/js/extreme.js", "utf8").matchAll(/^  \["(\w+)", "(\w+)", "([^"]+)"\],$/gm)];
assert.equal(rows.length, m.functionNames.length);
const data = Array.from({length:40}, (_,i) => m.f64.gpdQuantile((i+.5)/40,0,1,.3));
const values = {data,loc:0,threshold:0,scale:1,shape:.2,x:.6,p:.6,period:50,rate:.1,level:2,critical:3.84,r:2,blocks:4,run:1,k:2,cov:[[.1,0,0],[0,.2,.01],[0,.01,.05]],z:1.96};
for (const f of [m.f64, m.f32]) for (const [,member,name,names] of rows) {
  const args = names.split(" ").map(n => values[n]);
  if (name === "gev_r_largest_log_likelihood") args[args.length-1] = [...data].reverse();
  const raw = f.call(name, args.flat(Infinity)), actual = f[member](...args);
  assert.deepEqual(typeof actual === "number" ? [actual] : Array.isArray(actual) ? actual.flat() : Object.values(actual), raw);
  if (typeof actual === "object") assert.ok(Object.isFrozen(actual));
}
const saved = m.f64.gevLMoments(0,1,.2), snapshot = Object.values(saved), old = m.exports.memory.buffer;
m.f64.call("mean_excess", [0,...Array(200000).fill(1)]);
assert.notEqual(m.exports.memory.buffer, old);
assert.deepEqual(Object.values(saved), snapshot);
m.exports.memory.grow(1);
assert.equal(m.f32.gpdMean(0,1,0), 1);
const bytes = read("target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm");
const padded = Buffer.concat([Buffer.alloc(7), bytes]);
for (const source of [bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength), await WebAssembly.compile(bytes), padded.subarray(7)]) {
  assert.equal((await load(source)).f64.gpdMean(0,1,0), 1);
}
console.log("102 named calls, memory growth, snapshots, all load forms: PASS");
JS
nice -n 10 tools/gate.sh
```

## Tests and proof of equal bits

Given Node and `wasm32-unknown-unknown`, `tools/gate.sh` builds the release module,
copies it to `target/wasm/`, and runs `wasm/tests/check-types.mjs` and
`wasm/tests/replay.mjs`. Missing Node or the target prints `SKIPPED:`. The final
successful gate line is `GATE GREEN`.

The native `wasm/examples/fixture_results.rs` includes both precisions of the
18 fixture files. It consumes all 698 sample values from `samples.tsv`, checks
sample indices, expands packed cases, and calls the numbered ABI dispatcher.
Every value row must succeed; every error row must return its stated error kind
and input field. `BadCall` fails the example. It writes 15,411 `R` records and
`END 15411`. Sample rows supply call inputs rather than separate function calls.

Each tab-separated record is `R`, precision, function number, case identifier,
comma-separated argument bits, comma-separated result bits, decimal status,
and detail field (`-` when absent). Every bit pattern has 16 hexadecimal digits,
including widened f32 inputs and outputs. An empty list is an empty column.
This stream is also suitable for other language replays.

Given that stream, `replay.mjs` checks the module has no imports, calls every
record through `load` and `call`, and compares status, detail field, and exact
result bits, including NaNs and signed zero. It rejects a missing or incorrect
`END` count and missing coverage for any function in either precision; it prints
at most 20 differences. Three named members (scalar, L-moments, gradient) are
also checked against `call` in each precision. Success prints
`wasm replay: 15411 fixture rows with equal bits`.

Given the wrapper and declarations, `check-types.mjs` compares declared value
exports with the imported namespace, and `Functions` with both runtime member
sets. It rejects export lists and default exports, and checks the package is
private with no dependencies. It also executes the gate suffix with each missing
prerequisite simulated, requiring `SKIPPED:` and a final `GATE GREEN`. Success prints
`types check: 3 value exports, 52 precision members`.

Focused runs after building the module:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-extreme-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/check-types.mjs
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
```

These checks establish equality on the fixture cases, rather than an exhaustive
proof over all inputs. The existing Rust tests independently check fixture
accuracy; this replay checks the binding and compilation to WebAssembly.
