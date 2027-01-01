#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN". A missing required tool or Rust target fails the gate.
set -euo pipefail
# Tool folders this gate used to add in later steps, once, before any build.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin:$HOME/.local/opt/gnatcheck/gate-bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
gate_path=${BASH_SOURCE[0]}
case $gate_path in */*) cd "${gate_path%/*}/.." ;; *) cd .. ;; esac
# Tool caches live in the build tree: a home cache can reject writes.
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/tool-cache}"
export CARGO_NET_OFFLINE=true
export GOTOOLCHAIN=local
export GOPROXY=off
export GOWORK=off
export GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
J="-j 2"

fail() {
  printf 'gate: ERROR: %s\n' "$*" >&2
  exit 1
}

require_tool() {
  command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }
}

require_target() {
  local installed
  if ! installed=$(rustup target list --installed 2>/dev/null); then
    printf 'MISSING TOOL: installed Rust targets\n' >&2; exit 1
  fi
  if ! printf '%s\n' "$installed" | grep -qx "$1"; then
    printf 'MISSING TOOL: Rust target %s\n' "$1" >&2; exit 1
  fi
}

# Uses lines in one workflow directory. A missing directory has no workflow and passes.
check_workflow_pins() {
  local dir="$1" f line n trimmed
  [ -d "$dir" ] || return 0
  for f in "$dir"/*.yml; do
    [ -f "$f" ] || continue
    n=0
    while IFS= read -r line || [ -n "$line" ]; do
      n=$((n + 1))
      trimmed=${line#"${line%%[![:space:]]*}"}
      case "$trimmed" in
        '' | \#*) continue ;;
      esac
      [[ "$trimmed" =~ ^(-[[:space:]]*)?uses: ]] || continue
      if ! printf '%s\n' "$trimmed" | grep -Eq '^-?[[:space:]]*uses:[[:space:]]*[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40}[[:space:]]+#[[:space:]]+[^[:space:]]+$'; then
        fail "$f:$n: uses: must be OWNER/REPO[/PATH]@<40 hex digits> # TAG"
      fi
    done < "$f"
  done
}

step() { printf '\n== %s\n' "$*"; }

# Check all prerequisites before any gate step or build. Report every missing item together.
require_tools() {
  local required missing=0 installed= target module
  for required in "$@"; do
    if ! command -v "$required" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$required" >&2
      missing=1
    fi
  done
  if ! command -v qemu-aarch64 >/dev/null 2>&1 && ! command -v qemu-aarch64-static >/dev/null 2>&1; then
    printf 'MISSING TOOL: qemu-aarch64 (or qemu-aarch64-static)\n' >&2
    missing=1
  fi
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed 2>/dev/null); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
        if ! [[ $'\n'"$installed"$'\n' == *$'\n'"$target"$'\n'* ]]; then
          printf 'MISSING TOOL: Rust target %s\n' "$target" >&2
          missing=1
        fi
      done
    else
      printf 'MISSING TOOL: installed Rust targets\n' >&2
      missing=1
    fi
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl -M"$module" -e1 >/dev/null 2>&1; then
        printf 'MISSING TOOL: Perl module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest setuptools wheel pip venv; do
      if ! python3 -c "import $module" >/dev/null 2>&1; then
        printf 'MISSING TOOL: Python module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "quit(status=if (requireNamespace(\"$module\", quietly=TRUE)) 0L else 1L)" >/dev/null 2>&1; then
        printf 'MISSING TOOL: R package %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v cargo >/dev/null 2>&1; then
    for required in fmt clippy; do
      if ! cargo "$required" --version >/dev/null 2>&1; then
        module=$required
        [ "$module" != fmt ] || module=rustfmt
        printf 'MISSING TOOL: Rust component %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  for module in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$module" ]; then
      printf 'MISSING TOOL: JavaScript package %s\n' "$module" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ]
}

# Required prerequisites: keep this before the first gate step, including scoped reviews.
require_tools \
  as ar awk basename bash cat chmod cmp cp cut diff dirname env find git grep gzip head ld make mkdir mktemp mv nice readlink rm rustc sed sh sort tail tar tee touch tr wc xargs \
  c++ cargo cc clang-tidy cppcheck g++ gcc go gofmt gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy \
  podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc \
  javac java javadoc jar dotnet eslint prettier gfortran fpm cobc maturin \
  gprbuild gnatformat gnatcheck gnatprove kotlinc php swift pkg-config aarch64-linux-gnu-gcc

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
mkdir -p "$XDG_CACHE_HOME/golangci-lint"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
node --test tests/neon_gate.mjs

# ARM64 prerequisites follow the existing prerequisite regression suite.
QEMU_AARCH64=qemu-aarch64
if ! command -v "$QEMU_AARCH64" >/dev/null 2>&1; then
  if command -v qemu-aarch64-static >/dev/null 2>&1; then
    QEMU_AARCH64=qemu-aarch64-static
  fi
fi
for tool in "$QEMU_AARCH64" aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU_AARCH64 -L /usr/aarch64-linux-gnu"

step "shared number crate copy matches vendor/generated/num-core/SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "workflow actions are pinned by full commit hash"
check_workflow_pins .github/workflows

# Retired GitHub runners never start a job: no workflow file in one directory may name macos-13 or macos-14.
check_retired_runners() {
  local dir="$1" f
  [ -d "$dir" ] || return 0
  for f in "$dir"/*.yml; do
    [ -f "$f" ] || continue
    if grep -nE 'macos-1[34]([^0-9]|$)' "$f"; then
      fail "$f names a retired runner (macos-13 or macos-14); use macos-15-intel or macos-15"
    fi
  done
}

step "workflow files name no retired runner"
check_retired_runners .github/workflows

step "compiled crate licence texts are current in NOTICE"
python3 -I tools/third_party_notices.py --check

# wheels.yml publishes to PyPI only on a py-v* tag: trigger, publish job, version check, OIDC scope, environment.
# Returns 1 (with a message) when a wheels.yml breaks the publish rules. Bash only: it runs where grep is absent.
check_publish_workflow() {
  local wf="$1" line in_pub=0 pub="" has_trig=0 has_wd=0 has_pub=0 idt=0
  local ok_needs=0 ok_if=0 ok_env=0 ok_url=0 ok_pypa=0 ok_pyproject=0 ok_pattern=0
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ $line == *'tags:'*'"v*"'* ]]; then echo "$wf: a v* tag trigger must not start the wheel workflow" >&2; return 1; fi
    if [[ $line == '    tags: ["py-v*"]' ]]; then has_trig=1; fi
    if [[ $line == '  workflow_dispatch:' ]]; then has_wd=1; fi
    if [[ $line == '  publish:' ]]; then has_pub=1; in_pub=1; fi
    if [[ $line == *'id-token: write'* ]]; then idt=$((idt + 1)); fi
    if (( in_pub )); then
      pub+="$line"$'\n'
      if [[ $line == '    needs: wheels' ]]; then ok_needs=1; fi
      if [[ $line == "    if: startsWith(github.ref, 'refs/tags/py-v')" ]]; then ok_if=1; fi
      if [[ $line == '      name: pypi' ]]; then ok_env=1; fi
      if [[ $line == '      url: https://pypi.org/p/pyrmathextreme' ]]; then ok_url=1; fi
      if [[ $line == *'uses: pypa/gh-action-pypi-publish@'* ]]; then ok_pypa=1; fi
      if [[ $line == *'python/pyproject.toml'* ]]; then ok_pyproject=1; fi
      if [[ $line == *'pattern: wheels-*'* ]]; then ok_pattern=1; fi
      if [[ $line == *'secrets.'* || $line == *TOKEN* || $line == *PASSWORD* ]]; then echo "$wf: publish must use no token or secret" >&2; return 1; fi
    fi
    if [[ $line =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      if ! [[ $line =~ @[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]]+ ]]; then echo "$wf: unpinned action: $line" >&2; return 1; fi
    fi
  done < "$wf"
  (( has_trig )) || { echo "$wf: the trigger must be tags py-v* only" >&2; return 1; }
  (( has_wd )) || { echo "$wf: workflow_dispatch is required" >&2; return 1; }
  (( has_pub )) || { echo "$wf: the publish job is missing" >&2; return 1; }
  (( ok_needs )) || { echo "$wf: publish must need the build job" >&2; return 1; }
  (( ok_if )) || { echo "$wf: publish must run only on py-v tags" >&2; return 1; }
  (( ok_env )) || { echo "$wf: publish must use environment pypi" >&2; return 1; }
  (( ok_url )) || { echo "$wf: the environment url must name pyrmathextreme" >&2; return 1; }
  (( ok_pypa )) || { echo "$wf: publish must use pypa/gh-action-pypi-publish" >&2; return 1; }
  (( ok_pyproject )) || { echo "$wf: publish must check the version against python/pyproject.toml" >&2; return 1; }
  (( ok_pattern )) || { echo "$wf: publish must download the wheels-* artifacts" >&2; return 1; }
  (( idt == 1 )) || { echo "$wf: id-token: write must appear exactly once" >&2; return 1; }
  [[ $pub == *'id-token: write'* ]] || { echo "$wf: id-token: write must be in the publish job" >&2; return 1; }
  return 0
}

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "npm.yml publishes to npm only on npm-v* tags from environment npm (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml publishes to PyPI on py-v* tags only (standard-library check)"
check_publish_workflow .github/workflows/wheels.yml || fail "wheels.yml publish rules are broken"
# Builtins only (no mktemp, no rm): the gate tests run this step with a stub-only PATH.
no_pub_wf=
unpinned_wf=
line=
while IFS= read -r line || [ -n "$line" ]; do
  [[ $line == '  publish:' ]] && break
  no_pub_wf+="$line"$'\n'
done < .github/workflows/wheels.yml
if check_publish_workflow <(printf '%s' "$no_pub_wf") 2>/dev/null; then fail "publish check accepted a wheels.yml without the publish job"; fi
while IFS= read -r line || [ -n "$line" ]; do
  unpinned_wf+="${line/pypa\/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3/pypa\/gh-action-pypi-publish@v1}"$'\n'
done < .github/workflows/wheels.yml
if check_publish_workflow <(printf '%s' "$unpinned_wf") 2>/dev/null; then fail "publish check accepted an unpinned action"; fi

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "install lines: no pip or npm install line names a version"
python3 -I tools/check_install_lines.py --self-test
python3 -I tools/check_install_lines.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("release files: " + message)


citation = Path("CITATION.cff").read_text(encoding="utf-8")
# Read the seed's scalar CFF fields without a YAML dependency. Reject duplicates.
def scalar(key):
    values = re.findall(r"^" + re.escape(key) + r":[ \t]*(.*)$", citation, re.MULTILINE)
    require(len(values) == 1, "CITATION.cff needs one " + key)
    value = values[0].strip()
    if value.startswith('"'):
        return json.loads(value)
    return value


require(scalar("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = scalar("title")
require(isinstance(title, str) and bool(title.strip()), "CITATION.cff needs a title")
require(scalar("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
for match in re.finditer(r'^\s*(?:-\s+)?(orcid|doi|date-released):[ \t]*(.*)$', citation, re.MULTILINE):
    require(match[2].strip() == '""', "CITATION.cff " + match[1] + " must be absent or empty")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", ".zenodo.json " + key + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list that a packed test or build reads.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def stop(message):
    raise SystemExit("crates.io package: " + message)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    stop("cargo package --list failed (exit " + str(result.returncode) + "): " + result.stderr.strip())
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    extra = any(path == e or path.startswith(e.rstrip("/") + "/") for e in EXTRA)
    if path not in ALLOWED and not path.startswith(FOLDERS) and not extra:
        stop("path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in paths:
        stop("required path missing from the package: " + path)
fd, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(fd)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    stop("archive is " + str(size) + " bytes, more than " + str(LIMIT))
print("crates.io package: " + str(len(paths)) + " files, archive " + str(size) + " bytes")
PY_PACKAGE

step "crates.io package: the unpacked package passes its own tests with no python3, node or git"
python3 -I - "$PWD" <<'PY_PACKAGE_TEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

# Uses the local ricemath-core until 0.1.3 is on crates.io; this goes away then.
LOCAL_CORE_PATCH = 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
repo = sys.argv[1]


def stop(message):
    raise SystemExit("package test: " + message)


for old in glob.glob(os.path.join(repo, "target", "package", "ricemath-extreme-*.crate")):
    os.remove(old)
result = subprocess.run(
    # Uses the local ricemath-core until 0.1.3 is on crates.io; this goes away then.
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", LOCAL_CORE_PATCH],
    cwd=repo, capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    stop("cargo package failed: " + result.stderr.strip())
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-extreme-*.crate"))
if len(crates) != 1:
    stop("expected exactly one .crate file, found " + str(len(crates)))
work = tempfile.mkdtemp(prefix="extreme-package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work)
    # The archive sets every file time to 2006; cargo would then reuse test programs that a
    # former run built for another temporary folder, so give the files the time of now.
    for folder, _names, files in os.walk(work):
        for name in files:
            os.utime(os.path.join(folder, name))
    unpacked = glob.glob(os.path.join(work, "ricemath-extreme-*"))
    if len(unpacked) != 1:
        stop("the crate holds no single package folder")
    # The unpacked folder gets the same local copy of ricemath-core as the package step used.
    shutil.copytree(os.path.join(repo, "vendor", "generated", "num-core"),
                    os.path.join(unpacked[0], "vendor", "generated", "num-core"))
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bindir, name))
    for name in ("python3", "node", "git"):
        path = os.path.join(bindir, name)
        with open(path, "w") as handle:
            handle.write("#!/bin/sh\necho 'package test: " + name + " is not available here' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")

    for key in ("HOME", "CARGO_HOME", "RUSTUP_HOME"):
        if key in os.environ:
            env[key] = os.environ[key]
    run = subprocess.run(
        [os.path.join(bindir, "cargo"), "test", "--offline", "--config", LOCAL_CORE_PATCH],
        cwd=unpacked[0], env=env, capture_output=True, text=True, check=False,
    )
    output = run.stdout + run.stderr
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", output))
    if run.returncode != 0:
        print(output)
        stop("cargo test failed in the unpacked package (exit " + str(run.returncode) + ")")
    print("package test: " + str(total) + " tests passed in the unpacked package")
    if total == 0:
        stop("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_PACKAGE_TEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: each listed public function has its sources and its method (standard-library check)"
python3 -I tools/bibliography.py --check

step "user text: no plan row, no task name in pages, citations or doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "NOT APPLICABLE: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "NOT APPLICABLE: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace
step "committed output status test ran (no NOT-RUN line)"
if ! not_run_out=$(RICEMATH_GATE=1 cargo test --offline --locked $J --test no_committed_output -- --nocapture 2>&1); then
  printf '%s\n' "$not_run_out"
  fail "tests/no_committed_output.rs failed"
fi
if printf '%s\n' "$not_run_out" | grep -q 'NOT-RUN:'; then
  printf '%s\n' "$not_run_out" | grep 'NOT-RUN:' >&2
  fail "the committed output status test did not run"
fi
cargo test --offline --locked $J --bench batch
cargo test --offline --locked $J --bench plain_calls

step "SIMD: clippy and tests with the feature enabled"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "ARM64 NEON: clippy and batch tests under QEMU"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "docs/validation-report.json is what examples/validation_report.rs writes"
REPORT="${CARGO_TARGET_DIR:-$PWD/target}/validation-report.json"
cargo run --offline --locked $J --example validation_report -- "$REPORT"
cmp "$REPORT" docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "Python: package name prefix is pyrmath"
# Each prefix is split in two parts so this file does not name the old prefix itself.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python bindings: lint and format"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python bindings: build C library and run tests"
cargo build --offline --locked $J --release -p ricemath-extreme-capi
PYTHONPATH=python python3 -m pytest -q python/tests --ignore=python/tests/test_replay.py --ignore=python/tests/test_threads_four.py
mkdir -p target/python
cargo run --offline --locked ${J:-} --quiet -p ricemath-extreme-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_EXTREME_RESULTS="$PWD/target/python/fixture_results.tsv" PYTHONPATH=python python3 -m pytest -q python/tests/test_replay.py python/tests/test_threads_four.py

step "Java: required tools, Java 22 FFM compile, header coverage and native replay"
require_tool javac
require_tool java
require_tool javadoc
mkdir -p target/java/classes
nice -n 10 javac --release 22 -Xlint:all -Werror -d target/java/classes \
  java/src/main/java/com/ricemath/extreme/*.java java/src/test/java/com/ricemath/extreme/*.java
nice -n 10 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.extreme.lib="$PWD/target/release/libricemath_extreme_capi.so" \
  -cp target/java/classes com.ricemath.extreme.BindingTest target/python/fixture_results.tsv
nice -n 10 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.extreme.lib="$PWD/target/release/libricemath_extreme_capi.so" \
  -cp target/java/classes com.ricemath.extreme.MeasuredTest
nice -n 10 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.extreme.lib="$PWD/target/release/libricemath_extreme_capi.so" \
  -cp target/java/classes com.ricemath.extreme.UncertainMethodsTest

step "Java: offline jar packaging, Maven metadata and bundled native replay"
require_tool jar
nice -n 10 java -cp target/java/classes com.ricemath.extreme.PackagingTest
case "$(uname -s)" in
  Linux) java_os=linux; java_file=libricemath_extreme_capi.so ;;
  Darwin) java_os=macos; java_file=libricemath_extreme_capi.dylib ;;
  MINGW*|MSYS*) java_os=windows; java_file=ricemath_extreme_capi.dll ;;
  *) fail "unsupported Java gate operating system" ;;
esac
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "unsupported Java gate architecture" ;;
esac
mkdir -p "target/java/resources/native/$java_os-$java_arch" target/java/api target/java/tests
cp "target/release/$java_file" "target/java/resources/native/$java_os-$java_arch/"
nice -n 10 javac --release 22 -Xlint:all -Werror -d target/java/api \
  java/src/main/java/com/ricemath/extreme/*.java
nice -n 10 javac --release 22 -Xlint:all -Werror -cp target/java/api -d target/java/tests \
  java/src/test/java/com/ricemath/extreme/*.java
jar --create --file target/java/ricemath-extreme.jar -C target/java/api . -C target/java/resources .
env -u RICEMATH_EXTREME_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  nice -n 10 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/java/ricemath-extreme.jar:target/java/tests \
  com.ricemath.extreme.BindingTest target/python/fixture_results.tsv jar
env -u RICEMATH_EXTREME_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  nice -n 10 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/java/ricemath-extreme.jar:target/java/tests com.ricemath.extreme.PackagingTest missing
env -u RICEMATH_EXTREME_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  nice -n 10 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/java/ricemath-extreme.jar:target/java/tests com.ricemath.extreme.PackagingTest cleanup

step "C#: required tool, offline build, format check and tests"
require_tool dotnet
mkdir -p target/csharp/no-source
for cs_project in csharp/src/RiceMath.Extreme.csproj csharp/tests/RiceMath.Extreme.Tests.csproj; do
  nice -n 10 dotnet restore "$cs_project" -p:RestoreSources="$PWD/target/csharp/no-source" --verbosity quiet
done
nice -n 10 dotnet build csharp/tests/RiceMath.Extreme.Tests.csproj --no-restore --verbosity quiet
for cs_project in csharp/src/RiceMath.Extreme.csproj csharp/tests/RiceMath.Extreme.Tests.csproj; do
  nice -n 10 dotnet format --verify-no-changes --no-restore "$cs_project"
done
RICEMATH_EXTREME_LIB="$PWD/target/release/libricemath_extreme_capi.so" \
  nice -n 10 dotnet target/csharp/bin/RiceMath.Extreme.Tests/Debug/net10.0/RiceMath.Extreme.Tests.dll target/python/fixture_results.tsv

step "C#: pack for this platform, check metadata, replay against the local package"
bash csharp/pack.sh

mw=.github/workflows/maven.yml
if test -d .github/workflows; then
  grep -q "^  workflow_dispatch:" "$mw" || fail "maven.yml: no manual start"
  grep -q "tags: \['v\*'\]" "$mw" || fail "maven.yml: no v* tag trigger"
  grep -q "if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')" "$mw" || fail "maven.yml: publish is not tag-only"
  grep -q "environment: maven-central" "$mw" || fail "maven.yml: no maven-central environment"
  grep -q "already on Maven Central; nothing to publish." "$mw" || fail "maven.yml: no already-published stop"
  grep -q "publishing secret .variable is not set" "$mw" || fail "maven.yml: no missing-secret message"
  if grep "uses:" "$mw" | grep -Ev 'uses: [^@ ]+@[0-9a-f]{40} # ' | grep -q .; then fail "maven.yml: an action is not pinned to a full commit id"; fi
  if grep "uses:" "$mw" | grep -Eq 'uses: ricemath/|/\.github/workflows/'; then fail "maven.yml: uses a workflow of another repository"; fi
  for t in $(sed -n 's/^ *- target: //p' .github/workflows/c-release.yml | sort -u | grep -v '^aarch64-pc-windows-msvc$'); do
    test "$(grep -c -- "- target: $t\$" "$mw")" = 2 || fail "maven.yml: matrix lacks target $t"
  done
fi

nw=.github/workflows/nuget.yml
if test -d .github/workflows; then
  grep -q "^  workflow_dispatch:" "$nw" || fail "nuget.yml: no manual start"
  grep -q "tags: \['v\*'\]" "$nw" || fail "nuget.yml: no v* tag trigger"
  grep -q "name: nuget-package" "$nw" || fail "nuget.yml: no nuget-package artifact"
  if grep -Eqi 'nuget push|api-key|secrets\.' "$nw"; then fail "nuget.yml: has a publish step or a key"; fi
  if grep "uses:" "$nw" | grep -Ev 'uses: [^@ ]+@[0-9a-f]{40} # ' | grep -q .; then fail "nuget.yml: an action is not pinned to a full commit id"; fi
  if grep "uses:" "$nw" | grep -Eq 'uses: ricemath/|/\.github/workflows/'; then fail "nuget.yml: uses a workflow of another repository"; fi
  for t in $(sed -n 's/^ *- target: //p' .github/workflows/c-release.yml | sort -u | grep -v '^aarch64-pc-windows-msvc$'); do
    test "$(grep -c -- "- target: $t\$" "$nw")" = 1 || fail "nuget.yml: matrix lacks target $t"
  done
fi

step "Java: user-page example and warning-free API documentation"
nice -n 10 java --enable-native-access=ALL-UNNAMED \
  -Dricemath.extreme.lib="$PWD/target/release/libricemath_extreme_capi.so" \
  -cp target/java/classes com.ricemath.extreme.Example > target/java/example.actual
awk '
  /^```text$/ { capture = 1; next }
  capture && /^```$/ { exit }
  capture { print }
' java/README.md > target/java/example.expected
test -s target/java/example.expected
diff -u target/java/example.expected target/java/example.actual
nice -n 10 javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/javadoc \
  java/src/main/java/com/ricemath/extreme/*.java

step "Python: source package without a built C library, install check and free-threaded feature check"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs is not equal to the C headers (run tools/gen_keep.py)"
python3 -I tools/python/check_sdist.py --self-test
rm -rf target/sdist-out python/pyrmathextreme/_lib
rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
mkdir -p target/sdist-out
CARGO_NET_OFFLINE=true bash tools/python/build_sdist.sh target/sdist-out || fail "the source package could not be built"
python3 -I tools/python/add_core_to_sdist.py target/sdist-out || fail "the checked copy of ricemath-core could not be added to the source package"
python3 -I tools/python/check_sdist.py target/sdist-out || fail "the source package has wrong content"
CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$PWD/target/sdist-build" bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
cargo check --offline ${J:-} --manifest-path python/pyo3/Cargo.toml --target-dir "$PWD/target/pyo3" --no-default-features --features free-threaded

step "Python: maturin wheel (pyo3 module + ctypes layer), install, import check and replay"
bash tools/python/stage_licences.sh
cmp LICENSE-MIT python/LICENSE-MIT || fail "python/LICENSE-MIT differs from LICENSE-MIT"
cmp LICENSE-APACHE python/LICENSE-APACHE || fail "python/LICENSE-APACHE differs from LICENSE-APACHE"
cmp NOTICE python/NOTICE || fail "python/NOTICE differs from NOTICE"
wheel_root="$PWD"
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathextreme/_lib
# The ctypes layer of the wheel: the C library built above, copied in for the build only.
mkdir -p python/pyrmathextreme/_lib
cp "target/release/libricemath_extreme_capi.so" python/pyrmathextreme/_lib/
if python3 -c 'import maturin' >/dev/null 2>&1; then
  echo "wheel builder: maturin (python/pyproject.toml)"
  CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$wheel_root/target/pyo3" \
    python3 -m pip wheel -q --no-deps --no-build-isolation --no-index -w target/wheels ./python
else
  # The maturin Python module is absent: build the same wheel layout from
  # [tool.maturin] with cargo and zipfile. CI builds with maturin (.github/workflows/wheels.yml).
  echo "wheel builder: tools/build_wheel_offline.py (maturin program is available without its Python module)"
  cargo build --offline --locked ${J:-} --release --manifest-path python/pyo3/Cargo.toml --target-dir "$wheel_root/target/pyo3"
  python3 -I tools/build_wheel_offline.py "$wheel_root" "$wheel_root/target/pyo3/release/lib_native_pyo3.so" target/wheels
fi
rm -rf python/pyrmathextreme/_lib
wheels=(target/wheels/pyrmathextreme-0.1.2-cp311-abi3-*.whl)
if [ "${#wheels[@]}" -ne 1 ] || [ ! -f "${wheels[0]}" ]; then
  fail "expected exactly one pyrmathextreme-0.1.2-cp311-abi3-*.whl in target/wheels"
fi
python3 -I tools/python/check_wheel_licences.py target/wheels || fail "wheel licence files differ from the repository root"
rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
python3 -m zipfile -l "${wheels[0]}" | grep -E '^pyrmathextreme/_lib/(lib)?ricemath_extreme_capi\.' >/dev/null \
  || fail "the wheel ${wheels[0]} holds no pyrmathextreme/_lib/ C library"
python3 -m zipfile -l "${wheels[0]}" | grep -E '^pyrmathextreme/_native_pyo3\.' >/dev/null \
  || fail "the wheel ${wheels[0]} holds no pyrmathextreme/_native_pyo3 module"
python3 -m zipfile -l "${wheels[0]}" | grep -E '^pyrmathextreme/_native\.py ' >/dev/null \
  || fail "the wheel ${wheels[0]} holds no ctypes layer pyrmathextreme/_native.py"
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "${wheels[0]}"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  env -u RICEMATH_EXTREME_LIB -u PYTHONPATH "$wheel_root/target/wheel-venv/bin/python" -c 'import pathlib, sys, pyrmathextreme
assert "wheel-venv" in pathlib.Path(pyrmathextreme.__file__).parts, pyrmathextreme.__file__
assert pyrmathextreme.BACKEND == "pyo3", pyrmathextreme.BACKEND
native = sys.modules["pyrmathextreme._native_pyo3"]
assert "wheel-venv" in pathlib.Path(native.__file__).parts and not native.__file__.endswith(".py"), native.__file__
assert "site-packages" in pathlib.Path(native.__file__).parts, native.__file__
assert pyrmathextreme.gev_cdf.__wrapped__ is native.gev_cdf
import struct
assert struct.pack("d", pyrmathextreme.gev_cdf(3.0, 3.0, 2.0, 0.5)) == struct.pack("d", native.gev_cdf(3.0, 3.0, 2.0, 0.5))'
  env -u RICEMATH_EXTREME_LIB -u PYTHONPATH RICEMATH_EXTREME_RESULTS="$wheel_root/target/python/fixture_results.tsv" \
    RICEMATH_EXTREME_BACKEND=pyo3 RICEMATH_EXTREME_PYO3=1 \
    "$wheel_root/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . \
    "$wheel_root/python/tests/test_replay.py" "$wheel_root/python/tests/test_import_switch.py"
  # Information only: call time of the ctypes layer and the pyo3 module (docs/python.md).
  env -u RICEMATH_EXTREME_LIB -u PYTHONPATH "$wheel_root/target/wheel-venv/bin/python" -I "$wheel_root/tools/bench_python_overhead.py"
)

step "Python pyo3: fmt, clippy, build into the wheel venv, error class and parity tests (python/pyo3)"
PYO3_MANIFEST=python/pyo3/Cargo.toml
PYO3_TARGET="$PWD/target/pyo3"
cargo fmt --manifest-path "$PYO3_MANIFEST" --check
cargo clippy --offline --locked $J --manifest-path "$PYO3_MANIFEST" --target-dir "$PYO3_TARGET" --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path "$PYO3_MANIFEST" --target-dir "$PYO3_TARGET"
pyo3_dir=$(target/wheel-venv/bin/python -c 'import pathlib, pyrmathextreme; print(pathlib.Path(pyrmathextreme.__file__).parent)')
cp "$PYO3_TARGET/release/lib_native_pyo3.so" "$pyo3_dir/_native_pyo3.abi3.so"
(
  cd target/wheel-run
  env -u RICEMATH_EXTREME_LIB -u PYTHONPATH RICEMATH_EXTREME_PYO3=1 \
    "$wheel_root/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . "$wheel_root/python/tests/test_pyo3_errors.py" "$wheel_root/python/tests/test_pyo3_parity.py"
)

step "C library: the header is generated and valid C99"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_uncertain.py --check
python3 -I tools/gen_ada_uncertain.py --check
python3 -I tools/check_ada_c.py --self-test
python3 -I tools/check_ada_c.py
python3 -I tools/gen_csharp_uncertain.py --check
printf '#include "ricemath_extreme.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-extreme-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_extreme_capi.a -ldl -lpthread -lm -o target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain.c target/release/libricemath_extreme_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain tests/data/uncertain_reference.tsv
target/capi/smoke

step "C library: the header names equal the exported symbols"
sed -nE 's/^(int32_t |const char \*)(rm_extreme_[a-z0-9_]+)\(.*/\2/p' capi/include/ricemath_extreme.h capi/include/ricemath_extreme_uncertain.h | LC_ALL=C sort > target/capi/names.header
nm -D --defined-only target/release/libricemath_extreme_capi.so | awk '$3 ~ /^rm_extreme_/ { print $3 }' | LC_ALL=C sort > target/capi/names.library
test -s target/capi/names.header
diff -u target/capi/names.header target/capi/names.library

step "C library: no_std code on the host"
cargo rustc --offline --locked $J -p ricemath-extreme-capi --lib --crate-type rlib --no-default-features -- -D warnings

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-extreme-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_extreme_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_extreme_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_extreme_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  o="tests/fixtures/$(basename "$f")"
  cmp -s "$f" "$o" || fail "fixture copy differs: $f and $o"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && GOLANGCI_LINT_CACHE="$XDG_CACHE_HOME/golangci-lint" golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && GOFLAGS="-trimpath -tags=ricemath_capi" CGO_ENABLED=1 go test -race -count=1 ./... && GOFLAGS="-trimpath -tags=ricemath_capi" CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
if true; then
  tmp=$(mktemp -d)
  cp -R go "$tmp/go"
  (cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
    && test "$(go list -m)" = ricemath.com/extreme \
    && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
  rm -rf "$tmp"
fi

step "Ada: library, style, proof and AUnit tests"
bash ada/gate.sh --self-test
bash ada/gate.sh

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-extreme-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm target/wasm/
node .github/workflows/gate-prerequisites.mjs --wasm-types
cargo run --offline --locked $J --quiet -p ricemath-extreme-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node wasm/tests/edge_parity.mjs target/wasm/ricemath_extreme_wasm.wasm
node wasm/tests/measured.mjs target/wasm/ricemath_extreme_wasm.wasm
bash wasm/build-npm.sh --offline >/dev/null && node --test wasm/tests/readme.mjs
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cmp "$f" "wasm/js/$f" || fail "wasm/js/$f differs from $f (npm package licence files)"
done

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_extreme_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
perl_pms=$(find perl -type f -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $perl_files; do
  perl -Iperl/lib -c "$f"
done
for f in $perl_pms; do
  rc=0
  out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
  printf '%s\n' "$out"
  if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
    echo "podchecker failed on $f"; exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $perl_files
if grep -rnE '## *no critic' perl | grep -vE '## *no critic \([A-Za-z:]+\) -- .+'; then
  echo "a no critic line needs a named policy and ' -- ' reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $perl_files; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests and standalone CPAN tarball outside the repository"
cargo build --offline --locked ${J:-} --release -p ricemath-extreme-capi
mkdir -p target/perl
cargo run --offline --locked ${J:-} --quiet -p ricemath-extreme-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_EXTREME_LIB="$PWD/target/release/libricemath_extreme_capi.so" RICEMATH_EXTREME_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone tarball built and tested outside the repository"
PERL_SRC_TMP=$(mktemp -d)
PERL_UNPACK_TMP=$(mktemp -d)
cp -R perl/. "$PERL_SRC_TMP/"
(cd "$PERL_SRC_TMP" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_SRC_TMP/Math-RiceMath-Extreme-v0.1.2.tar.gz" -C "$PERL_UNPACK_TMP"
(cd "$PERL_UNPACK_TMP/Math-RiceMath-Extreme-v0.1.2" && RICEMATH_EXTREME_LIB="$OLDPWD/target/release/libricemath_extreme_capi.so" perl Makefile.PL && RICEMATH_EXTREME_LIB="$OLDPWD/target/release/libricemath_extreme_capi.so" make test)

MATLAB_START=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style *($|[^ -])|mh:ignore_style *-- *$|pragma Justify *\([^,)]*(,[^,)]*)?\) *;' matlab --include='*.m'; then
  echo "a lint exception needs a reason"; exit 1
fi
for t in mh_style mh_lint mh_metric; do
  # Only mh_metric provides --ci; style and lint already fail on diagnostics.
  if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
done

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
# cppcheck accepts -I, not the compiler option -isystem.
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked ${J:-} --release -p ricemath-extreme-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_extreme_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_extreme_mex.mex
cargo run --offline --locked ${J:-} --quiet -p ricemath-extreme-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_EXTREME_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps took $((SECONDS - MATLAB_START)) seconds"

EXCEL_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "NOT APPLICABLE: excel/tools/addin.mjs is not present"; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "MISSING TOOL: JavaScript package @types/node"
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@a-zA-Z0-9_/-]+(, *[@a-zA-Z0-9_/-]+)* -- [^[:space:]].*'; then
  echo "an eslint-disable needs a rule and ' -- <reason>'"; exit 1
fi
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "MISSING TOOL: JavaScript package typescript-eslint"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ] && [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs check-manifest
else echo "NOT APPLICABLE: excel/manifest.xml or excel/tools/addin.mjs is not present"; fi

step "Excel: custom functions under Node over the wasm module"
# The obsolete skip-policy assertions are replaced by gate-prerequisites.mjs;
# retain every Excel functional test and test the required-tool policy there.
RICEMATH_EXTREME_WASM="$PWD/target/wasm/ricemath_extreme_wasm.wasm" RICEMATH_EXTREME_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test --test-skip-pattern='Given missing tools, when Excel gate runs|Given a lint exception, when gate checks it' excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "NOT APPLICABLE: excel/tools/addin.mjs is not present"; fi
echo "Excel steps took $((SECONDS - EXCEL_START)) seconds"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_START=$SECONDS
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-extreme-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-extreme-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_extreme_capi.a"
# MinGW TLS uses libgcc; embed it so Excel and Wine need no compiler DLL.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_extreme.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$("$XLL_CC" -print-sysroot)/mingw/include
if [ ! -d "$XLL_INCLUDE" ]; then XLL_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
# Keep clang's standard headers ahead of MinGW's compatibility headers.
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c -- -std=c11 --target=x86_64-w64-mingw32 -idirafter "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --force --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-extreme-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_extreme.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL steps took $((SECONDS - XLL_START)) seconds"

step "R: build the package and replay native results with testthat (r/)"
cargo build --offline --locked ${J:-} --release -p ricemath-extreme-capi
mkdir -p target/r/lib
cargo run --offline --locked ${J:-} --quiet -p ricemath-extreme-wasm --example fixture_results > target/r/fixture_results.tsv
export RICEMATH_CAPI_INCLUDE="$PWD/capi/include"
export RICEMATH_CAPI_LIBDIR="$PWD/target/release"
R CMD INSTALL --library="$PWD/target/r/lib" r
export R_LIBS="$PWD/target/r/lib${R_LIBS:+:$R_LIBS}"
export RICEMATH_EXTREME_RESULTS="$PWD/target/r/fixture_results.tsv"
Rscript r/tests/run.R

step "Fortran: generated module matches the header; build, tests and example (fortran/)"
require_tool gfortran
require_tool fpm
python3 -I fortran/tools/gen.py --check
cargo build --offline --locked ${J:-} --release -p ricemath-extreme-capi
mkdir -p target/fortran
cargo run --offline --locked ${J:-} --quiet -p ricemath-extreme-wasm --example fixture_results > target/fortran/fixture_results.tsv
(
  cd fortran
  export LIBRARY_PATH="$PWD/../target/release" LD_LIBRARY_PATH="$PWD/../target/release"
  export RICEMATH_EXTREME_RESULTS="$PWD/../target/fortran/fixture_results.tsv"
  fpm test --flag "-Wall -Werror"
  fpm run --flag "-Wall -Werror" --example quickstart > ../target/fortran/example.actual
)
# The README shows the example and its output as they are.
for block in source:fortran expected\ output:text; do
  awk -v marker="<!-- ${block%:*} of fortran/example/quickstart.f90 -->" -v fence="\`\`\`${block#*:}" '
    $0 == marker { found = 1; next }
    found && $0 == fence { inside = 1; found = 0; next }
    inside && $0 == "```" { exit }
    inside { print }
  ' fortran/README.md > "target/fortran/readme.${block#*:}"
  test -s "target/fortran/readme.${block#*:}"
done
diff -u target/fortran/readme.fortran fortran/example/quickstart.f90
diff -u target/fortran/readme.text target/fortran/example.actual

step "COBOL: copybooks match the header; tests and examples (cobol/)"
require_tool cobc
python3 -I cobol/tools/gen.py --check
cargo build --offline --locked ${J:-} --release -p ricemath-extreme-capi
mkdir -p target/cobol
cargo run --offline --locked ${J:-} --quiet -p ricemath-extreme-wasm --example fixture_results > target/cobol/fixture_results.tsv
# All tests of cobol/: the replay of every fixture row, the error test, both examples and the uncertain test.
bash cobol/tools/test.sh
cargo test --offline --locked ${J:-} --test cobol_uncertainty

step "Go: every function with an uncertainty form in the C header has one in go/"
cargo test --offline --locked ${J:-} --test go_uncertainty_coverage
for block in source:cobol expected\ output:text; do
  awk -v marker="<!-- ${block%:*} of cobol/example/quickstart.cob -->" -v fence="\`\`\`${block#*:}" '
    $0 == marker { found = 1; next }
    found && !open && $0 == fence { open = 1; next }
    open && $0 == "```" { exit }
    open { print }
  ' cobol/README.md > "target/cobol/readme.${block#*:}"
  test -s "target/cobol/readme.${block#*:}"
done
diff -u target/cobol/readme.cobol cobol/example/quickstart.cob
diff -u target/cobol/readme.text target/cobol/example.actual

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: plain words, Languages line, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
