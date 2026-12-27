// Given the npm package built by wasm/build-npm.sh, when it is packed and installed offline,
// then load() with no argument and load(bytes) both give the recorded fixture bits.
// Run: node --test wasm/tests/package.mjs [fixture_results.tsv]
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const packageDir = join(root, "wasm/js");
const manifest = JSON.parse(
  readFileSync(join(packageDir, "package.json"), "utf8"),
);
const wasmName = "ricemath_extreme.wasm";
const work = mkdtempSync(join(tmpdir(), "rm-extreme-npm-"));
const env = {
  ...process.env,
  npm_config_cache: join(work, "cache"),
  npm_config_update_notifier: "false",
};
/** @param {string} command @param {string[]} args @param {string} cwd */
const run = (command, args, cwd) =>
  execFileSync(command, args, {
    cwd,
    env,
    encoding: "utf8",
    maxBuffer: 1 << 30,
    stdio: ["ignore", "pipe", "inherit"],
  });

let packed;
before(() => {
  run("bash", [join(root, "wasm/build-npm.sh")], root);
  packed = JSON.parse(
    run("npm", ["pack", "--json", "--pack-destination", work], packageDir),
  )[0];
  const project = join(work, "project");
  mkdirSync(project);
  writeFileSync(
    join(project, "package.json"),
    '{"name":"consumer","private":true,"type":"module"}\n',
  );
  run(
    "npm",
    [
      "install",
      "--offline",
      "--no-audit",
      "--no-fund",
      "--no-package-lock",
      join(work, packed.filename),
    ],
    project,
  );
});
after(() => rmSync(work, { recursive: true, force: true }));

test("Given build-npm.sh ran, then the wasm and licence files are staged in wasm/js", () => {
  for (const file of [wasmName, "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(existsSync(join(packageDir, file)), `${file} missing in wasm/js`);
  }
  for (const file of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.deepEqual(
      readFileSync(join(packageDir, file)),
      readFileSync(join(root, file)),
      `${file} differs from root`,
    );
  }
  assert.ok(WebAssembly.validate(readFileSync(join(packageDir, wasmName))));
});

test("Given package.json, then it is publishable with the root crate version", () => {
  assert.equal(manifest.private, undefined);
  assert.equal(manifest.name, "@ricemath/extreme");
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  assert.equal(manifest.version, /^version = "([^"]+)"/m.exec(cargo)?.[1]);
  assert.deepEqual(
    [...manifest.files].sort(),
    [
      "LICENSE-APACHE",
      "LICENSE-MIT",
      "NOTICE",
      "README.md",
      "extreme.d.ts",
      "extreme.js",
      wasmName,
    ].sort(),
  );
});

const rootCargo = readFileSync(join(root, "Cargo.toml"), "utf8");
const rootCargoField = (key) =>
  new RegExp(`^${key} = "([^"]+)"`, "m").exec(rootCargo)?.[1];

test("Given the root Cargo.toml, then package.json repository, homepage, bugs and version match it", () => {
  const repository = rootCargoField("repository");
  assert.ok(repository, "repository missing in root Cargo.toml");
  assert.equal(
    manifest.repository?.url,
    `git+${repository}.git`,
    "repository.url does not match Cargo.toml repository",
  );
  assert.equal(
    manifest.repository?.directory,
    "wasm/js",
    "repository.directory must be wasm/js",
  );
  assert.ok(
    manifest.homepage?.startsWith(repository),
    "homepage does not start with the Cargo.toml repository",
  );
  assert.ok(
    manifest.bugs?.url?.startsWith(repository),
    "bugs.url does not start with the Cargo.toml repository",
  );
  assert.equal(
    manifest.version,
    rootCargoField("version"),
    "version does not equal the root Cargo.toml version",
  );
});

test("Given the npm pack tarball, then no file of it names ricemath-extreme-rust", () => {
  const extracted = join(work, "tarball");
  mkdirSync(extracted);
  run("tar", ["-xzf", join(work, packed.filename), "-C", extracted], root);
  for (const entry of readdirSync(extracted, { recursive: true })) {
    const file = join(extracted, entry.toString());
    if (!statSync(file).isFile()) continue;
    assert.ok(
      !readFileSync(file, "utf8").includes("ricemath-extreme-rust"),
      `${entry} in the packed tarball names ricemath-extreme-rust (field: repository/homepage/bugs text)`,
    );
  }
});

test("Given the npm pack tarball, then it lists the wasm file and nothing outside files", () => {
  const listed = packed.files
    .map(/** @param {{path: string}} f */ (f) => f.path)
    .sort();
  assert.ok(listed.includes(wasmName));
  assert.deepEqual(listed, [...manifest.files, "package.json"].sort());
  const extracted = join(work, "tarball-licences");
  mkdirSync(extracted);
  run("tar", ["-xzf", join(work, packed.filename), "-C", extracted], root);
  for (const file of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.deepEqual(
      readFileSync(join(extracted, "package", file)),
      readFileSync(join(root, file)),
      `${file} differs in npm package`,
    );
  }
});

test("Given the installed tarball, when load() runs with no argument, then values equal the fixture bits", () => {
  const results =
    process.argv.find((arg) => arg.endsWith(".tsv")) ??
    join(root, "target/wasm/fixture_results.tsv");
  let path = results;
  if (!existsSync(results))
    ((path = join(work, "fixture_results.tsv")),
      writeFileSync(
        path,
        run(
          "cargo",
          [
            "run",
            "--locked",
            "--quiet",
            "-p",
            "ricemath-extreme-wasm",
            "--example",
            "fixture_results",
          ],
          root,
        ),
      ));
  const script = join(work, "project", "check.mjs");
  writeFileSync(
    script,
    `import {load} from "@ricemath/extreme";
import {readFileSync} from "node:fs";
const fromDefault = await load();
const wasm = new URL("node_modules/@ricemath/extreme/${wasmName}", import.meta.url);
const fromBytes = await load(readFileSync(wasm));
const index = fromDefault.functionNames.indexOf("gev_cdf");
const bits = v => { const d = new DataView(new ArrayBuffer(8)); d.setFloat64(0, v); return d.getBigUint64(0).toString(16).padStart(16, "0"); };
const fromHex = h => { const d = new DataView(new ArrayBuffer(8)); d.setBigUint64(0, BigInt("0x" + h)); return d.getFloat64(0); };
const rows = readFileSync(process.argv[2], "utf8").split("\\n").map(l => l.split("\\t"))
  .filter(f => f[0] === "R" && f[1] === "f64" && Number(f[2]) === index && f[6] === "0");
const [row] = rows;
const args = row[4].split(",").map(fromHex);
console.log(JSON.stringify({expected: row[5], noArgument: fromDefault.f64.call("gev_cdf", args).map(bits).join(","),
  bytes: fromBytes.f64.call("gev_cdf", args).map(bits).join(","), version: fromDefault.version}));
`,
  );
  const out = JSON.parse(run("node", [script, path], join(work, "project")));
  assert.match(out.expected, /^[0-9a-f]{16}$/);
  assert.equal(out.noArgument, out.expected);
  assert.equal(out.bytes, out.expected);
  assert.equal(out.version, manifest.version);
});
