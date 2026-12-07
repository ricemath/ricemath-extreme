#!/usr/bin/env bash
# Build the WebAssembly module and stage it with the licence files in wasm/js/ for `npm pack`.
# Extra arguments go to cargo (for example --offline). The copied files are git-ignored.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
cargo build --locked --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm" wasm/js/ricemath_extreme.wasm
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$file" "wasm/js/$file"; done
echo "staged wasm/js/ricemath_extreme.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
