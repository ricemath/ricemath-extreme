#!/usr/bin/env bash
# Visual Basic gate: build the example and the tests over the C# assembly, run both, check the page.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

cargo build --release --offline --locked -p ricemath-extreme-capi
lib="$PWD/target/release/libricemath_extreme_capi.so"
test -f "$lib"

mkdir -p target/vb/nosrc
cargo run --offline --locked --quiet -p ricemath-extreme-wasm --example fixture_results > target/vb/fixture_results.tsv

for project in csharp/src/RiceMath.Extreme.csproj vb/example/Example.vbproj vb/tests/RiceMath.Extreme.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/target/vb/nosrc" --verbosity quiet
done
dotnet build vb/example/Example.vbproj -c Release --no-restore -warnaserror --verbosity quiet
dotnet build vb/tests/RiceMath.Extreme.Vb.Tests.vbproj -c Release --no-restore -warnaserror --verbosity quiet

export RICEMATH_EXTREME_LIB="$lib"
dotnet target/vb/bin/RiceMath.Extreme.Vb.Tests/Release/net10.0/RiceMath.Extreme.Vb.Tests.dll target/vb/fixture_results.tsv
dotnet target/vb/bin/RiceMath.Extreme.Vb.Example/Release/net10.0/RiceMath.Extreme.Vb.Example.dll > target/vb/example_output.txt
cat target/vb/example_output.txt

# The page holds the example and its output: both must equal what ran.
python3 -I - target/vb/example_output.txt <<'PY'
import pathlib, sys
page = pathlib.Path("vb/README.md").read_text(encoding="utf-8")
code = pathlib.Path("vb/example/Program.vb").read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8").strip()
if code.strip() not in page:
    sys.exit("vb/README.md does not hold vb/example/Program.vb")
if "```text\n" + out + "\n```" not in page:
    sys.exit("vb/README.md does not hold the output of the example")
PY
echo "Visual Basic: tests, example and page passed"
