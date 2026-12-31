#!/usr/bin/env bash
# Usage: tools/python/build_sdist.sh OUT_FOLDER
# Builds the Python source package in python/. maturin takes the licence files from the repository root,
# so copies in python/ are moved out for the build and put back at EXIT, also after a failure.
set -euo pipefail

if [ "$#" -ne 1 ]; then echo "usage: $0 OUT_FOLDER" >&2; exit 2; fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
park="$(mktemp -d)"

restore() {
  for f in "${licences[@]}"; do
    if [ -e "$park/$f" ]; then mv -f "$park/$f" "$here/python/$f"; fi
  done
  rm -rf "$park"
}
trap restore EXIT

for f in "${licences[@]}"; do
  if [ -e "$here/python/$f" ]; then mv -f "$here/python/$f" "$park/$f"; fi
done

if [ -n "${MATURIN:-}" ]; then
  maturin_cmd=("$MATURIN")
elif python3 -c 'import maturin' >/dev/null 2>&1; then
  maturin_cmd=(python3 -m maturin)
else
  command -v maturin >/dev/null 2>&1 || { echo "MISSING TOOL: maturin" >&2; exit 1; }
  maturin_cmd=(maturin)
fi

command -v "${maturin_cmd[0]}" >/dev/null 2>&1 || { echo "MISSING TOOL: ${maturin_cmd[0]}" >&2; exit 1; }

cd "$here/python"
"${maturin_cmd[@]}" sdist --out "$out"
