// Exercise the Ada gate with no tools, including a host without gprbuild.
import assert from 'node:assert/strict';
import { mkdtempSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

test('without gprbuild every Ada step skips successfully', () => {
  const bin = mkdtempSync(join(tmpdir(), 'extreme-ada-gate-'));
  for (const tool of ['find', 'sort', 'dirname']) {
    symlinkSync(`/usr/bin/${tool}`, join(bin, tool));
  }
  const result = spawnSync('/bin/bash', [resolve('tools/gate.sh'), '--ada-only'], {
    env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(result.stderr, '');
  assert.deepEqual(result.stdout.split('\n').filter(line => line.startsWith('SKIPPED:')), [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove', 'SKIPPED: gprbuild',
  ]);
});
