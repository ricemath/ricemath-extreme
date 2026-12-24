// Given declarations and a built module, every public value and member must agree.
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {readFileSync as read} from "node:fs";
import * as wrapper from "../js/extreme.js";
const source = read(new URL("../js/extreme.js", import.meta.url), "utf8");
const types = read(new URL("../js/extreme.d.ts", import.meta.url), "utf8");
for (const text of [source, types]) assert.doesNotMatch(text, /export\s*(?:\{|default\b)/);
const names = text => [...text.matchAll(/export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/g)].map(m => m[1]).sort();
assert.deepEqual(names(source), Object.keys(wrapper).sort());
assert.deepEqual(names(types), names(source));
const body = types.match(/export interface Functions \{([\s\S]*?)\n\}/);
assert.ok(body, "Functions declaration missing");
const declared = [...new Set([...body[1].matchAll(/^  (\w+)\(/gm)].map(m => m[1]))].sort();
const m = await wrapper.load(read(process.argv[2] ?? "target/wasm/ricemath_extreme_wasm.wasm"));
assert.deepEqual(declared, Object.keys(m.f64).sort());
assert.deepEqual(declared, Object.keys(m.f32).sort());
const pkg = JSON.parse(read(new URL("../js/package.json", import.meta.url), "utf8"));
assert.equal(pkg.private, true);
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
// Given either prerequisite is missing, the gate suffix must skip and finish green.
const gate = read(new URL("../../tools/gate.sh", import.meta.url), "utf8");
// Keep prerequisite mocks within the Wasm checks; later language checks need the full gate setup.
const start = gate.indexOf('step "WebAssembly:');
const end = gate.indexOf('\nPATH=', start);
const finish = gate.lastIndexOf("\nprintf '\\nGATE GREEN\\n'");
assert.ok(start >= 0 && end > start && finish > end, "Wasm gate section boundaries missing");
const suffix = gate.slice(start, end) + gate.slice(finish);
assert.ok(suffix.startsWith('step "WebAssembly:'));
for (const mock of [
  'command() { if [ "$1" = -v ] && [ "$2" = node ]; then return 1; fi; builtin command "$@"; }',
  'rustup() { printf "%s\\n" x86_64-unknown-linux-gnu; }',
]) {
  const run = spawnSync("bash", ["-eu"], {input: `step() { :; }\n${mock}\n${suffix}`, encoding: "utf8"});
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, /SKIPPED:/);
  assert.ok(run.stdout.trimEnd().endsWith("GATE GREEN"));
}
console.log(`types check: ${names(source).length} value exports, ${declared.length} precision members`);
