/** Keep the Excel guide, executable example, and function catalog together. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { fileURLToPath } from "node:url";

const marker = "<!-- expected output of excel/examples/example.ts -->";
const doc = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");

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
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${section}\n`), `missing section ${section}`);
  }
  assert.match(doc, /owner steps/i);
  assert.match(doc, /office-addin-manifest validate/);
  assert.doesNotMatch(doc, /TODO/);
});

await test("Given the README, when read, then the Excel binding section occurs once", async (): Promise<void> => {
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.equal(readme.split("\n### Excel (Office add-in)\n").length, 2);
  assert.equal(readme.split("[docs/excel.md](docs/excel.md)").length, 2);
  const languages = readme.split("\n## Other languages\n")[1]?.split("\n## ")[0] ?? "";
  const section = languages.split("\n### Excel (Office add-in)\n")[1]?.split("\n### ")[0] ?? "";
  assert.ok(section.includes("[docs/excel.md](docs/excel.md)"));
});
