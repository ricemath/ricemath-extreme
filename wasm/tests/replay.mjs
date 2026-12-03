// Given native fixture calls, Wasm must return the same status, field and every bit.
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import {load, ExtremeError} from "../js/extreme.js";
const module = await WebAssembly.compile(read(process.argv[3] ?? "target/wasm/ricemath_extreme_wasm.wasm"));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const m = await load(module);
const buffer = new DataView(new ArrayBuffer(8));
function fromBits(hex) { buffer.setBigUint64(0, BigInt(`0x${hex}`)); return buffer.getFloat64(0); }
function bits(value) { buffer.setFloat64(0, value); return buffer.getBigUint64(0).toString(16).padStart(16, "0"); }
const decode = text => text === "" ? [] : text.split(",").map(hex => {
  assert.match(hex, /^[0-9a-f]{16}$/); return fromBits(hex);
});
let count = 0, end = null, differences = 0;
const seen = new Set();
function difference(text) { if (differences++ < 20) console.error(text); }
for (const line of read(process.argv[2] ?? "target/wasm/fixture_results.tsv", "utf8").trimEnd().split("\n")) {
  if (line.startsWith("END ")) {
    assert.equal(end, null, "duplicate END"); end = Number(line.slice(4)); continue;
  }
  assert.equal(end, null, "row after END");
  const fields = line.split("\t");
  assert.equal(fields.length, 8);
  const [tag, type, number, label, argumentsBits, resultsBits, status, field] = fields;
  assert.equal(tag, "R"); assert.ok(type === "f32" || type === "f64");
  const index = Number(number);
  assert.ok(Number.isInteger(index) && index >= 0 && index < m.functionNames.length);
  decode(resultsBits);
  seen.add(`${type}:${index}`); count++;
  let actual = [], actualStatus = 0, actualField = "-";
  try { actual = m[type].call(m.functionNames[index], decode(argumentsBits)); }
  catch (error) {
    if (!(error instanceof ExtremeError)) throw error;
    actualStatus = error.status; actualField = error.input || "-";
  }
  const actualBits = actual.map(bits).join(",");
  if (actualStatus !== Number(status) || actualField !== field || actualBits !== resultsBits) {
    difference(`${label} ${type} ${m.functionNames[index]}: expected ${status}/${field}/${resultsBits}; got ${actualStatus}/${actualField}/${actualBits}`);
  }
}
if (end !== count) difference(`END count ${end} differs from ${count} rows`);
for (const type of ["f64", "f32"]) for (let i = 0; i < m.functionNames.length; i++) {
  if (!seen.has(`${type}:${i}`)) difference(`no fixture line for ${type} function ${i}`);
}
for (const f of [m.f64, m.f32]) {
  assert.deepEqual([f.gevCdf(.4, .2, 1.3, .1)].map(bits), f.call("gev_cdf", [.4, .2, 1.3, .1]).map(bits));
  assert.deepEqual(Object.values(f.sampleLMoments([1, 2, 4, 8])).map(bits), f.call("sample_l_moments", [1, 2, 4, 8]).map(bits));
  assert.deepEqual(f.gpdReturnLevelGradient(50, .1, 2, 1.3, .2).map(bits), f.call("gpd_return_level_gradient", [50, .1, 2, 1.3, .2]).map(bits));
}
if (differences) { console.error(`${differences} replay differences`); process.exitCode = 1; }
else console.log(`wasm replay: ${count} fixture rows with equal bits`);
