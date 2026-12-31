// Regression tests for the gate's early failures; no build tools are executed.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const gate = resolve('tools/gate.sh');
const tools = `as ar awk basename bash cat chmod cmp cp cut diff dirname env find git grep gzip head ld make mkdir mktemp mv nice readlink rm rustc sed sh sort tail tar tee touch tr wc xargs
c++ cargo cc clang-tidy cppcheck g++ gcc go gofmt gofumpt goimports golangci-lint
maturin javac java javadoc jar dotnet eslint prettier gfortran fpm cobc kotlinc php swift gprbuild gnatformat gnatcheck gnatprove pkg-config aarch64-linux-gnu-gcc qemu-aarch64
mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy
podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc`.split(/\s+/);
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function sandbox({ missingTool, missingTarget, rustupFails, module, component, ready } = {}) {
  const home = mkdtempSync(join(tmpdir(), 'extreme-gate-'));
  const bin = join(home, 'bin');
  mkdirSync(bin);
  // These shell utilities support the prerequisite checks, not build steps.
  for (const name of ['dirname', 'grep', 'mkdir', 'cat']) {
    if (name !== missingTool) symlinkSync(`/usr/bin/${name}`, join(bin, name));
  }
  for (const name of tools) {
    if (name === missingTool || ['dirname', 'grep', 'mkdir', 'cat'].includes(name)) continue;
    let body = 'exit 0';
    if (name === 'cargo') {
      body = `case "$*" in
        '${component} --version') exit 9 ;;
        'fmt --version' | 'clippy --version') exit 0 ;;
        *) echo "unexpected cargo invocation" >&2; exit 73 ;;
      esac`;
    }
    if (name === 'rustup') {
      body = rustupFails ? 'exit 9' : `printf '%s\n' ${targets.filter(t => t !== missingTarget).join(' ')}`;
    }
    if (name === 'node' && ready) {
      body = `test "$1" = --test && test -f "$2" || exit 74
        echo 'prerequisites passed; regression test file exists'
        exit 73`;
    }
    if ((name === 'perl' || name === 'python3' || name === 'Rscript') && module) {
      body = `case "$*" in *${module}*) exit 9 ;; esac\nexit 0`;
    }
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  for (const name of ['@types/node', 'typescript-eslint']) mkdirSync(join(home, 'js/node_modules', name), { recursive: true });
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
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

if (process.argv[2] === '--wasm-types') {
  await checkWasmTypes();
} else {
  for (const name of tools) {
    test(`missing tool ${name} fails before cargo`, () => {
      failsEarly({ missingTool: name }, `MISSING TOOL: ${name}`);
    });
  }
  for (const name of targets) {
    test(`missing Rust target ${name} fails before cargo`, () => {
      failsEarly({ missingTarget: name }, `MISSING TOOL: Rust target ${name}`);
    });
  }
  test('rustup failure has a distinct diagnostic', () => {
    failsEarly({ rustupFails: true }, 'MISSING TOOL: installed Rust targets');
  });
  for (const [module, message] of [
    ['FFI::Platypus', 'Perl module FFI::Platypus'],
    ['Test2::V0', 'Perl module Test2::V0'],
    ['pytest', 'Python module pytest'],
    ['setuptools', 'Python module setuptools'],
    ['wheel', 'Python module wheel'],
    ['testthat', 'R package testthat'],
    ['codetools', 'R package codetools'],
  ]) {
    test(`missing ${module} fails before cargo`, () => {
      failsEarly({ module }, `MISSING TOOL: ${message}`);
    });
  }

  test('all missing programs are named together before builds', () => {
    const { home } = sandbox();
    const result = run({ HOME: home, PATH: join(home, 'empty'), RICEMATH_JS_TOOLS: join(home, 'js') });
    assert.equal(result.status, 1, result.stderr);
    for (const tool of tools.filter(name => name !== 'qemu-aarch64')) {
      assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
    }
    assert.doesNotMatch(result.stdout, /== |GATE GREEN/);
  });

  for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
    test(`missing Rust component ${name} fails`, () => {
      failsEarly({ component }, `MISSING TOOL: Rust component ${name}`);
    });
  }

  test('complete prerequisites reach the existing regression file before any build', () => {
    const { home, bin } = sandbox({ ready: true });
    const result = run({ HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, 'js') });
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stdout, /== gate prerequisite regression tests/);
    assert.match(result.stdout, /prerequisites passed; regression test file exists/);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  });

  function pins(contents) {
    const dir = mkdtempSync(join(tmpdir(), 'extreme-pins-'));
    if (contents !== undefined) writeFileSync(join(dir, 'ci.yml'), contents);
    const source = readFileSync(gate, 'utf8');
    // Exercise the gate's exact helpers without adding a bypass to the gate itself.
    const helpers = source.slice(source.indexOf('fail() {'), source.indexOf('# Required prerequisites:'));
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
  function releaseFiles(citation, zenodo) {
    const dir = mkdtempSync(join(tmpdir(), 'extreme-release-'));
    writeFileSync(join(dir, 'CITATION.cff'), citation);
    writeFileSync(join(dir, '.zenodo.json'), zenodo);
    const source = readFileSync(gate, 'utf8');
    const marker = 'step "release files: CITATION.cff and .zenodo.json"';
    const start = source.indexOf(marker);
    assert.ok(start >= 0, 'release-file gate step is missing');
    const end = source.indexOf('\nstep ', start + marker.length);
    assert.ok(end > start, 'release-file gate step must precede another step');
    return spawnSync('/bin/bash', ['-c', `set -eu\n${source.slice(start + marker.length, end)}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
    });
  }
  test('real release files pass the release gate step', () => {
    const result = releaseFiles(readFileSync('CITATION.cff', 'utf8'), readFileSync('.zenodo.json', 'utf8'));
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
  for (const field of ['doi', 'date-released', 'orcid']) {
    test(`filled CITATION ${field} fails the release gate step`, () => {
      const citation = readFileSync('CITATION.cff', 'utf8') + `${field}: "filled"\n`;
      assert.equal(releaseFiles(citation, readFileSync('.zenodo.json', 'utf8')).status, 1);
    });
  }
  for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
    test(`invalid Zenodo ${field} fails the release gate step`, () => {
      const zenodo = JSON.parse(readFileSync('.zenodo.json', 'utf8'));
      if (field === 'orcid') zenodo.creators[0].orcid = 'filled';
      else zenodo[field] = 'filled';
      assert.equal(releaseFiles(readFileSync('CITATION.cff', 'utf8'), JSON.stringify(zenodo)).status, 1);
    });
  }
  test('release metadata accepts explicitly empty CITATION owner fields', () => {
    const citation = readFileSync('CITATION.cff', 'utf8') + 'doi: ""\ndate-released: ""\norcid: ""\n';
    const result = releaseFiles(citation, readFileSync('.zenodo.json', 'utf8'));
    assert.equal(result.status, 0, result.stderr);
  });
  // The package step runs in a temporary folder with a stub cargo that prints a file list.
  function packageStep(list, cargoStatus = 0) {
    const dir = mkdtempSync(join(tmpdir(), 'extreme-package-'));
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(dir, 'list.txt'), list.join('\n') + '\n');
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat "${join(dir, 'list.txt')}"\nexit ${cargoStatus}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    const source = readFileSync(gate, 'utf8');
    const marker = 'step "crates.io package: file list and size"';
    const start = source.indexOf(marker);
    assert.ok(start >= 0, 'crates.io package gate step is missing');
    const end = source.indexOf('\nstep ', start + marker.length);
    assert.ok(end > start, 'crates.io package gate step must precede another step');
    return spawnSync('/bin/bash', ['-c', `set -eu\n${source.slice(start + marker.length, end)}`], {
      cwd: dir, env: { HOME: dir, PATH: `${bin}:/usr/bin:/bin` }, encoding: 'utf8', timeout: 5000,
    });
  }
  function repositoryList() {
    // Same cargo folder as the gate's PATH; the list is cached for the four tests.
    if (packageList) return packageList;
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      encoding: 'utf8', timeout: 30000,
      env: { ...process.env, PATH: `${process.env.HOME}/.cargo/bin:${process.env.PATH}` },
    });
    assert.equal(result.status, 0, String(result.error ?? '') + result.stderr);
    packageList = result.stdout.split('\n').filter(Boolean);
    return packageList;
  }
  let packageList;
  test('the package list of this repository passes the crates.io step', () => {
    const result = packageStep(repositoryList());
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  });
  test('an extra path fails the crates.io step and is named', () => {
    const result = packageStep([...repositoryList(), 'tools/gate.sh']);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
  });
  test('a list without LICENSE-MIT fails the crates.io step', () => {
    const result = packageStep(repositoryList().filter(path => path !== 'LICENSE-MIT'));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
  });
  test('a failing cargo fails the crates.io step', () => {
    const result = packageStep(['Cargo.toml'], 1);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /cargo package --list failed/);
  });
  function releaseTokenCheck(workflow) {
    assert.match(workflow, /^name: release$/m);
    assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
    assert.equal((workflow.match(/^on:/gm) ?? []).length, 1);
    assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
    // No stored token: the only secret-free publish path is trusted publishing.
    assert.equal((workflow.match(/secrets\./g) ?? []).length, 0);
    assert.equal((workflow.match(/id-token: write/g) ?? []).length, 1);
    assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
    const check = workflow.slice(workflow.indexOf('\n  check:'), workflow.indexOf('\n  publish-crate:'));
    const publish = workflow.slice(workflow.indexOf('\n  publish-crate:'));
    assert.doesNotMatch(check, /id-token|environment:|tools\/gate\.sh|gate-setup/);
    assert.match(check, /cargo test --workspace --locked --release/);
    assert.match(check, /cargo package --locked/);
    assert.match(publish, /^    needs: check$/m);
    assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
    assert.match(publish, /^    environment: crates-io$/m);
    assert.match(publish, /^      id-token: write$/m);
    assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
    assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v1\.0\.6\n/);
    assert.match(publish, /- run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\s*$/);
    for (const line of workflow.split('\n').filter(l => /^\s*(-\s+)?uses:/.test(l))) {
      assert.match(line, /@[0-9a-f]{40} # \S+$/, line);
    }
    assert.equal(pins(workflow).status, 0);
  }
  test('release workflow: tag trigger, manual check, trusted publishing, pinned actions', () => {
    releaseTokenCheck(readFileSync('.github/workflows/release.yml', 'utf8'));
  });
  test('release workflow with a stored token in the publish step fails the check', () => {
    const workflow = readFileSync('.github/workflows/release.yml', 'utf8');
    const stored = workflow.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}');
    assert.notEqual(stored, workflow);
    assert.throws(() => releaseTokenCheck(stored));
  });
  test('release workflow with id-token in the check job fails the check', () => {
    const workflow = readFileSync('.github/workflows/release.yml', 'utf8');
    const moved = workflow.replace('    runs-on: ubuntu-24.04\n    steps:', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:')
      .replace('      contents: read\n      id-token: write\n', '      contents: read\n');
    assert.notEqual(moved, workflow);
    assert.throws(() => releaseTokenCheck(moved));
  });
  test('release workflow without the crates-io environment fails the check', () => {
    const workflow = readFileSync('.github/workflows/release.yml', 'utf8');
    const open = workflow.replace('    environment: crates-io\n', '');
    assert.notEqual(open, workflow);
    assert.throws(() => releaseTokenCheck(open));
  });
  test('CI runs setup, prerequisites and gate with pinned actions', () => {
    const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m);
    assert.match(workflow, /permissions:\n  contents: read/);
    assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
    assert.match(workflow, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*nice -n 10 tools\/gate\.sh/);
    assert.doesNotMatch(workflow, /rustup toolchain install|rustup default|dtolnay\/rust-toolchain|setup-node|setup-go|apt-get/);
    assert.equal(pins(workflow).status, 0);
  });
  test('CI job uses the gate image by its sha256 digest', () => {
    const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
    assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed\n/m);
    assert.doesNotMatch(workflow, /ricemath-gate:[^@\s]*\s*$/m);
  });
  test('CI checkout has fetch-depth 0', () => {
    const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
    assert.match(workflow, /uses: actions\/checkout@[0-9a-f]{40} # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  });
  test('CI job adds the safe.directory line for the workspace', () => {
    const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
    assert.match(workflow, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
  });
  const setup = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
  test('setup fetches every Cargo.lock of the repository', () => {
    const ls = spawnSync('git', ['ls-files', '*Cargo.lock'], { encoding: 'utf8' });
    assert.equal(ls.status, 0, ls.stderr);
    assert.ok(setup.includes("git ls-files '*Cargo.lock'"), 'setup does not list every Cargo.lock');
    assert.ok(setup.includes('cargo fetch --locked --manifest-path "$folder/Cargo.toml"'));
    assert.ok(ls.stdout.includes('python/pyo3/Cargo.lock'), 'python/pyo3/Cargo.lock is not tracked');
  });
  test('setup installs no tool or language package', () => {
    const forbidden = /\b(apt-get|apt|sudo|npm|pip|pip3|python3 -m pip|go install|rustup|cargo install|gem|cpan|brew)\b/;
    const lines = setup.split('\n').filter(line => !line.trimStart().startsWith('#'));
    for (const line of lines) assert.doesNotMatch(line, forbidden, line);
  });
  test('no gate script prints SKIPPED for missing prerequisites', () => {
    for (const path of ['tools/gate.sh', 'tools/gate.d/10-basics.sh', 'tools/gate.d/20-language-functions.sh', 'tools/gate.d/30-lint.sh', 'tools/lint.sh', 'tools/python/build_sdist.sh', 'ada/gate.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
      const source = readFileSync(path, 'utf8');
      assert.doesNotMatch(source, /(?:echo|printf)[^\n]*SKIPPED/, path);
    }
    assert.doesNotMatch(readFileSync(gate, 'utf8'), /\b(?:have|have_go|mhave|xll_ready)\b/);
  });

  test('maturin program is sufficient without its Python module', () => {
    const { home, bin } = sandbox({ module: 'maturin', ready: true });
    const result = run({ HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, 'js') });
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stdout, /prerequisites passed/);
    assert.doesNotMatch(result.stderr, /MISSING TOOL/);
  });

  test('static QEMU satisfies the early prerequisite check', () => {
    const { home, bin } = sandbox({ missingTool: 'qemu-aarch64', ready: true });
    writeFileSync(join(bin, 'qemu-aarch64-static'), '#!/bin/bash\nexit 0\n');
    chmodSync(join(bin, 'qemu-aarch64-static'), 0o755);
    const result = run({ HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, 'js') });
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stdout, /prerequisites passed/);
  });

  for (const [folder, program] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
    test(`${folder} standalone gate rejects a missing ${program}`, () => {
      const { home, bin } = sandbox({ missingTool: program });
      const result = spawnSync('/bin/bash', [resolve(folder, 'gate.sh')], {
        env: { HOME: home, PATH: bin }, encoding: 'utf8', timeout: 1000,
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.ok(result.stderr.includes(`MISSING TOOL: ${program}`), result.stderr);
      assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
    });
  }

  for (const missing of ['@types/node', 'typescript-eslint']) {
    test(`missing JavaScript package ${missing} fails before builds`, () => {
      const { home, bin } = sandbox({ ready: true });
      const result = run({ HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, 'absent') });
      assert.equal(result.status, 1, result.stderr);
      assert.ok(result.stderr.includes(`MISSING TOOL: JavaScript package ${missing}`), result.stderr);
    });
  }

  test('Excel lint exceptions require a rule and a reason, with location', () => {
    const source = readFileSync(gate, 'utf8');
    const start = source.indexOf('if grep', source.indexOf('step "Excel: eslint'));
    const checks = source.slice(start, source.indexOf('require_tool eslint'));
    const marker = 'eslint-' + 'disable';
    const prelude = `set -eu
grep() {
  if [ "$1" = -rnE ]; then printf '%s\\n' "$COMMENT";
  else command grep "$@"; fi
}
`;
    for (const comment of [
      `// ${marker}`,
      `// ${marker}-next-line -- missing rule`,
      `// ${marker}-next-line no-undef`,
      `// ${marker}-next-line no-undef --   `,
      `// ${marker}-next-line no-undef -- A documented exception.`,
    ]) {
      const result = spawnSync('/bin/bash', ['-c', prelude + checks], {
        env: { PATH: '/usr/bin:/bin', COMMENT: `excel/src/functions.ts:7:${comment}` },
        encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.status, comment.endsWith('exception.') ? 0 : 1, result.stderr);
      if (result.status !== 0) assert.match(result.stdout, /excel\/src\/functions\.ts:7:/);
    }
  });

  for (const action of [
    `actions/checkout@${'a'.repeat(39)} # v4`,
    `actions/checkout@${'a'.repeat(40)}`,
    `actions/checkout@${'a'.repeat(40)} #v4`,
    `actions/checkout@${'g'.repeat(40)} # v4`,
    'actions/checkout@v4',
  ]) {
    test(`invalid action reference is rejected: ${action}`, () => {
      assert.equal(pins(`steps:\n  -   uses: ${action}\n`).status, 1);
    });
  }

}

// Preserve the declaration checks formerly coupled to obsolete gate skip assertions.
async function checkWasmTypes() {
  const base = new URL('../../wasm/js/', import.meta.url);
  const wrapper = await import(new URL('extreme.js', base));
  const source = readFileSync(new URL('extreme.js', base), 'utf8');
  const types = readFileSync(new URL('extreme.d.ts', base), 'utf8');
  const names = text => [...text.matchAll(/export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/g)]
    .map(match => match[1]).sort();
  for (const text of [source, types]) {
    assert.doesNotMatch(text, /export\s*(?:\{|default\b)/);
  }
  assert.deepEqual(names(source), Object.keys(wrapper).sort());
  assert.deepEqual(names(types), names(source));
  const body = types.match(/export interface Functions \{([\s\S]*?)\n\}/);
  assert.ok(body, 'Functions declaration missing');
  const declared = [...new Set([...body[1].matchAll(/^  (\w+)\(/gm)].map(match => match[1]))].sort();
  const module = await wrapper.load(readFileSync('target/wasm/ricemath_extreme_wasm.wasm'));
  assert.deepEqual(declared, Object.keys(module.f64).sort());
  assert.deepEqual(declared, Object.keys(module.f32).sort());
  const pkg = JSON.parse(readFileSync(new URL('package.json', base), 'utf8'));
  assert.equal(pkg.private, undefined, 'the npm package is publishable');
  for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
    assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
  }
  console.log(`types check: ${names(source).length} value exports, ${declared.length} precision members`);
}

// The retired-runner check of the gate: a workflow naming macos-13 or macos-14 fails; current runners pass.
function runRetiredCheck(dir) {
  const script = 'fail() { printf "gate: ERROR: %s\\n" "$*" >&2; exit 1; }; eval "$(sed -n "/^check_retired_runners()/,/^}/p" "$1")"; check_retired_runners "$2"';
  return spawnSync('bash', ['-c', script, 'bash', gate, dir], { encoding: 'utf8' });
}

test('gate fails a workflow that names a retired macOS runner', () => {
  for (const name of ['macos-13', 'macos-14']) {
    const dir = mkdtempSync(join(tmpdir(), 'extreme-runner-'));
    writeFileSync(join(dir, 'wheels.yml'), `jobs:\n  b:\n    runs-on: ${name}\n`);
    const run = runRetiredCheck(dir);
    assert.notEqual(run.status, 0, `${name} must fail the gate`);
    assert.match(run.stderr, /retired runner/);
  }
});

test('gate passes workflows that name only the current macOS runners', () => {
  const dir = mkdtempSync(join(tmpdir(), 'extreme-runner-'));
  writeFileSync(join(dir, 'wheels.yml'), 'jobs:\n  b:\n    runs-on: macos-15-intel\n  c:\n    runs-on: macos-15\n');
  const run = runRetiredCheck(dir);
  assert.equal(run.status, 0, run.stderr);
});
