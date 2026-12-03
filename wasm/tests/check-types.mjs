// Given declarations and a built module, every public value and member must agree.
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import * as wrapper from "../js/extreme.js";
const source = read(new URL("../js/extreme.js", import.meta.url), "utf8");
const types = read(new URL("../js/extreme.d.ts", import.meta.url), "utf8");
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const names = text => [...text.matchAll(/export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/g)].map(m => m[1]).sort();
assert.deepEqual(names(source), Object.keys(wrapper).sort());
assert.deepEqual(names(types), names(source));
const body = types.match(/export interface Functions \{([\s\S]*?)\n\}/);
assert.ok(body, "Functions declaration missing");
const declared = [...body[1].matchAll(/^  (\w+)\(/gm)].map(m => m[1]).sort();
const m = await wrapper.load(read(process.argv[2] ?? "target/wasm/ricemath_extreme_wasm.wasm"));
assert.deepEqual(declared, Object.keys(m.f64).sort());
assert.deepEqual(declared, Object.keys(m.f32).sort());
const pkg = JSON.parse(read(new URL("../js/package.json", import.meta.url), "utf8"));
assert.equal(pkg.private, true);
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${names(source).length} value exports, ${declared.length} precision members`);
