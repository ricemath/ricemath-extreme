// Add-in tooling: functions.json from the JSDoc, manifest check, build. Standard library only.
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = process.env.EXCEL_DIR ? resolve(process.env.EXCEL_DIR) : here;
const WASM = "ricemath_extreme_wasm.wasm";
const BASE_URL = "https://localhost:3000/";
// Files that `build` writes, relative to the output folder.
const OUTPUTS = ["functions.html", "functions.json", "manifest.xml", "excel/src/register.js", WASM];

function die(message) {
  console.error(`addin: ${message}`);
  process.exit(1);
}

function shape(type) {
  if (type === "number") return { type: "number", dimensionality: "scalar" };
  if (type === "Grid") return { type: "number", dimensionality: "matrix" };
  return die(`unsupported type ${type}`);
}

function parseBlock(block, signature) {
  const lines = block
    .split("\n")
    .map((line) => line.replace(/^\s*(\/\*\*|\*\/|\*)?\s?/, "").trim());
  const tags = [];
  const prose = [];
  for (const line of lines) {
    if (line.startsWith("@")) tags.push(line);
    else if (tags.length > 0) tags[tags.length - 1] += ` ${line}`;
    else if (line) prose.push(line);
  }
  const id = tags.find((t) => t.startsWith("@customfunction"))?.split(/\s+/)[1];
  if (!id) die("a @customfunction block has no id");
  const description = prose.join(" ").trim();
  if (!description) die(`${id}: no description`);
  const texts = new Map();
  for (const tag of tags.filter((t) => t.startsWith("@param "))) {
    const [, name, ...rest] = tag.split(/\s+/);
    if (!rest.join(" ").trim()) die(`${id}: @param ${name} has no text`);
    texts.set(name, rest.join(" ").trim());
  }
  const parameters = signature.params.map(([name, type]) => {
    const text = texts.get(name);
    if (text === undefined) die(`${id}: parameter ${name} has no @param`);
    return { name, description: text, ...shape(type) };
  });
  if (!tags.some((t) => t.startsWith("@returns"))) die(`${id}: no @returns`);
  return { id, name: id, description, parameters, result: shape(signature.result) };
}

function readFunctions() {
  const functions = [];
  const re =
    /\/\*\*((?:(?!\*\/)[\s\S])*?@customfunction(?:(?!\*\/)[\s\S])*?)\*\/(?:\s|\/\/[^\n]*)*export function (\w+)\(([\s\S]*?)\)\s*:\s*(\w+)\s*\{/g;
  const dir = join(root, "src");
  for (const file of readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    for (const m of readFileSync(join(dir, file), "utf8").matchAll(re)) {
      const params = m[3]
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => p.split(":").map((s) => s.trim()));
      functions.push(parseBlock(m[1], { params, result: m[4] }));
    }
  }
  return functions;
}

function commandFunctionsJson(check) {
  const functions = readFunctions();
  const text = `${JSON.stringify({ functions }, null, 2)}\n`;
  const path = join(root, "generated", "functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
    return;
  }
  const want = text.split("\n");
  const have = (existsSync(path) ? readFileSync(path, "utf8") : "").split("\n");
  for (let i = 0; i < Math.max(want.length, have.length); i += 1) {
    if (want[i] === have[i]) continue;
    let at = Math.min(i, want.length - 1);
    while (at > 0 && !/^ {6}"id": /.test(want[at])) at -= 1;
    const fn = /"id": "(\w+)"/.exec(want[at])?.[1] ?? "unknown";
    die(
      `functions.json differs at line ${i + 1} (function ${fn}): want ${want[i]} have ${have[i]}`,
    );
  }
  console.log(`functions.json is current (${functions.length} functions)`);
}

function checkManifest() {
  const xml = readFileSync(join(root, "manifest.xml"), "utf8");
  const stack = [];
  const tag = /<(\/?)([\w:.-]+)[^>]*?(\/?)>/g;
  for (const m of xml.replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/g, "").matchAll(tag)) {
    if (m[3]) continue;
    if (!m[1]) stack.push(m[2]);
    else if (stack.pop() !== m[2]) die(`manifest is not well formed near </${m[2]}>`);
  }
  if (stack.length > 0) die(`manifest is not well formed: <${stack.at(-1)}> is not closed`);
  if (!/<Id>[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}<\/Id>/i.test(xml)) {
    die("manifest Id is not a GUID");
  }
  if (!/id="Functions\.Namespace"\s+DefaultValue="EXTREME"/.test(xml)) {
    die("manifest namespace is not EXTREME");
  }
  const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`)) die(`manifest Version is not ${version}.0`);
  for (const m of xml.matchAll(/DefaultValue="(https:\/\/[^"]*)"/g)) {
    if (!m[1].startsWith(BASE_URL)) continue;
    if (!OUTPUTS.includes(m[1].slice(BASE_URL.length))) {
      die(`manifest URL ${m[1]} is not a build output`);
    }
  }
  console.log("manifest is valid");
}

function commandBuild(out) {
  if (!out) die("build needs an output folder");
  const dist = resolve(out);
  const repo = resolve(root, "..");
  checkManifest();
  const r = spawnSync(
    "tsc",
    ["-p", join(root, "tsconfig.json"), "--outDir", dist, "--rootDir", repo],
    {
      stdio: "inherit",
    },
  );
  if (r.status !== 0) die("tsc failed");
  const copy = (from, to) => {
    mkdirSync(dirname(join(dist, to)), { recursive: true });
    cpSync(from, join(dist, to));
  };
  copy(join(repo, "wasm/js/extreme.js"), "wasm/js/extreme.js");
  const wasm = join(repo, "target/wasm", WASM);
  if (existsSync(wasm)) copy(wasm, WASM);
  else console.log(`SKIPPED: ${WASM} is not built`);
  copy(join(root, "src/functions.html"), "functions.html");
  copy(join(root, "generated/functions.json"), "functions.json");
  copy(join(root, "manifest.xml"), "manifest.xml");
  for (const file of OUTPUTS.filter((f) => f !== WASM)) {
    if (!existsSync(join(dist, file))) die(`build output ${file} is missing`);
  }
}
const [command, arg] = process.argv.slice(2);
if (command === "functions-json") commandFunctionsJson(arg === "--check");
else if (command === "check-manifest") checkManifest();
else if (command === "build") commandBuild(arg);
else die("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
