// Regression tests for the gate's early failures; no build tools are executed.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const gate = resolve('tools/gate.sh');
const tools = `c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint
mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy
podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc`.split(/\s+/);
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function sandbox({ missingTool, missingTarget, rustupFails, module, component } = {}) {
  const home = mkdtempSync(join(tmpdir(), 'extreme-gate-'));
  const bin = join(home, 'bin');
  mkdirSync(bin);
  // These shell utilities support the prerequisite checks, not build steps.
  for (const name of ['dirname', 'grep']) {
    symlinkSync(`/usr/bin/${name}`, join(bin, name));
  }
  for (const name of tools) {
    if (name === missingTool) continue;
    let body = 'exit 0';
    if (name === 'cargo') {
      body = 'echo "unexpected cargo invocation" >&2; exit 73';
      if (component) body = `case "$*" in
        '${component} --version') exit 9 ;;
        'fmt --version' | 'clippy --version') exit 0 ;;
        *) echo "unexpected cargo invocation" >&2; exit 73 ;;
      esac`;
    }
    if (name === 'rustup') {
      body = rustupFails ? 'exit 9' : `printf '%s\n' ${targets.filter(t => t !== missingTarget).join(' ')}`;
    }
    if ((name === 'perl' || name === 'python3') && module) {
      body = `case "$*" in *${module}*) exit 9 ;; esac\nexit 0`;
    }
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  return { home, bin };
}

function run(env) {
  return spawnSync('/bin/bash', [gate], {
    env, encoding: 'utf8', timeout: 5000,
  });
}

function failsEarly(options, message) {
  const { home, bin } = sandbox(options);
  const result = run({ HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, 'js') });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const name of tools) {
  test(`missing tool ${name} fails before cargo`, () => {
    failsEarly({ missingTool: name }, `required tool ${name} is not installed`);
  });
}
for (const name of targets) {
  test(`missing Rust target ${name} fails before cargo`, () => {
    failsEarly({ missingTarget: name }, `required Rust target ${name} is not installed (rustup target add ${name})`);
  });
}
test('rustup failure has a distinct diagnostic', () => {
  failsEarly({ rustupFails: true }, 'cannot list installed Rust targets');
});
for (const [module, message] of [
  ['FFI::Platypus', 'Perl module FFI::Platypus'],
  ['Test2::V0', 'Perl module Test2::V0'],
  ['pytest', 'Python module pytest'],
]) {
  test(`missing ${module} fails before cargo`, () => {
    failsEarly({ module }, `required ${message} is missing`);
  });
}

for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`missing Rust component ${name} fails`, () => {
    failsEarly({ component }, `required Rust component ${name} is missing`);
  });
}

function pins(contents) {
  const dir = mkdtempSync(join(tmpdir(), 'extreme-pins-'));
  if (contents !== undefined) writeFileSync(join(dir, 'ci.yml'), contents);
  const source = readFileSync(gate, 'utf8');
  // Exercise the gate's exact helpers without adding a bypass to the gate itself.
  const helpers = source.slice(source.indexOf('fail() {'), source.indexOf('for tool in'));
  return spawnSync('/bin/bash', ['-c', `${helpers}\ncheck_workflow_pins "$1"`, 'pin-test', dir], {
    env: { HOME: dir, PATH: '/usr/bin:/bin' }, encoding: 'utf8', timeout: 5000,
  });
}
test('unpinned workflow action fails', () => {
  const result = pins('steps:\n  - uses: actions/checkout@v4\n');
  assert.equal(result.status, 1);
  assert.match(result.stderr, /uses: must be OWNER\/REPO/);
});
test('full hash and tag pass for step and job actions', () => {
  const hash = 'a'.repeat(40);
  assert.equal(pins(`steps:\n  - uses: actions/checkout@${hash} # v4\njobs:\n  reuse:\n    uses: owner/repo/path@${hash} # v1\n`).status, 0);
});
test('no workflows passes', () => {
  assert.equal(pins().status, 0);
});
test('only repository-file skip guards remain', () => {
  const source = readFileSync(gate, 'utf8');
  const skips = source.split('\n').filter(line => line.includes('SKIPPED:'));
  // wasm/tests/check-types.mjs executes the WebAssembly steps alone and requires these skips.
  const wasm = skips.filter(line => /WebAssembly (replay|example)/.test(line));
  const files = skips.filter(line => /no C files|no JavaScript files|excel\/tools\/addin\.mjs|excel\/manifest\.xml/.test(line));
  assert.equal(files.length, 5);
  assert.equal(wasm.length, 4);
  assert.equal(skips.length, files.length + wasm.length);
  assert.doesNotMatch(source, /\b(?:have|have_go|mhave|xll_ready)\b/);
});

for (const action of [
  `actions/checkout@${'a'.repeat(39)} # v4`,
  `actions/checkout@${'a'.repeat(40)}`,
  `actions/checkout@${'g'.repeat(40)} # v4`,
  'actions/checkout@v4',
]) {
  test(`invalid action reference is rejected: ${action}`, () => {
    assert.equal(pins(`steps:\n  -   uses: ${action}\n`).status, 1);
  });
}
