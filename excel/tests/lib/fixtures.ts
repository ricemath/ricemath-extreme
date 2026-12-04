import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export async function fixtureRows(file: string): Promise<string[][]> {
  const text = await readFile(new URL(`../../../tests/${file}.tsv`, import.meta.url), "utf8");
  return text
    .split(/\r?\n/)
    .filter((line): boolean => !!line && !line.startsWith("#"))
    .flatMap((line): string[][] => line.split(";").map((row): string[] => row.split("\t")))
    .filter((row): boolean => !["function", "sample"].includes(row[0] ?? ""));
}

export function numbers(field: string): number[] {
  if (field === "-" || field === "") return [];
  const view = new DataView(new ArrayBuffer(8));
  return field.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

type ResultRow = [string, string, string, string, string, string, string, string];
export async function results(): Promise<ResultRow[]> {
  const path = process.env.RICEMATH_EXTREME_RESULTS;
  assert.ok(path, "RICEMATH_EXTREME_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8")).trim().split(/\r?\n/);
  const rows = lines.filter((line): boolean => line.startsWith("R\t"));
  assert.equal(lines.at(-1), `END ${String(rows.length)}`);
  assert.ok(rows.length > 0);
  return rows
    .map((line): ResultRow => {
      const fields = line.split("\t");
      assert.equal(fields.length, 8);
      return fields as ResultRow;
    })
    .filter((row): boolean => row[1] === "f64");
}
