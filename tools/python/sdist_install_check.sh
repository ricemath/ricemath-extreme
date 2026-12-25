#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the source package into a new virtual environment (no _lib/, no built C library, no
# RICEMATH_EXTREME_LIB), checks that the ctypes layer loaded the pyo3 module file, runs the replay test.
set -euo pipefail

if [ "$#" -ne 2 ]; then echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
if [ "${#archives[@]}" -ne 1 ]; then echo "expected one .tar.gz in $sdist_dir" >&2; exit 1; fi
[ -s "$results" ] || { echo "no results file $results" >&2; exit 1; }

# The temporary folder is outside the repository; the trap removes it.
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_EXTREME_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if python3 -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install -q --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program here: unpack, build the wheel offline, install it.
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  (cd "$work/src"/*/ && maturin build --release --offline --out "$work/wheelhouse")
  "$py" -m pip install -q --no-deps --no-index --find-links "$work/wheelhouse" pyrmathextreme
fi

mkdir "$work/run"
cd "$work/run"
env RICEMATH_EXTREME_RESULTS="$results" "$py" -I -c '
import importlib.util, pathlib
package = pathlib.Path(importlib.util.find_spec("pyrmathextreme").origin).parent
assert "venv" in package.parts, package
lib_dir = package / "_lib"
assert not lib_dir.exists(), f"_lib/ exists in the install: {lib_dir}"
module = importlib.util.find_spec("pyrmathextreme._native_pyo3").origin
import pyrmathextreme._native as native
loaded = pathlib.Path(native.LIB._name).resolve()
assert loaded == pathlib.Path(module).resolve(), (loaded, module)
print("ctypes layer loaded the module file:", loaded)
'
env RICEMATH_EXTREME_RESULTS="$results" RICEMATH_EXTREME_BACKEND=pyo3 RICEMATH_EXTREME_PYO3=1 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$here/python/tests/test_replay.py"
echo "sdist install check passed"
