/** Print Excel formulas using the same f64 dispatch as the add-in. */
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/extreme.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number): void {
  let value: string;
  try {
    value = calculate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    if (error.code !== "#NUM!" && error.code !== "#VALUE!") throw error;
    value = `${error.code} (${error.message})`;
  }
  console.log(`${formula.padEnd(65)} | ${value}`);
}

console.log(`${"Formula".padEnd(65)} | Value (12 significant digits) or error (hover message)`);
cell("=EXTREME.GEV_CDF(0,0,1,0)", (): number => f.gev_cdf(0, 0, 1, 0));
cell("=EXTREME.GPD_QUANTILE(0.9,0,2,0.1)", (): number => f.gpd_quantile(0.9, 0, 2, 0.1));
cell("=EXTREME.GEV_RETURN_LEVEL(100,10,2,0.1)", (): number => f.gev_return_level(100, 10, 2, 0.1));
cell("=EXTREME.GPD_MEAN(0,2,0.1)", (): number => f.gpd_mean(0, 2, 0.1));
cell("=EXTREME.MEAN_EXCESS({1,2,4,8,10},3)", (): number => f.mean_excess([[1, 2, 4, 8, 10]], 3));
cell("=EXTREME.GEV_PDF(0,0,-1,0)", (): number => f.gev_pdf(0, 0, -1, 0));
cell("=EXTREME.GEV_RETURN_LEVEL_VARIANCE(10,0,1,0,{1,0;0,1})", (): number =>
  f.gev_return_level_variance(10, 0, 1, 0, [
    [1, 0],
    [0, 1],
  ]),
);
