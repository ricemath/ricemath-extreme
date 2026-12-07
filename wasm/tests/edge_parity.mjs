// Given a NaN argument or data value, each of the 20 extended functions throws the Rust
// InvalidInput kind (status low byte 1), as capi/tests/replay_extended.rs proves for C.
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import {load, ExtremeError} from "../js/extreme.js";
const start = Date.now();
const m = await load(await WebAssembly.compile(read(process.argv[2] ?? "target/wasm/ricemath_extreme_wasm.wasm")));
const data = Array.from({length: 20}, (_, i) => 1 + 0.37 * (i + 1) + 0.05 * ((i * 7) % 5));
// Descending blocks for the r-largest likelihood; exponential quantiles over 1 for the profile.
const down = data.slice().sort((x, y) => y - x);
const exp = Array.from({length: 20}, (_, i) => 1 - Math.log(1 - (i + 0.5) / 20));
const cov =[[0.1, 0, 0], [0, 0.2, 0], [0, 0, 0.01]];
// name, float arguments, call(f, args, data); data null means the function takes no data.
const calls = [
  ["gevLKurtosis", [0.1], (f, a) => f.gevLKurtosis(...a), null],
  ["gpdLKurtosis", [0.1], (f, a) => f.gpdLKurtosis(...a), null],
  ["gevScore", [0, 1, 0.1], (f, a, d) => f.gevScore(...a, d), data],
  ["gevObservedInformation", [0, 1, 0.1], (f, a, d) => f.gevObservedInformation(...a, d), data],
  ["gpdScore", [1, 1, 0.1], (f, a, d) => f.gpdScore(...a, d), data],
  ["gpdObservedInformation", [1, 1, 0.1], (f, a, d) => f.gpdObservedInformation(...a, d), data],
  ["gevReturnPeriod", [3, 0, 1, 0.1], (f, a) => f.gevReturnPeriod(...a), null],
  ["gpdReturnPeriod", [3, 0.1, 1, 1, 0.1], (f, a) => f.gpdReturnPeriod(...a), null],
  ["gevReturnLevelInterval", [10, 0, 1, 0.1, 1.96], (f, a) => f.gevReturnLevelInterval(...a.slice(0, 4), cov, a[4]), null],
  ["gpdReturnLevelInterval", [10, 0.1, 1, 1, 0.1, 1.96], (f, a) => f.gpdReturnLevelInterval(...a.slice(0, 5), cov, a[5]), null],
  ["gpdProfileLogLikelihood", [1, 0.1], (f, a, d) => f.gpdProfileLogLikelihood(...a, d), data],
  ["gpdShapeProfileInterval", [1, 3.84], (f, a, d) => f.gpdShapeProfileInterval(...a, d), exp],
  ["gevRLargestLogLikelihood", [0, 1, 0.1], (f, a, d) => f.gevRLargestLogLikelihood(2, ...a, d), down],
  ["pointProcessLogLikelihood", [1, 2, 3, 1, 0.1], (f, a, d) => f.pointProcessLogLikelihood(...a, d), data],
  ["runsClusterCount", [5], (f, a, d) => f.runsClusterCount(a[0], 2, d), data],
  ["runsExtremalIndex", [5], (f, a, d) => f.runsExtremalIndex(a[0], 2, d), data],
  ["intervalsExtremalIndex", [5], (f, a, d) => f.intervalsExtremalIndex(a[0], d), data],
  ["hillEstimator", [], (f, a, d) => f.hillEstimator(5, d), data],
  ["momentEstimator", [], (f, a, d) => f.momentEstimator(5, d), data],
  ["pickandsEstimator", [], (f, a, d) => f.pickandsEstimator(4, d), data],
];
assert.equal(calls.length, 20);
function invalid(text, thunk) {
  assert.throws(thunk, error => error instanceof ExtremeError && (error.status & 0xff) === 1, text);
}
let checks = 0;
for (const [type, f] of [["f64", m.f64], ["f32", m.f32]]) {
  for (const [name, args, call, d] of calls) {
    call(f, args, d);
    for (let i = 0; i < args.length; i++) {
      const edited = args.slice(); edited[i] = NaN;
      invalid(`${type} ${name} NaN argument ${i}`, () => call(f, edited, d)); checks++;
    }
    if (d !== null) {
      invalid(`${type} ${name} NaN data`, () => call(f, args, [NaN, ...d.slice(1)])); checks++;    }
  }
}
// The Rust error kind of each edit, as capi/tests/replay_extended.rs checks for C: per float
// argument the kinds for Infinity, -Infinity, -1 and 0, then for the data the kinds of an
// infinite first value and of an empty array. I is InvalidInput (1), V NoValue (2),
// C NoConvergence (3), and - is no error. go/edge_parity_test.go checks the same table.
const kinds = {
  gevLKurtosis: ["II--", ""],
  gpdLKurtosis: ["II--", ""],
  gevScore: ["II-- IIII IIV-", "II"],
  gevObservedInformation: ["II-- IIII IIV-", "II"],
  gpdScore: ["II-- IIII IIV-", "II"],
  gpdObservedInformation: ["II-- IIII IIV-", "II"],
  gevReturnPeriod: ["II-- II-- IIII IIV-", ""],
  gpdReturnPeriod: ["IIII IIII II-- IIII IIV-", ""],
  gevReturnLevelInterval: ["IIII II-- IIII II-- IIII", ""],
  gpdReturnLevelInterval: ["IIII IIII II-- IIII II-- IIII", ""],
  gpdProfileLogLikelihood: ["II-- IIV-", "II"],
  gpdShapeProfileInterval: ["IICV IIII", "II"],
  gevRLargestLogLikelihood: ["II-- IIII IIV-", "II"],
  pointProcessLogLikelihood: ["II-- IIII II-- IIII IIV-", "I-"],
  runsClusterCount: ["II--", "II"],
  runsExtremalIndex: ["II--", "II"],
  intervalsExtremalIndex: ["II--", "II"],
  hillEstimator: ["", "II"],
  momentEstimator: ["", "II"],
  pickandsEstimator: ["", "II"],
};
function kind(thunk) {
  try {
    thunk();
    return "-";
  } catch (error) {
    if (!(error instanceof ExtremeError)) throw error;
    return {1: "I", 2: "V", 3: "C"}[error.status & 0xff] ?? "?";
  }
}
let ranged = 0;
for (const [type, f] of [["f64", m.f64], ["f32", m.f32]]) {
  for (const [name, args, call, d] of calls) {
    const cols = args.map((_, i) => [Infinity, -Infinity, -1, 0].map(v => {
      const edited = args.slice(); edited[i] = v; ranged++;
      return kind(() => call(f, edited, d));
    }).join(""));
    assert.equal(cols.join(" "), kinds[name][0], `${type} ${name} argument kinds`);
    const data = d === null ? "" : kind(() => call(f, args, [Infinity, ...d.slice(1)])) + kind(() => call(f, args, []));
    assert.equal(data, kinds[name][1], `${type} ${name} data kinds`);
  }
  // The inputs of the Rust iteration-limit witness (tests/sverif/iteration_limit_witness.rs).
  assert.equal(kind(() => f.gevFitMle([0.5, 0.5, 0.5, 100, 100])), "C", `${type} gevFitMle`);
  assert.equal(kind(() => f.gpdFitMle(0, [1, 2, 3, 4, 1000, 1e6])), "C", `${type} gpdFitMle`);
}
assert.ok(Date.now() - start < 5000, "edge parity took 5 s or more");
console.log(`wasm edge parity: ${checks} invalid-input calls, ${ranged} range calls`);
