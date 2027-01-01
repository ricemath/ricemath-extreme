#!/usr/bin/env bash
# Build and run the COBOL tests and the example. Run from the repository root.
# Needs: cobc (GnuCOBOL 3 or later), the release build of the C library (target/release)
# and the fixture stream (target/cobol/fixture_results.tsv, made by the gate).
set -euo pipefail
out=target/cobol
mkdir -p "$out"
lib="$PWD/target/release"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_EXTREME_RESULTS="${RICEMATH_EXTREME_RESULTS:-$PWD/$out/fixture_results.tsv}"
build() { # name sources...
  local name=$1
  shift
  cobc -x -free -static -Wall -Wno-others -I cobol/copy -o "$out/$name" "$@" \
    -L "$lib" -lricemath_extreme_capi 2>&1 | grep -v -e _FORTIFY_SOURCE -e 'previous definition' || true
  test -x "$out/$name"
}
build replay cobol/test/replay.cob cobol/test/dispatch.cob
build errors cobol/test/errors.cob
build version cobol/test/version.cob
build quickstart cobol/example/quickstart.cob
build uncertain cobol/test/uncertain.cob cobol/test/udispatch.cob
build uncertain_example cobol/example/uncertain.cob
"$out/replay"
"$out/errors"
"$out/version"
"$out/quickstart" > "$out/example.actual"
"$out/uncertain_example" > "$out/uncertain_example.actual"
"$out/uncertain" < /dev/null
