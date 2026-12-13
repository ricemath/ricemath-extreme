import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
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
    for (const [x, loc, scale, shape] of inputs) {
      assert.ok(Object.is(excel(x, loc, scale, shape), wrapper(x, loc, scale, shape)));
    }
  }
  for (const [excel, wrapper] of [pairs[0], pairs[2], pairs[3]]) {
    for (const shape of [-1, 1]) {
      const x = -2 / shape;
      assert.ok(Object.is(excel(x, 0, 1, shape), wrapper(x, 0, 1, shape)));
    }
  }
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(gate.indexOf("EXCEL_START=$SECONDS"));
assert.ok(excelGate.startsWith("EXCEL_START=$SECONDS"));
const gatePrelude = `
set -euo pipefail
step() { printf '\\n== %s\\n' "$*"; }
have() { echo "SKIPPED: $1 is not installed"; return 1; }
`;

await test("Given missing tools, when Excel gate runs, then it skips and changes no package file", async (): Promise<void> => {
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const before = await Promise.all(
    files.map((file): Promise<string> => readFile(new URL(`../${file}`, import.meta.url), "utf8")),
  );
  const result = spawnSync("bash", ["-c", gatePrelude + excelGate], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    assert.ok(result.stdout.includes(`SKIPPED: ${tool} is not installed`));
  }
  assert.ok(result.stdout.endsWith("GATE GREEN\n"));
  const after = await Promise.all(
    files.map((file): Promise<string> => readFile(new URL(`../${file}`, import.meta.url), "utf8")),
  );
  assert.deepEqual(after, before);
});

await test("Given a lint exception, when gate checks it, then missing rule or reason fails with location", (): void => {
  const start = excelGate.indexOf("if grep", excelGate.indexOf('step "Excel: eslint'));
  const end = excelGate.indexOf("require_tool eslint", start);
  assert.ok(start >= 0 && end > start, "Excel lint exception check must exist");
  const checks = excelGate.slice(start, end);
  const marker = "eslint-" + "disable";
  const prelude =
    gatePrelude +
    `
grep() {
  if [ "$1" = -rnE ]; then printf '%s\\n' "$COMMENT";
  else command grep "$@"; fi
}
`;
  for (const comment of [
    `// ${marker}`,
    `// ${marker}-next-line -- missing rule`,
    `// ${marker}-next-line no-undef`,
    `// ${marker}-next-line no-undef --   `,
    `// ${marker}-next-line no-undef -- A documented exception.`,
  ]) {
    const result = spawnSync("bash", ["-c", prelude + checks], {
      encoding: "utf8",
      env: { ...process.env, COMMENT: `excel/src/functions.ts:7:${comment}` },
      timeout: 5000,
    });
    assert.equal(result.status, comment.endsWith("exception.") ? 0 : 1, result.stderr);
    if (result.status !== 0) assert.ok(result.stdout.includes("excel/src/functions.ts:7:"));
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
            const kind = status === STATUS.INVALID_INPUT ? "invalid_input" : "no_value";
            throw new ExtremeError(status, code === "#NUM!" ? kind : "other", "scale", "reason");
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
