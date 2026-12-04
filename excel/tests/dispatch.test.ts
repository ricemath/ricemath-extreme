import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { ExtremeError, load, STATUS } from "../../wasm/js/extreme.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { gev_pdf, gev_ln_pdf, gev_cdf, gev_sf } from "../src/functions.ts";

await test("Given no engine, when engine is read, then it throws", (): void => {
  assert.throws((): unknown => engine(), /engine.*not.*set/i);
});

const wasmPath = process.env.RICEMATH_EXTREME_WASM;
assert.ok(wasmPath, "RICEMATH_EXTREME_WASM must name the wasm module");
const module = await load(await readFile(wasmPath));
setEngine(module);

await test("Given wasm, when GEV functions run, then f64 bits match", (): void => {
  assert.equal(engine(), module);
  const pairs = [
    [gev_pdf, module.f64.gevPdf],
    [gev_ln_pdf, module.f64.gevLnPdf],
    [gev_cdf, module.f64.gevCdf],
    [gev_sf, module.f64.gevSf],
  ] as const;
  const inputs = [
    [0, 0, 1, 0],
    [2, 1, 3, 0.25],
    [-1, 0, 2, -0.25],
    [100, 0, 1, 0],
    [1, 0, 1, 1e-12],
    [1, 0, 1, -1e-12],
  ] as const;
  for (const [excel, wrapper] of pairs) {
    for (const args of inputs) assert.ok(Object.is(excel(...args), wrapper(...args)));
  }
  for (const [excel, wrapper] of [pairs[0], pairs[2], pairs[3]]) {
    for (const shape of [-1, 1]) {
      const x = -2 / shape;
      assert.ok(Object.is(excel(x, 0, 1, shape), wrapper(x, 0, 1, shape)));
    }
  }
});

await test("Given invalid inputs or no value, when called, then NUM names the input", (): void => {
  assert.throws((): number => gev_pdf(0, 0, 0, 0), { code: "#NUM!", message: /scale/ });
  assert.throws((): number => gev_cdf(NaN, 0, 1, 0), { code: "#NUM!", message: /x/ });
  assert.throws((): number => gev_ln_pdf(-2, 0, 1, 1), { code: "#NUM!", message: /x/ });
});

await test("Given errors, when mapped, then the factory receives the code and input", (): void => {
  setErrorFactory((code, message): Error => new TypeError(`${code}: ${message}`));
  try {
    for (const status of [
      STATUS.INVALID_INPUT,
      STATUS.NO_VALUE,
      STATUS.NO_CONVERGENCE,
      STATUS.NULL_POINTER,
      STATUS.PANIC,
      STATUS.UNKNOWN_ERROR,
      STATUS.BAD_CALL,
    ]) {
      const code =
        status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): unknown =>
          call((): never => {
            throw new ExtremeError(status, "test", "scale", "reason");
          }),
        { name: "TypeError", message: `${code}: scale: reason` },
      );
    }
    assert.equal(
      call((): number => 42),
      42,
    );
    for (const error of [new Error("unchanged"), new TypeError("unchanged")]) {
      assert.throws(
        (): unknown =>
          call((): never => {
            throw error;
          }),
        (caught: unknown): boolean => caught === error,
      );
    }
  } finally {
    setErrorFactory();
  }
});
