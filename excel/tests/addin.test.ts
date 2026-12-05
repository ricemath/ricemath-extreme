import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const excel = fileURLToPath(new URL("..", import.meta.url));
const script = join(excel, "tools", "addin.mjs");

/** Copy the add-in inputs to a scratch folder so a test can change them. */
function scratch(): string {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  for (const name of ["src", "generated", "manifest.xml", "package.json"]) {
    cpSync(join(excel, name), join(dir, name), { recursive: true });
  }
  return dir;
}

function run(dir: string, ...args: string[]): { status: number | null; output: string } {
  const r = spawnSync("node", [script, ...args], {
    env: { ...process.env, EXCEL_DIR: dir },
    encoding: "utf8",
  });
  return { status: r.status, output: r.stdout + r.stderr };
}

function edit(path: string, from: string, to: string): void {
  const text = readFileSync(path, "utf8");
  assert.ok(text.includes(from), `${from} is in ${path}`);
  writeFileSync(path, text.replace(from, to));
}

void test("Given the head, when functions-json --check runs, then it passes with 51 functions", () => {
  const r = run(scratch(), "functions-json", "--check");
  assert.equal(r.status, 0, r.output);
  assert.match(r.output, /51 functions/);
});

void test("Given one changed @param, when --check runs, then it fails and names the function", () => {
  const dir = scratch();
  edit(join(dir, "src", "functions.ts"), "@param loc Finite location, in data units.", "@param loc Changed.");
  const r = run(dir, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /function GEV_PDF/);
});

void test("Given a @param without text, when functions-json runs, then it fails and names the function", () => {
  const dir = scratch();
  edit(join(dir, "src", "functions.ts"), "@param shape Finite shape, unitless; support", "@param shape\n * support");
  edit(join(dir, "src", "functions.ts"), "@param x Finite observation, in data units; density", "@param x\n * density");
  const r = run(dir, "functions-json");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /GEV_PDF: @param x/);
});

void test("Given the manifest, when check-manifest runs, then it passes", () => {
  const r = run(scratch(), "check-manifest");
  assert.equal(r.status, 0, r.output);
});

void test("Given a wrong namespace, when check-manifest runs, then it fails", () => {
  const dir = scratch();
  edit(join(dir, "manifest.xml"), 'DefaultValue="EXTREME" />\n      </bt:ShortStrings>', 'DefaultValue="OTHER" />\n      </bt:ShortStrings>');
  const r = run(dir, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /namespace/);
});

void test("Given a URL of a file the build does not write, when check-manifest runs, then it fails", () => {
  const dir = scratch();
  edit(join(dir, "manifest.xml"), "localhost:3000/functions.json", "localhost:3000/missing.json");
  const r = run(dir, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /missing\.json/);
});

void test("Given register.ts, when its map is read, then it holds every id of functions.json and no other", () => {
  const generated = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const ids = generated.functions.map((fn) => fn.id).sort();
  const source = readFileSync(join(excel, "src", "register.ts"), "utf8");
  const mapped = [...source.matchAll(/^ {2}([A-Z][A-Z0-9_]*): f\.\w+,$/gm)].map((m) => m[1]).sort();
  assert.deepEqual(mapped, ids);
});
