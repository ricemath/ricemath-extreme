// Check ARM64 prerequisite failures without running build tools.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync('tools/gate.sh', 'utf8');
const checks = gate.slice(
  gate.indexOf('QEMU_AARCH64=qemu-aarch64'),
  gate.indexOf('export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER='),
);
assert.ok(checks.includes('require_tool "$tool"'));
assert.ok(checks.includes('require_target "$target"'));

function run(missing) {
  return spawnSync('/bin/bash', ['-c', `
    set -euo pipefail
    command() {
      case "$2" in
        qemu-aarch64) [[ "$missing" != qemu && "$missing" != static ]] ;;
        qemu-aarch64-static) [[ "$missing" == static ]] ;;
        aarch64-linux-gnu-gcc) [[ "$missing" != compiler ]] ;;
        *) return 1 ;;
      esac
    }
    require_tool() { command -v "$1" || { echo "missing tool $1"; exit 1; }; }
    require_target() {
      [[ "$missing" != target ]] || { echo "missing target $1"; exit 1; }
    }
    ${checks}
    echo "ready $QEMU_AARCH64"
  `], { env: { missing }, encoding: 'utf8', timeout: 1000 });
}

for (const [missing, message] of [
  ['qemu', 'missing tool qemu-aarch64'],
  ['compiler', 'missing tool aarch64-linux-gnu-gcc'],
  ['target', 'missing target aarch64-unknown-linux-gnu'],
]) {
  test(`${missing} fails with its name and no skip`, () => {
    const result = run(missing);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stdout.includes(message), result.stdout);
    assert.doesNotMatch(result.stdout, /SKIPPED|ready/);
  });
}

for (const [missing, emulator] of [['none', 'qemu-aarch64'], ['static', 'qemu-aarch64-static']]) {
  test(`${emulator} satisfies the emulator requirement`, () => {
    const result = run(missing);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout.trim(), `ready ${emulator}`);
  });
}
