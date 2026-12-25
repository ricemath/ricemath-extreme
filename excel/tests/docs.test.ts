/** Keep the Excel guide, executable example, and function catalog together. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/extreme.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const marker = "<!-- expected output of excel/examples/example.ts -->";
const doc = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");

function outputBlock(text: string): { lines: string[]; firstLine: number } {
  const start = text.indexOf(marker);
  assert.ok(start >= 0, "example output marker exists");
  const match =
    /^<!-- expected output of excel\/examples\/example.ts -->\s*```text\n([\s\S]*?)\n```/m.exec(
      text.slice(start),
    );
  assert.ok(match, "text block follows example output marker");
  const prefix = text.slice(0, start) + match[0].slice(0, match[0].indexOf("```text\n") + 8);
  return { lines: match[1]?.split("\n") ?? [], firstLine: prefix.split("\n").length };
}

function checkOutput(text: string, output: string): void {
  const { lines, firstLine } = outputBlock(text);
  const actual = output.replace(/\n$/, "").split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++) {
    assert.equal(actual[i], lines[i], `docs/excel.md line ${String(firstLine + i)}`);
  }
}

await test("Given the head, when the example runs, then its output equals the documented table", (): void => {
  const wasm = process.env.RICEMATH_EXTREME_WASM;
  assert.ok(wasm, "RICEMATH_EXTREME_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  checkOutput(doc, result.stdout);
});

await test("Given one changed output line, when compared, then the failure names that document line", (): void => {
  const { lines, firstLine } = outputBlock(doc);
  assert.ok(lines.length >= 8, "header, five formulas, and two errors");
  assert.equal(
    doc.split("\n")[firstLine - 1],
    lines[0],
    "reported line is the actual document line",
  );
  for (let i = 0; i < lines.length; i++) {
    const changed = [...lines];
    changed[i] = `${changed[i] ?? ""} changed`;
    const mutated = doc.replace(lines.join("\n"), changed.join("\n"));
    assert.throws(
      (): void => {
        checkOutput(mutated, `${lines.join("\n")}\n`);
      },
      { message: new RegExp(`docs/excel\\.md line ${String(firstLine + i)}\\b`) },
    );
  }
  assert.throws((): void => {
    checkOutput(doc, `${lines.slice(0, -1).join("\n")}\n`);
  });
  assert.throws((): void => {
    checkOutput(doc, `${lines.join("\n")}\nextra\n`);
  });
});

await test("Given the example source, when the ts block is read, then it equals the file", async (): Promise<void> => {
  const source = await readFile(new URL("../examples/example.ts", import.meta.url), "utf8");
  const blocks = [...doc.matchAll(/^```ts\n([\s\S]*?)^```/gm)];
  assert.equal(blocks.length, 1);
  assert.equal(blocks[0]?.[1], source);
});

await test("Given the guide, when checked, then every function id and required section is documented", async (): Promise<void> => {
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; parameters: { name: string }[] }[] };
  // The _U functions share one section, "Uncertainty"; each plain function has its own.
  metadata.functions = metadata.functions.filter((fn): boolean => !fn.id.endsWith("_U"));
  for (const fn of metadata.functions) {
    const row = doc
      .split("\n")
      .find((line): boolean => line.startsWith(`| \`EXTREME.${fn.id}\` |`));
    assert.ok(row, `missing Excel function ${fn.id}`);
    assert.ok(row.includes(`\`${fn.id.toLowerCase()}\``), `Rust function for ${fn.id}`);
    for (const param of fn.parameters)
      assert.ok(row.includes(`\`${param.name}\``), `${fn.id}: ${param.name}`);
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(doc.includes(`\n## ${section}\n`), `missing section ${section}`);
  }
  for (const section of ["How it works", "Build and sideload", "Lint and tests"]) {
    assert.ok(doc.includes(`\n### ${section}\n`), `missing section ${section}`);
  }
  for (const fn of metadata.functions) {
    const head = doc.indexOf(`\n### \`${fn.id}\`\n`);
    assert.ok(head >= 0, `missing function section ${fn.id}`);
    const body = doc.slice(head + 1).split("\n### ")[0] ?? "";
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ])
      assert.ok(body.includes(`**${label}:**`), `${fn.id}: no ${label}`);
    for (const param of fn.parameters)
      assert.ok(body.includes(`| \`${param.name}\` |`), `${fn.id}: input ${param.name}`);
  }
  assert.match(doc, /owner steps/i);
  assert.match(doc, /office-addin-manifest validate/);
  assert.doesNotMatch(doc, /TODO/);
});

await test("Given the README, when read, then the Excel binding section occurs once", async (): Promise<void> => {
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  const link = "https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md";
  assert.ok(readme.includes(`(${link})`));
  assert.ok(!readme.includes("\n## Other languages\n"));
});

function splitArgs(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let current = "";
  for (const ch of text) {
    if (ch === "{") depth++;
    if (ch === "}") depth--;
    if (ch === "," && depth === 0) {
      parts.push(current);
      current = "";
    } else current += ch;
  }
  parts.push(current);
  return parts;
}

function parseArg(text: string): number | number[][] {
  const t = text.trim();
  if (!t.startsWith("{")) return Number(t);
  return t
    .slice(1, -1)
    .split(";")
    .map((row): number[] => row.split(",").map(Number));
}

function show(value: unknown): string {
  if (typeof value === "number") return value.toPrecision(12);
  if (!Array.isArray(value)) return String(value);
  return (value as unknown[])
    .map((row): string =>
      Array.isArray(row) ? (row as unknown[]).map(show).join(" | ") : show(row),
    )
    .join("\n");
}

function replay(formula: string): string {
  const match = /^=EXTREME\.(\w+)\((.*)\)$/.exec(formula);
  assert.ok(match, `formula shape: ${formula}`);
  const table = functions as unknown as Record<string, (...args: unknown[]) => unknown>;
  const fn = table[(match[1] ?? "").toLowerCase()];
  assert.ok(fn, `adapter function for ${formula}`);
  try {
    return show(fn(...splitArgs(match[2] ?? "").map(parseArg)));
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    return `${String(error.code)} (${error.message})`;
  }
}

await test("Given each function example, when replayed through the add-in code, then the printed result equals the page", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_EXTREME_WASM;
  assert.ok(wasm, "RICEMATH_EXTREME_WASM must name the wasm module");
  setEngine(await load(await readFile(wasm)));
  const blocks = [
    ...doc.matchAll(/<!-- example: (\w+) -->\n```excel\n(.*)\n```\n\n```text\n([\s\S]*?)\n```\n/g),
  ];
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const plainCount = metadata.functions.filter((fn): boolean => !fn.id.endsWith("_U")).length;
  assert.equal(blocks.length, plainCount, "one example per function");
  for (const block of blocks) {
    const id = block[1] ?? "";
    assert.ok(block[2]?.startsWith(`=EXTREME.${id}(`), `example of ${id}`);
    assert.equal(replay(block[2] ?? ""), block[3], `docs/excel.md example ${id}`);
  }
});

await test("Given the guide, when read, then the Uncertainty section lists each _U function and the unchanged-formula sentence", (): void => {
  const head = doc.indexOf("\n## Uncertainty\n");
  assert.ok(head >= 0, "missing section Uncertainty");
  const body = doc.slice(head + 1).split("\n## ")[0] ?? "";
  assert.ok(body.includes("Existing formulas do not change."));
  assert.ok(body.includes("a cell holds one number"));
  for (const match of source.matchAll(/@customfunction (\w+_U)\b/g)) {
    assert.ok(
      body.includes(`\`EXTREME.${match[1] ?? ""}\``),
      `Uncertainty lists ${match[1] ?? ""}`,
    );
  }
  assert.ok(
    body.indexOf("=EXTREME.GEV_RETURN_LEVEL(") < body.indexOf("=EXTREME.GEV_RETURN_LEVEL_U("),
  );
});
