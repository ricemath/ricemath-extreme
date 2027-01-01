// Given the number-form list, every supported binding has tested forms or a documented reason.
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import test from "node:test";
import {load} from "../js/extreme.js";
const m = await load(read(process.argv[2] ?? "target/wasm/ricemath_extreme_wasm.wasm"));
test("Given an inexact integer, when a rounded ratio form runs, then it errors", () => {
  assert.throws(() => m.f64.gevCdfRatio(9007199254740993n, 0n, 1n, 0n));
});
