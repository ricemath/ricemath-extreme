// Given the number-form list, every supported binding has tested forms or a documented reason.
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import test from "node:test";
import {load} from "../js/extreme.js";
const m = await load(read(process.argv[2] ?? "target/wasm/ricemath_extreme_wasm.wasm"));
test("Given an inexact integer, when a rounded ratio form runs, then it errors", () => {
  assert.equal(typeof m.f64.gevCdfRatio, "function");
  assert.throws(() => m.f64.gevCdfRatio(9007199254740993n, 0n, 1n, 0n));
});
const source = read(new URL("../js/extreme.js", import.meta.url), "utf8");
const members = new Map([...source.matchAll(/^  \["(\w+)", "(\w+)", "([\w ]+)"\]/gm)]
  .map(([, member, name, labels]) => [name, {member, labels: labels.split(" ")} ]));
const page = read(new URL("../js/README.md", import.meta.url), "utf8");
const rows = read(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8").trimEnd().split("\n")
  .slice(1).map(line => line.split("\t"));
function split(text) {
  let depth = 0, start = 0;
  const result = [];
  for (let i = 0; i < text.length; i++) {
    if ("[(".includes(text[i])) depth++;
    if ("])".includes(text[i])) depth--;
    if (text[i] === "," && depth === 0) { result.push(text.slice(start, i)); start = i + 1; }
  }
  result.push(text.slice(start));
  return result;
}
function parse(text) {
  text = text.trim().replace(/^&(?:mut )?/, "").replace(/_f64/g, "").replace(/_/g, "");
  if (text.startsWith("[")) {
    const body = text.slice(1, -1);
    const repeat = body.match(/^(.*);\s*(\d+)$/);
    return repeat ? Array.from({length: Number(repeat[2])}, () => parse(repeat[1])) : split(body).map(parse);
  }
  return text;
}
function fraction(text) {
  const [whole, decimal = ""] = text.split(".");
  return {num: BigInt(whole + decimal), den: 10n ** BigInt(decimal.length)};
}
const map = (value, fn) => Array.isArray(value) ? value.map(v => map(v, fn)) : fn(value);
const numeric = value => typeof value === "object" && !Array.isArray(value) && "num" in value
  ? Number(value.num) / Number(value.den) : value;
function compare(actual, expected) {
  if (typeof expected === "number") {
    const a = numeric(actual);
    assert.ok(Math.abs(a - expected) <= 1e-12 * Math.max(1, Math.abs(expected)), `${a} != ${expected}`);
  } else if (Array.isArray(expected)) expected.forEach((v, i) => compare(actual[i], v));
  else for (const key of Object.keys(expected)) compare(actual[key], expected[key]);
}
function outcome(fn) {
  try { return {value: fn()}; } catch (error) { return {error: error.code}; }
}
function sameCall(fn, plain) {
  const expected = outcome(plain), actual = outcome(fn);
  assert.equal(actual.error, expected.error);
  if (!expected.error) compare(actual.value, expected.value);
}
for (const [, name, , f32, , ratio, integer, , example] of rows) {
  const binding = members.get(name);
  if (!binding) {
    test(`Given ${name}, when coverage runs, then unsupported forms have a reason`, () => {
      if ([f32, ratio, integer].some(value => value !== "-")) {
        assert.ok(page.includes(`\`${name}\``), `${name} has no binding or reason`);
      }
    });
    continue;
  }
  const {member, labels} = binding;
  let args = split(example).map(parse);
  // Rust takes data first; the current JavaScript binding takes data last.
  if (labels.includes("data")) args.push(args.shift());
  const numbers = args.map(v => map(v, Number));
  for (const [suffix, present] of [["F32", f32], ["Ratio", ratio], ["I64", integer]]) {
    test(`Given ${name} ${suffix}, when its listed example runs, then it agrees with the plain call`, () => {
      for (const precision of [m.f64, m.f32]) {
        if (present === "-") { assert.equal(precision[member + suffix], undefined); continue; }
        assert.equal(typeof precision[member + suffix], "function");
        if (suffix === "F32") {
          sameCall(() => precision[member + suffix](...numbers), () => m.f32[member](...numbers));
          continue;
        }
        const converted = args.map((arg, i) => ["r", "run", "k"].includes(labels[i]) ? Number(arg)
          : map(arg, text => suffix === "I64" ? fraction(text).num : fraction(text)));
        const plain = converted.map(arg => map(arg, value => typeof value === "bigint" ? Number(value) : numeric(value)));
        sameCall(() => precision[member + suffix](...converted), () => m.f64[member](...plain));
      }
    });
  }
}
test("Given exact ratio formulas, when large integers or fractions run, then results stay exact", () => {
  for (const precision of [m.f64, m.f32]) {
    assert.deepEqual(precision.gpdMeanRatio(9007199254740993n, 2n, 0n), {num: 9007199254740995n, den: 1n});
    assert.deepEqual(precision.gpdMeanRatio(0n, {num: 1n, den: 3n}, {num: 1n, den: 2n}), {num: 2n, den: 3n});
    assert.deepEqual(precision.gpdLKurtosisRatio(0n), {num: 1n, den: 6n});
    assert.deepEqual(precision.gpdVarianceRatio(0n, 3n, 0n), {num: 9n, den: 1n});
    assert.deepEqual(precision.gpdMeanExcessRatio(5n, 1n, 2n, 0n), {num: 2n, den: 1n});
  }
});
test("Given bad number forms, when called, then bounds, zero denominators and f32 overflow error", () => {
  for (const precision of [m.f64, m.f32]) {
    for (const bad of [1n << 63n, -(1n << 63n) - 1n, {num: 1n, den: 0n}, {num: 1n, den: 1n << 63n}, 1]) {
      assert.throws(() => precision.gevCdfRatio(bad, 0n, 1n, 0n));
    }
    assert.throws(() => precision.gevCdfI64(9007199254740993n, 0n, 1n, 0n));
    assert.throws(() => precision.gevCdfF32(1e40, 0, 1, 0));
    assert.throws(() => precision.gevCdfF32(0, 0, 1));
    assert.throws(() => precision.gpdMeanRatio(0n, -1n, 0n));
    assert.deepEqual(precision.gpdMeanRatio(0n, {num: -2n, den: -3n}, 0n), {num: 2n, den: 3n});
    assert.deepEqual(precision.gpdMeanRatio(-(1n << 63n), 1n, 0n), {num: -(1n << 63n) + 1n, den: 1n});
  }
});
test("Given a rounded integer fraction, when normalized, then lossy whole inputs error", () => {
  assert.throws(() => m.f64.gevCdfRatio({num: -9007199254740993n, den: -1n}, 0n, 1n, 0n));
  assert.equal(m.f64.gevCdfRatio(9007199254740992n, 0n, 1n, 0n), 1);
  assert.throws(() => m.f64.gpdVarianceF32(0, 1e30, 0));
});
