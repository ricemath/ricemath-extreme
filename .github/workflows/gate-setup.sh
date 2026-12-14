#!/usr/bin/env bash
# Provision the runner before the offline gate. Downloads belong only in setup.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2
export GOMAXPROCS=2
export GOFLAGS='-p=2'
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$HOME/go/bin:$PATH"

sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 libffi-platypus-perl octave-dev \
  libperl-critic-perl libtest2-suite-perl octave perltidy wine wine64
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44
# The gate and Excel lint configuration resolve these tools in this directory.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  typescript@5.9.3 eslint@9.39.5 prettier@3.10.1 \
  typescript-eslint@8.74.0 @types/node@22.20.7
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
# Every Cargo.lock outside the workspace root needs its own fetch: the gate builds offline.
while IFS= read -r lock; do
  [ "$lock" = Cargo.lock ] && continue
  cargo fetch --locked --manifest-path "$(dirname "$lock")/Cargo.toml"
done < <(git ls-files 'Cargo.lock' '*/Cargo.lock')
