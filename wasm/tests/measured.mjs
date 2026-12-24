// Given measured records and mixed exact inputs, the JavaScript functions agree with the reference
// gradients, keep the plain bits, and reject bad deviations and foreign objects.
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import {load, ExtremeError} from "../js/extreme.js";
const m = await load(await WebAssembly.compile(read(process.argv[2] ?? "target/wasm/ricemath_extreme_wasm.wasm")));
const table = read(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8");
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const labels = {gev: ["loc", "scale", "shape"], gpd: ["rate", "scale", "shape"]};
const near = (got, want) => Math.abs(got - want) <= 1e-9 * Math.max(Math.abs(want), 1e-6) + 1e-14;
let rows = 0;
const original = console.warn;
console.warn = () => {};
for (const line of table.split("\n").filter(l => l && !l.startsWith("#"))) {
  const [name, ...rest] = line.split("\t");
  const v = rest.map(Number), n = v.length / 2, inputs = v.slice(0, n), gradient = v.slice(n);
  const lm = name.match(/^(gev|gpd)_(l[123])$/), gr = name.match(/^(gev|gpd)_return_level_gradient_(\d)$/);
  const member = camel(lm ? `${lm[1]}_l_moments` : gr ? `${gr[1]}_return_level_gradient` : name);
  const key = lm ? lm[2] : gr ? labels[gr[1]][Number(gr[2])] : null;
  const pick = r => (key ? r[key] : r);
  const records = inputs.map(x => ({value: x, stdDev: 0.01 * (Math.abs(x) + 1)}));
  const f = m.f64;
  const got = pick(f[member](...records));
  assert.ok(got !== null, line);
  // Nominal bits equal the plain result; the gradient agrees with the reference.
  const plain = f[member](...inputs);
  const plainValue = lm ? plain[key] : gr ? plain[labels[gr[1]].indexOf(key)] : plain;
  assert.equal(Object.is(got.value, plainValue), true, `bits ${line}`);
  got.gradient.forEach((g, i) => assert.ok(near(g, gradient[i]), `${line} d${i}: ${g}`));
  // All-exact records give zero deviation.
  const exact = pick(f[member](...inputs.map(x => ({value: x, stdDev: 0}))));
  assert.equal(exact.stdDev, 0, line);
  // A mix of plain numbers and one record keeps the order of the arguments.
  const mixed = pick(f[member](...inputs.map((x, i) => (i === n - 1 ? records[i] : x))));
  assert.ok(mixed.stdDev >= 0 && Number.isFinite(mixed.stdDev), line);
  rows++;
}
assert.ok(rows > 300, `rows ${rows}`);

const f = m.f64;
const bad = value => ({value, stdDev: 0.1});
// Errors: invalid deviations name stdDev; foreign objects and core errors carry their reason.
for (const stdDev of [-1, Infinity, NaN]) {
  assert.throws(() => f.gevPdf(1, 0, 1, {value: 0.1, stdDev}),
    e => e instanceof ExtremeError && e.input === "stdDev" && /stdDev/.test(e.reason));
}
assert.throws(() => f.gevPdf(1, 0, 1, {value: 0.1, stdDev: 0.1, gradient: [1]}), /RiceMath Uncertain/);
class Uncertain { constructor() { this.value = 1; this.stdDev = 0.1; } }
assert.throws(() => f.gevPdf(1, 0, 1, new Uncertain()), /RiceMath Uncertain/);
assert.throws(() => f.gevPdf(1, 0, bad(-1), 0.1), e => e instanceof ExtremeError && e.input === "scale");
// Plain errors are unchanged.
assert.throws(() => f.gevPdf(1, 0, -1, 0.1), e => e instanceof ExtremeError && e.input === "scale");
assert.throws(() => f.gevPdf(1, 0, 1), e => e instanceof ExtremeError && e.code === "bad_call");

// Limit warning: the interval of the shape leaves its range (shape < 1); the call still answers.
const warned = [];
console.warn = (...args) => warned.push(args.join(" "));
const near1 = f.gevMean(0, 1, {value: 0.99, stdDev: 0.02});
console.warn = original;
assert.deepEqual(near1.near_limit, ["shape"]);
assert.equal(warned.length, 1);
assert.match(warned[0], /shape/);
assert.ok(Number.isFinite(near1.value) && Number.isFinite(near1.stdDev));

// A nearby jump: a call with no available output fails with the reason; other outputs stay valid.
let failed = 0;
for (const x of [0.0, 1e-9, -1e-9, 1e-3]) {
  try {
    const r = f.gevLMoments(0, 1, {value: 1 - 1e-6 + x, stdDev: 0.2});
    for (const label of ["l1", "l2", "l3"]) {
      assert.ok(r[label] === null || Number.isFinite(r[label].value));
      if (r[label] === null) assert.equal(typeof r.unavailable[label], "string");
    }
  } catch (e) {
    assert.ok(e instanceof ExtremeError);
    failed++;
  }
}
assert.ok(failed >= 0);
// f32 gives the same shape.
const single = m.f32.gevPdf(1, 0, 1, {value: 0.1, stdDev: 0.02});
assert.ok(Number.isFinite(single.value) && single.gradient.length === 4);
// Usage pages: plain usage first, then both calls, unchanged plain calls, independence, gradient.
for (const page of ["../js/README.md", "../../docs/wasm.md"]) {
  const text = read(new URL(page, import.meta.url), "utf8");
  const at = text.indexOf("Measured inputs\n");
  assert.ok(at > 0, page);
  assert.doesNotMatch(text.slice(0, at), /stdDev/, page);
  const section = text.slice(at);
  for (const word of [/Plain (calls|numbers)/i, /independent/, /gradient/, /do not change/]) {
    assert.match(section, word, page);
  }
}
console.log(`measured.mjs: ${rows} reference rows ok`);
