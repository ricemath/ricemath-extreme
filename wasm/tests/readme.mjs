// Given wasm/js/README.md, when the README test runs, then the first Node example prints the output in its comments,
// the sections are in order, every link starts with https:// and no line names the old repository name.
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

test("Given the README, when its first Node example runs, then the output equals the comments", () => {
  const match = /^## Example \(Node\)\n+```js\n([\s\S]*?)\n```/m.exec(readme);
  assert.ok(match, "no js block after ## Example (Node)");
  const code = match[1];
  const expected = code.split("\n").filter(l => l.startsWith("// > ")).map(l => l.slice(5));
  assert.ok(expected.length >= 2, "the example needs expected output in comments");
  const importLine = 'from "@ricemath/extreme"';
  assert.ok(code.includes(importLine), "example must import @ricemath/extreme");
  const dir = mkdtempSync(join(tmpdir(), "rm-extreme-readme-"));
  try {
    const entry = pathToFileURL(join(root, "wasm/js/extreme.js")).href;
    const file = join(dir, "example.mjs");
    writeFileSync(file, code.replace(importLine, `from ${JSON.stringify(entry)}`));
    const out = execFileSync("node", [file], {encoding: "utf8"}).trimEnd().split("\n");
    assert.deepEqual(out, expected);
  } finally {
    rmSync(dir, {recursive: true, force: true});
  }
});

test("Given the README, then the sections are in the order of the row", () => {
  const headings = lines.filter(l => /^#{1,2} /.test(l));
  assert.deepEqual(headings, ["# @ricemath/extreme", "## Install", "## Example (Node)", "## Example (browser)",
    "## Functions", "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence"]);
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-extreme/blob/HEAD/docs/wasm.md"));
});

test("Given the README, then every link starts with https:// and no line names the old repository", () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes(oldName), `line ${i + 1} names ${oldName}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) assert.ok(m[1].startsWith("https://"), `line ${i + 1}: link ${m[1]} is not absolute https`);
    for (const m of line.matchAll(/\b[a-z][a-z0-9+.-]*:\/\/\S+/g)) assert.ok(m[0].startsWith("https://"), `line ${i + 1}: ${m[0]}`);
  });
});
