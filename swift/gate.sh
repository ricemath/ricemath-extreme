#!/usr/bin/env bash
# Build, test and check the Swift package. Skips only when swift is not installed.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-extreme-capi
mkdir -p target/swift
lib="$PWD/target/release"
test -f "$lib/libricemath_extreme_capi.so"
cargo run --offline --locked --quiet -p ricemath-extreme-wasm --example fixture_results \
  > target/swift/fixture_results.tsv
flags=(-Xswiftc -warnings-as-errors -Xlinker "-L$lib" -Xlinker -rpath -Xlinker "$lib")

log=target/swift/test.log
RICEMATH_EXTREME_RESULTS="$PWD/target/swift/fixture_results.tsv" \
  swift test --package-path swift --scratch-path "$PWD/target/swift" "${flags[@]}" 2>&1 | tee "$log"
count=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\?, with 0 failures.*/\1/p' "$log" | tail -1)
if [ -z "$count" ] || [ "$count" -lt 1 ]; then
  echo "Swift: no executed test" >&2
  exit 1
fi
if grep -q "skipped" "$log"; then
  echo "Swift: a test was skipped" >&2
  exit 1
fi
echo "Swift: $count tests executed"

# The example on the page: the code and the output come from the page.
swift build --package-path swift --scratch-path "$PWD/target/swift" "${flags[@]}" \
  --product RiceMathExtremeExample
python3 -I - swift/README.md swift/Sources/RiceMathExtremeExample/main.swift \
  target/swift/expected.txt <<'PY'
import re
import sys

page, source, expected = sys.argv[1:4]
text = open(page, encoding="utf-8").read()
code = re.search(r"## Quick start.*?```swift\n(.*?)```", text, re.S)
out = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S)
if code is None or out is None:
    sys.exit("swift/README.md: no example or no output block")
if code.group(1) != open(source, encoding="utf-8").read():
    sys.exit("swift/README.md: the example differs from the example program")
open(expected, "w", encoding="utf-8").write(out.group(1))
PY
actual=$(LD_LIBRARY_PATH="$lib" "$PWD/target/swift/debug/RiceMathExtremeExample")
if [ "$actual" != "$(cat target/swift/expected.txt)" ]; then
  echo "Swift: the example output differs from the page" >&2
  exit 1
fi
echo "Swift: the example ran and agrees with the page"
