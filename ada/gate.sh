#!/usr/bin/env bash
# Run the Ada checks from the repository root. Keep outputs in target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'Ada: ERROR: %s\n' "$*" >&2; exit 1; }

ADA_OBJ="$PWD/target/ada"
ADA_X="-XRICEMATH_ADA_OBJ=$ADA_OBJ"
GPR_PROJECT_PATH="${GPR_PROJECT_PATH:-}"

step "Ada: build with warnings as errors (ada/)"
if ! command -v gprbuild >/dev/null 2>&1; then echo "SKIPPED: gprbuild"
else
  gprbuild -j2 -P ada/ricemath_extreme.gpr -p -q "$ADA_X"
fi

step "Ada: gnatformat --check"
if ! command -v gprbuild >/dev/null 2>&1 || ! command -v gnatformat >/dev/null 2>&1; then echo "SKIPPED: gnatformat"
else
  gnatformat --check -P ada/ricemath_extreme.gpr "$ADA_X"
fi

step "Ada: gnatcheck"
if ! command -v gprbuild >/dev/null 2>&1 || ! command -v gnatcheck >/dev/null 2>&1; then echo "SKIPPED: gnatcheck"
else
  gnatcheck -P ada/ricemath_extreme.gpr "$ADA_X" --subdirs=check -rules -from=ada/gnatcheck.rules
fi

step "Ada: gnatprove level 2, silver, SPARK units"
if ! command -v gprbuild >/dev/null 2>&1 || ! command -v gnatprove >/dev/null 2>&1; then echo "SKIPPED: gnatprove"
else
  gnatprove -P ada/ricemath_extreme.gpr "$ADA_X" --level=2 --mode=all --warnings=error -j2
fi

step "Ada: AUnit tests, Float and Long_Float"
if ! command -v gprbuild >/dev/null 2>&1; then echo "SKIPPED: gprbuild"
else
  aunit_found=0
  for d in /usr/share/gpr ${GPR_PROJECT_PATH//:/ }; do
    if [ -f "$d/aunit.gpr" ]; then aunit_found=1; fi
  done
  if [ "$aunit_found" -eq 0 ]; then echo "SKIPPED: aunit"
  else
  before=$(git status --porcelain --untracked-files=all -- ada)
  gprbuild -j2 -P ada/tests/ricemath_extreme_tests.gpr -p -q "$ADA_X"
  "$ADA_OBJ/tests/test_runner"
  after=$(git status --porcelain --untracked-files=all -- ada)
  [ "$before" = "$after" ] || fail "the Ada build left a file under ada/"
fi
fi
