#!/usr/bin/env bash
# Run from the repository root. Build outputs stay in target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'Ada: ERROR: %s\n' "$*" >&2; exit 1; }
if [ "${1:-}" = "--self-test" ]; then
  node --input-type=module <<'ADA_GATE_TEST'
// Exercise the Ada gate with no tools, including a host without gprbuild.
import assert from 'node:assert/strict';
import { mkdtempSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

test('without gprbuild the Ada gate fails before any build', () => {
  const bin = mkdtempSync(join(tmpdir(), 'extreme-ada-gate-'));
  for (const tool of ['find', 'sort', 'dirname']) {
    symlinkSync(`/usr/bin/${tool}`, join(bin, tool));
  }
  const result = spawnSync('/bin/bash', [resolve('ada/gate.sh')], {
    env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  for (const tool of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'go']) {
    assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
  }
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
});
ADA_GATE_TEST
  exit 0
fi
ADA_OBJ="$PWD/target/ada"
ADA_X="-XRICEMATH_ADA_OBJ=$ADA_OBJ"
GPR_PROJECT_PATH="${GPR_PROJECT_PATH:-}"
# The installed AUnit (/usr/share/gpr/aunit.gpr) and gnatcheck (not on the default PATH).
GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
export GPR_PROJECT_PATH
if [ -d "${HOME:-/nonexistent}/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
missing=0
for tool in gprbuild gnatformat gnatcheck gnatprove go; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    printf 'MISSING TOOL: %s\n' "$tool" >&2
    missing=1
  fi
done
[ "$missing" -eq 0 ] || exit 1
before=$(find ada -type f -print | LC_ALL=C sort)

step "Ada: build with warnings as errors (ada/)"
if ! command -v gprbuild >/dev/null 2>&1; then echo "MISSING TOOL: gprbuild" >&2; exit 1
else
  gprbuild -j2 -P ada/ricemath_extreme.gpr -p -q "$ADA_X"
fi

step "Ada: gnatformat --check"
if ! command -v gnatformat >/dev/null 2>&1; then echo "MISSING TOOL: gnatformat" >&2; exit 1
else
  gnatformat --check -P ada/ricemath_extreme.gpr "$ADA_X"
fi

step "Ada: gnatcheck"
if ! command -v gnatcheck >/dev/null 2>&1; then echo "MISSING TOOL: gnatcheck" >&2; exit 1
else
  gc_log="$(mktemp)"
  gc_rc=0
  gnatcheck -P ada/ricemath_extreme.gpr "$ADA_X" --subdirs=check -rules -from="$PWD/ada/gnatcheck.rules" >"$gc_log" 2>&1 || gc_rc=$?
  if [ "$gc_rc" -ne 0 ]; then
    echo "gnatcheck exit code $gc_rc"
    gc_out=$(find "$ADA_OBJ" -name gnatcheck.out -print 2>/dev/null | head -n 1)
    if [ -n "$gc_out" ] && [ -s "$gc_out" ]; then cat "$gc_out"; fi
    cat "$gc_log"
    rm -f "$gc_log"
    fail "gnatcheck exit code $gc_rc"
  fi
  rm -f "$gc_log"
fi

step "Ada: gnatprove level 2, silver, SPARK units"
if ! command -v gnatprove >/dev/null 2>&1; then echo "MISSING TOOL: gnatprove" >&2; exit 1
else
  gnatprove -P ada/ricemath_extreme.gpr "$ADA_X" --level=2 --mode=all --warnings=error --checks-as-errors=on -j2
fi

step "Ada: AUnit tests, Float and Long_Float"
if ! command -v gprbuild >/dev/null 2>&1; then echo "MISSING TOOL: gprbuild" >&2; exit 1
else
  aunit_found=0
  for d in /usr/share/gpr ${GPR_PROJECT_PATH//:/ }; do
    if [ -f "$d/aunit.gpr" ]; then aunit_found=1; fi
  done
  if [ "$aunit_found" -eq 0 ]; then echo "MISSING TOOL: AUnit (aunit.gpr)" >&2; exit 1
  else
    mkdir -p "$ADA_OBJ"
    cat > "$ADA_OBJ/tests.gpr" <<ADA_TEST_PROJECT
with "aunit";
with "$PWD/ada/ricemath_extreme.gpr";
project Tests is
   for Source_Dirs use ("$PWD/ada/tests", "$PWD/ada/examples");
   for Object_Dir use "$ADA_OBJ/tests";
   for Exec_Dir use "$ADA_OBJ/tests";
   for Main use ("test_runner.adb");
   package Compiler renames Ricemath_Extreme.Compiler;
   package Linker is
      for Default_Switches ("Ada") use
        ("$PWD/target/release/libricemath_extreme_capi.a", "-ldl", "-lpthread", "-lm");
   end Linker;
end Tests;
ADA_TEST_PROJECT
    gprbuild -j2 -P "$ADA_OBJ/tests.gpr" -p -q "$ADA_X"
    if command -v go >/dev/null 2>&1; then
      GOMAXPROCS=2 go run -p=2 ada/tests/reference.go > "$ADA_OBJ/math.tsv"
    else
      echo "MISSING TOOL: go" >&2; exit 1
    fi
    "$ADA_OBJ/tests/test_runner"
  fi
fi
after=$(find ada -type f -print | LC_ALL=C sort)
[ "$before" = "$after" ] || fail "the Ada build left a file under ada/"
echo "GATE GREEN"
