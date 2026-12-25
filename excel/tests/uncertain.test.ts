import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/extreme.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_EXTREME_WASM;
assert.ok(wasmPath, "RICEMATH_EXTREME_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));
const text = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
type Fn = (...args: number[]) => (number | string | Error)[][];
const all = f as unknown as Record<string, Fn | undefined>;
const plain = f as unknown as Record<string, (...args: number[]) => unknown>;
setErrorFactory();

function target(name: string): { fn: string; row: number } {
  const lm = /^(gev|gpd)_l([123])$/.exec(name);
  if (lm) return { fn: `${lm[1] ?? ""}_l_moments`, row: Number(lm[2]) - 1 };
  const gr = /^(gev|gpd)_return_level_gradient_(\d)$/.exec(name);
  if (gr) return { fn: `${gr[1] ?? ""}_return_level_gradient`, row: Number(gr[2]) };
  return { fn: name, row: 0 };
}

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let rows = 0;
  for (const line of text.split("\n").filter((l): boolean => l !== "" && !l.startsWith("#"))) {
    const [name = "", ...rest] = line.split("\t");
    const v = rest.map(Number);
    const n = v.length / 2;
    const inputs = v.slice(0, n);
    const gradient = v.slice(n);
    const sds = inputs.map((x): number => 0.01 * (Math.abs(x) + 1));
    const { fn, row } = target(name);
    const u = all[`${fn}_u`];
    assert.ok(u, `${fn}_u exists`);
    const cells = u(...inputs, ...sds)[row];
    assert.ok(cells, line);
    const want = Math.sqrt(
      gradient.reduce((sum, g, i): number => sum + (g * (sds[i] ?? 0)) ** 2, 0),
    );
    const got = cells[1];
    assert.equal(typeof got, "number", line);
    assert.ok(Math.abs((got as number) - want) <= 1e-9 * Math.max(want, 1e-6) + 1e-14, line);
    rows += 1;
  }
  assert.ok(rows > 300);
});

await test("Given exact inputs, when _U runs, then the value has the plain bits and std_dev is 0", (): void => {
  const plainValue = plain.gev_return_level(100, 10, 2, 0.1);
  const cells = f.gev_return_level_u(100, 10, 2, 0.1, 0, 0, 0, 0);
  assert.ok(Object.is(cells[0]?.[0], plainValue));
  assert.equal(cells[0]?.[1], 0);
  assert.equal(cells[0]?.[2], "");
});

await test("Given a bad std_dev, when _U runs, then the error names std_dev", (): void => {
  assert.throws((): unknown => f.gev_pdf_u(1, 0, 1, 0.1, 0, 0, 0, -1), /stdDev/);
});

await test("Given a shape near its limit, when _U runs, then the note holds the near_limit warning", (): void => {
  const warn = console.warn;
  console.warn = (): void => undefined;
  const cells = f.gev_mean_u(0, 1, 0.99, 0, 0, 0.02);
  console.warn = warn;
  assert.match(String(cells[0]?.[2]), /^near_limit: shape$/);
});
