// Given wasm/js/README.md, when the README test runs, then every example block prints the output in its `// > ` comments,
// the sections are in order, every function has a section, every link starts with https:// and no line names the old repository name.
// Run: node --test wasm/tests/readme.mjs (after wasm/build-npm.sh)
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join, resolve} from "node:path";
import {test} from "node:test";
import {fileURLToPath, pathToFileURL} from "node:url";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const readme = readFileSync(join(root, "wasm/js/README.md"), "utf8");
const lines = readme.split("\n");
const oldName = ["ricemath-extreme", "rust"].join("-");
const entry = pathToFileURL(join(root, "wasm/js/extreme.js")).href;
const importLine = 'from "@ricemath/extreme"';

function exampleBlocks() {
  const blocks = [];
  for (const match of readme.matchAll(/^( *)```js\n([\s\S]*?)\n\1```$/gm)) {
    const code = match[2].split("\n").map(l => l.slice(match[1].length)).join("\n");
    if (code.split("\n").some(l => l.startsWith("// > "))) blocks.push(code);
  }
  return blocks;
}

test("Given the README, when each example block runs, then the output equals the comments after it", () => {
  const blocks = exampleBlocks();
  assert.ok(blocks.length >= 50, `only ${blocks.length} example blocks`);
  const dir = mkdtempSync(join(tmpdir(), "rm-extreme-readme-"));
  try {
    blocks.forEach((code, i) => {
      const expected = code.split("\n").filter(l => l.startsWith("// > ")).map(l => l.slice(5));
      const body = code.includes(importLine)
        ? code.replace(/^import .*from "@ricemath\/extreme";/m, line => line.replace(importLine, `from ${JSON.stringify(entry)}`))
        : `import {load} from ${JSON.stringify(entry)};\nconst m = await load();\n${code}`;
      const file = join(dir, `example${i}.mjs`);
      writeFileSync(file, body);
      const out = execFileSync("node", [file], {encoding: "utf8"}).trimEnd().split("\n");
      assert.deepEqual(out, expected, `example block ${i + 1}:\n${code}`);
    });
  } finally {
    rmSync(dir, {recursive: true, force: true});
  }
});

test("Given the README, then the sections are in the order of the row", () => {
  const headings = lines.filter(l => /^## /.test(l));
  assert.deepEqual(headings, ["## Install", "## Quick start", "## Functions", "## Errors", "## Number types",
    "## Accuracy", "## Release notes", "## Help", "## Technical notes"]);
  assert.ok(lines[0].startsWith("# @ricemath/extreme, for "));
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-extreme/blob/main/docs/wasm.md"));
});

test("Given the type declarations, then each function has a section with the parts of the row", () => {
  const dts = readFileSync(join(root, "wasm/js/extreme.d.ts"), "utf8");
  const iface = dts.slice(dts.indexOf("export interface Functions"), dts.indexOf("export interface ExtremeModule"));
  const declared = [...iface.matchAll(/^  (\w+)\(/gm)].map(m => m[1]);
  const names = declared.filter(n => n !== "call" && !/(F32|Ratio|I64)$/.test(n));
  for (const form of declared.filter(n => /(F32|Ratio|I64)$/.test(n))) {
    assert.ok(names.includes(form.replace(/(F32|Ratio|I64)$/, "")), `no plain form for ${form}`);
    const suffix = form.match(/(F32|Ratio|I64)$/)[0];
    const section = readme.slice(readme.indexOf("## Number types"), readme.indexOf("## Accuracy"));
    assert.ok(section.includes(`\`${suffix}\``), `no number type explanation for ${form}`);
  }
  assert.ok(names.length >= 50);
  for (const name of names) {
    const start = readme.indexOf(`\n### \`${name}\`\n`);
    assert.ok(start >= 0, `no section for ${name}`);
    const next = readme.indexOf("\n#", start + 5);
    const section = readme.slice(start, next < 0 ? undefined : next);
    for (const part of ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]) {
      assert.ok(section.includes(`- **${part}:**`), `${name} has no ${part}`);
    }
  }
});

test("Given the README, then every link starts with https:// and no line names the old repository", () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes(oldName), `line ${i + 1} names ${oldName}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith("https://") || m[1].startsWith("#"), `line ${i + 1}: link ${m[1]} is not absolute https`);
    }
    for (const m of line.matchAll(/\b[a-z][a-z0-9+.-]*:\/\/\S+/g)) assert.ok(m[0].startsWith("https://"), `line ${i + 1}: ${m[0]}`);
  });
});
