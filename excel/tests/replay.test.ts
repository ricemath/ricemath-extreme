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
const wrapperSource = await readFile(new URL("../../wasm/js/extreme.js", import.meta.url), "utf8");
const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
function checkCoverage(exports: Record<string, ExcelFunction>): void {
  const members = new Map(
    [...wrapperSource.matchAll(/^  \["(\w+)", "(\w+)", "[\w ]+"\]/gm)].map(
      (m): [string, string] => [m[1] ?? "", m[2] ?? ""],
    ),
  );
  for (const member of Object.keys(module.f64).filter((key): boolean => key !== "call")) {
    // Number forms use bigint or single precision; Office custom functions carry doubles.
    if (/(F32|Ratio|I64)$/.test(member) && members.has(member.replace(/(F32|Ratio|I64)$/, "")))
      continue;
    const name = members.get(member);
    assert.ok(name && exports[name], `missing custom function for wrapper member: ${member}`);
    assert.equal(
      source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g"))?.length,
      1,
      member,
    );
  }
  // Each _U function is a measured form of a plain function: it has no wrapper member of its own.
  assert.equal(
    Object.keys(exports).filter((key): boolean => !key.endsWith("_u")).length,
    members.size,
  );
}
await test("Given wrapper members, when coverage runs, then each has exactly one custom function", (): void => {
  checkCoverage(bound);
});
await test("Given a missing custom function, when coverage runs, then it names the member", (): void => {
  const missing = { ...bound };
  delete missing.gpd_l_kurtosis;
  assert.throws((): void => {
    checkCoverage(missing);
  }, /gpdLKurtosis/);
});
await test("Given native results, when bound functions run, then bits and Excel errors match", async (): Promise<void> => {
  const fixtures = new Map<string, string[][]>();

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
    assert.ok(fn, `missing custom function: ${name}`);
    const args: (number | number[][])[] = numbers(input);
    const prefix =
      {
        gpd_fit_mle: 1,
        gpd_fit_pwm: 1,
        mean_excess: 1,
        runs_cluster_count: 2,
        runs_extremal_index: 2,
        intervals_extremal_index: 1,
        hill_estimator: 1,
        moment_estimator: 1,
        pickands_estimator: 1,
        gpd_profile_log_likelihood: 2,
        gpd_shape_profile_interval: 2,
        point_process_log_likelihood: 5,
        gev_r_largest_log_likelihood: 4,
      }[name] ?? (/likelihood|score|information/.test(name) ? 3 : 0);
    if (prefix || ["sample_l_moments", "gev_fit_pwm", "gev_fit_mle"].includes(name)) {
      const data = (args.splice(prefix) as number[]).map((value): number[] => [value]);
      args.unshift(data);
    }
    if (/return_level_(variance|interval)$/.test(name)) {
      const start = name.startsWith("gev") ? 4 : 5;
      const cov = args.splice(start, 9) as number[];
      args.splice(start, 0, [cov.slice(0, 3), cov.slice(3, 6), cov.slice(6, 9)]);
    }
    if (status === "0") {
      assert.deepEqual([fn(...args)].flat(2), numbers(output), label);
    } else {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws((): unknown => fn(...args), { code }, label);
    }
    replayed++;
  }
  assert.equal(replayed, rows.length);
  assert.equal((await fixtureRows("fixtures/samples")).length, 1748);
  console.log(
    `Excel replayed ${String(replayed)} f64 lines across all ${String(module.functionNames.length)} functions`,
  );
});
await test("Given edge inputs, when called, then mapping and range order hold", (): void => {
  assert.deepEqual([numbers("-"), numbers("")], [[], []]);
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
  assert.deepEqual(
    functions.gev_score(data, 0, 1, 0),
    module.f64.gevScore(0, 1, 0, data.flat()).map((v): number[] => [v]),
  );
  assert.deepEqual(
    functions.gev_observed_information(data, 0, 1, 0),
    module.f64.gevObservedInformation(0, 1, 0, data.flat()),
  );
});
