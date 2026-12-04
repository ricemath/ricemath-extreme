import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/extreme.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
type Arg = number | number[][];
const bound = functions as unknown as Record<string, (...args: Arg[]) => unknown>;
const names =
  "gpd_l_kurtosis gev_return_level gpd_return_level gev_return_level_gradient gev_return_level_variance gpd_return_level_gradient gpd_return_level_variance gev_return_period gpd_return_period gev_return_level_interval gpd_return_level_interval sample_l_moments gev_fit_pwm gpd_fit_pwm gev_fit_mle runs_cluster_count runs_extremal_index intervals_extremal_index mean_excess gpd_mean_excess hill_estimator moment_estimator pickands_estimator".split(
    " ",
  );
await test("Given part 3, when exports are read, then all 23 functions exist", (): void => {
  for (const name of names) assert.equal(typeof bound[name], "function", name);
});
const path = process.env.RICEMATH_EXTREME_WASM;
assert.ok(path, "RICEMATH_EXTREME_WASM must name the wasm module");
const module = await load(await readFile(path));
setEngine(module);
const wrapper = module.f64 as unknown as Record<string, (...args: Arg[]) => unknown>;
await test("Given two valid inputs per function, when called, then wrapper bits and layouts match", (): void => {
  for (const offset of [0, 1]) {
    const data = [
      [1 + offset, 2 + offset],
      [4 + offset, 8 + offset],
    ];
    const flat = data.flat();
    const cov = [
      [1, 0, 0],
      [0, 0.1, 0],
      [0, 0, 0.01],
    ];
    for (const name of names) {
      const member = name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
      let args: Arg[], raw: Arg[];
      if (name === "gpd_l_kurtosis") args = raw = [offset / 4];
      else if (name === "gpd_mean_excess") args = raw = [2 + offset, 0, 1, 0];
      else if (retu.includes('return_')n_')n_')n_')n_')n_')n_')n_')n_')n_')) {
        args = name.startsWith("gev")
          ? [10 + offset, 0, 1, offset / 10]
          : [10 + offset, 0.5, 0, 1, offset / 10];
        if (/variance|interval/.tests('i.includes('interval')terval')terval')terval')terval')terval')terval')terval')terval')terval')) args.push(1.96);
        raw = args;
      } else {
        const tail = /gpd_fit_pwm|mean_incl.includes('runs_')des('runs_')des('runs_')des('runs_')des('runsincl.includes('estimator')des('estimator')des('estimator')des('estimator')des('estimator')des('estimator')des('estimator')des('estimator')des('estimator')des('estimator')
              ? [1]
              : [];
        args = [data, ...tail];
        raw = [...tail, [flat]];
      }
      const expected = wrapper[member]?.(...raw);
      assert.notEqual(expected, undefined, member);
      const layout =
        typeof expected === "object" && expected !== null && !Array.isArray(expected)
          ? [Object.values(expected)]
          : Array.isArray(expected)
            ? expected.map((v: number): number[] => [v])
            : expected;
      assert.deepEqual(bound[name]?.(...args), layout, name);
    }
  }
});
await test("Given invalid input in each module, when called, then Excel reports NUM", (): void => {
  for (const [name, args] of [
    ["gpd_l_kurtosis", [NaN]],
    ["gev_return_level", [1, 0, 1, 0]],
    ["sample_l_moments", [[]]],
    ["gev_fit_pwm", [[]]],
    ["gev_fit_mle", [[]]],
    ["mean_excess", [[], 0]],
  ] as [string, Arg[]][])
    assert.throws((): unknown => bound[name]?.(...args), { code: "#NUM!" }, name);
  for (const name of [
    "runs_cluster_count",
    "runs_extremal_index",
    "hill_estimator",
    "moment_estimator",
    "pickands_estimator",
  ]) {
    for (const k of [NaN, Infinity, -1, 0, 0.5, 4294967296]) {
      const args: Arg[] = name.startsWith("runs") ? [[[1, 2, 4, 8]], 0, k] : [[[1, 2, 4, 8]], k];
      assert.throws((): unknown => bound[name]?.(...args), { code: "#NUM!" }, name);
    }
  }
});
