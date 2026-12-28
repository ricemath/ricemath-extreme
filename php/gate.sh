#!/usr/bin/env bash
# PHP package gate: generated files, C library, replay data, syntax, tests and the page example.
set -euo pipefail
here=${BASH_SOURCE[0]}
case $here in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the ffi extension is not loaded" >&2; exit 1; }
echo "PHP: $(php -r 'echo PHP_VERSION;')"

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-extreme-capi
lib="$PWD/target/release/libricemath_extreme_capi.so"
test -f "$lib"
mkdir -p target/php/vendor
# The same replay data as the Java step of tools/gate.sh; written here, not read from an earlier step.
cargo run --offline --locked --quiet -p ricemath-extreme-wasm --example fixture_results > target/php/fixture_results.tsv

for f in $(find php -name '*.php' | sort); do php -l "$f" >/dev/null; done
bash -n php/gate.sh

run() { RICEMATH_EXTREME_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 "$@"; }
for t in coverage errors loader; do run "php/tests/$t.php"; done
run php/tests/replay.php target/php/fixture_results.tsv
run php/tests/page.php

# The example of the page: take it and its output from the page, run it and compare.
cat > target/php/vendor/autoload.php <<'AUTOLOAD'
<?php
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Extreme\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__, 3) . '/php/src/' . substr($class, strlen($prefix)) . '.php';
    }
});
AUTOLOAD
php php/tests/page.php extract target/php
run target/php/example.php > target/php/example.actual
diff -u target/php/example.expected target/php/example.actual
echo "PHP: gate passed"
