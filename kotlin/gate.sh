#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, Java and Kotlin compile, tests and the page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin gate: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin gate: java is not installed" >&2; exit 1; }
kotlin_lib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib"
stdlib="$kotlin_lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin gate: kotlin-stdlib.jar is not in $kotlin_lib" >&2; exit 1; }

echo "== Kotlin: generator check"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: C library and replay data"
cargo build --release --offline --locked -p ricemath-extreme-capi
lib="$PWD/target/release/libricemath_extreme_capi.so"
[ -f "$lib" ] || { echo "Kotlin gate: $lib was not built" >&2; exit 1; }
mkdir -p target/kotlin/java target/kotlin/main target/kotlin/test
cargo run --offline --locked --quiet -p ricemath-extreme-wasm --example fixture_results \
  > target/kotlin/fixture_results.tsv

echo "== Kotlin: compile"
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/extreme/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/main \
  kotlin/src/main/kotlin/com/ricemath/extreme/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/java:target/kotlin/main" -d target/kotlin/test \
  kotlin/src/test/kotlin/*.kt

cp_all="target/kotlin/java:target/kotlin/main:target/kotlin/test:$stdlib"
run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.extreme.lib="$lib" -cp "$cp_all" "$@"
}

echo "== Kotlin: tests"
run_java TestMain coverage
run_java TestMain replay target/kotlin/fixture_results.tsv
run_java TestMain errors
run_java TestMain page

echo "== Kotlin: page example"
run_java ExampleKt > target/kotlin/example.actual
awk '
  /^```text$/ { capture = 1; next }
  capture && /^```$/ { exit }
  capture { print }
' kotlin/README.md > target/kotlin/example.expected
test -s target/kotlin/example.expected
diff -u target/kotlin/example.expected target/kotlin/example.actual
echo "Kotlin gate passed"
