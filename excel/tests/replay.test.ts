import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/extreme.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtureRows, numbers, results } from "./lib/fixtures.ts";

type ExcelFunction = (...args: (number | number[][])[]) => number | number[][];
const bound = functions as unknown as Record<string, ExcelFunction>;
const rows = await results();
const wasm = process.env.RICEMATH_EXTREME_WASM;
assert.ok(wasm, "RICEMATH_EXTREME_WASM must name the wasm module");
const module = await load(await readFile(wasm));
setEngine(module);

await test("Given part two, when exports are inspected, then all 28 functions exist", (): void => {
  assert.equal(Object.keys(functions).length, 28);
});

await test("Given native results, when bound functions run, then bits and Excel errors match", async (): Promise<void> => {
  const fixtures = new Map<string, string[][]>();
  const skipped = new Map<string, number>();
  let replayed = 0;
  for (const row of rows) {
    const [, , id = "", label = "", input = "", output = "", status = "", field] = row;
    const name = module.functionNames[Number(id)];
    assert.ok(name);
    const [file = "", index = ""] = label.split(":");
    const path = `${file.startsWith("values") ? "fixtures" : "data"}/${file}`;
    if (!fixtures.has(file)) fixtures.set(file, await fixtureRows(path));
    assert.equal(fixtures.get(file)?.[Number(index.split("/")[0])]?.[0], name, label);
    const fn = bound[name];
    if (!fn) {
      skipped.set(name, (skipped.get(name) ?? 0) + 1);
      continue;
    }
    const args: (number | number[][])[] = numbers(input);
    const prefix =
      name === "gpd_fit_mle"
        ? 1
        : /gpd_(profile_log_likelihood|shape_profile_interval)/.test(name)
          ? 2
          : name === "point_process_log_likelihood"
            ? 5
            : name === "gev_r_largest_log_likelihood"
              ? 4
              : /likelihood|score|information/.test(name)
                ? 3
                : 0;
    if (prefix) {
      const data = (args.splice(prefix) as number[]).map((value): number[] => [value]);
      args.unshift(data);
    }
    if (status === "0") {
      const actual = [fn(...args)].flat(2);
      const expected = numbers(output);
      assert.equal(actual.length, expected.length, label);
      expected.forEach((value, i): void => {
        assert.ok(Object.is(actual[i], value), `${label}:${i}`);
      });
    } else {
      assert.throws(
        (): unknown => fn(...args),
        {
          code: status === "1" || status === "2" ? "#NUM!" : "#VALUE!",
          ...(field === "-" ? {} : { message: new RegExp(`${field}:`) }),
        },
        label,
      );
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  assert.equal(replayed + [...skipped.values()].reduce((a, b): number => a + b, 0), rows.length);
  assert.equal((await fixtureRows("fixtures/samples")).length, 1298);
  console.log(
    `Excel replayed ${replayed} f64 lines; unbound ${JSON.stringify(Object.fromEntries(skipped))}`,
  );
});

await test("Given missing output fields, when decoded, then no hexadecimal parse occurs", (): void => {
  assert.deepEqual(numbers("-"), []);
  assert.deepEqual(numbers(""), []);
});
