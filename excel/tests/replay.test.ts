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
  assert.deepEqual(Object.keys(functions).sort(), [
    "gev_pdf", "gev_ln_pdf", "gev_cdf", "gev_sf", "gev_quantile",
    "gpd_pdf", "gpd_ln_pdf", "gpd_cdf", "gpd_sf", "gpd_quantile",
    "gev_log_likelihood", "gpd_log_likelihood", "gev_r_largest_log_likelihood",
    "point_process_log_likelihood", "gev_score", "gev_observed_information",
    "gpd_score", "gpd_observed_information", "gpd_fit_mle",
    "gpd_profile_log_likelihood", "gpd_shape_profile_interval", "gev_mean",
    "gev_variance", "gpd_mean", "gpd_variance", "gev_l_moments", "gpd_l_moments",
    "gev_l_kurtosis",
  ].sort());
});
await test("Given native results, when bound functions run, then bits and Excel errors match", async (): Promise<void> => {
  const fixtures = new Map<string, string[][]>();
  const skipped = new Map<string, number>();
  let replayed = 0;
  for (const row of rows) {
    const [, , id, label, input, output, status] = row;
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
      {
        gpd_fit_mle: 1,
        gpd_profile_log_likelihood: 2,
        gpd_shape_profile_interval: 2,
        point_process_log_likelihood: 5,
        gev_r_largest_log_likelihood: 4,
      }[name] ?? (/likelihood|score|information/.test(name) ? 3 : 0);
    if (prefix) {
      const data = (args.splice(prefix) as number[]).map((value): number[] => [value]);
      args.unshift(data);
    }
    if (status === "0") {
      assert.deepEqual([fn(...args)].flat(2), numbers(output), label);
    } else {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws((): unknown => fn(...args), { code }, label);
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  assert.equal(replayed + [...skipped.values()].reduce((a, b): number => a + b, 0), rows.length);
  assert.equal((await fixtureRows("fixtures/samples")).length, 1298);
  console.log(
    `Excel replayed ${String(replayed)} f64 lines; unbound ${JSON.stringify(Object.fromEntries(skipped))}`,
  );
});
await test("Given edge inputs, when called, then mapping and range order hold", (): void => {
  assert.deepEqual(numbers("-"), []);
  assert.deepEqual(numbers(""), []);
  for (const r of [NaN, Infinity, -1, 0, 0.5, 4294967296]) {
    assert.throws((): number => functions.gev_r_largest_log_likelihood([[1, 0]], r, 0, 1, 0), {
      code: "#NUM!",
    });
  }
  const data = [
    [0, 1],
    [2, 3],
  ];
  const expected = module.f64.gevLogLikelihood(0, 1, 0, data.flat());
  assert.equal(functions.gev_log_likelihood(data, 0, 1, 0), expected);
});
await test("Given structured results, when spilled, then field order and dimensions hold", (): void => {
  const moments = module.f64.gevLMoments(0, 1, 0);
  assert.deepEqual(functions.gev_l_moments(0, 1, 0), [[moments.l1, moments.l2, moments.l3, moments.t3]]);
  const data = [[0, 1], [2, 3]];
  assert.deepEqual(functions.gev_score(data, 0, 1, 0), module.f64.gevScore(0, 1, 0, data.flat()).map((v): number[] => [v]));
  assert.deepEqual(functions.gev_observed_information(data, 0, 1, 0), module.f64.gevObservedInformation(0, 1, 0, data.flat()));
});
