#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "PHP is older than 8.2\n"); exit(1); } if (!extension_loaded("ffi")) { fwrite(STDERR, "extension_loaded(\"ffi\") is false\n"); exit(1); }'

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-interp-capi
test -f target/release/libricemath_interp_capi.so

mkdir -p target/php

for file in php/src/*.php php/tests/*.php php/examples/*.php; do
  php -l "$file" >/dev/null
done

export RICEMATH_INTERP_LIB="$PWD/target/release/libricemath_interp_capi.so"
run_php() {
  php -d ffi.enable=1 -d error_reporting=E_ALL -d display_errors=1 "$@"
}

run_php php/tests/coverage.php
run_php php/tests/replay.php tests/fixtures
run_php php/tests/errors.php
run_php php/tests/loader.php
run_php php/tests/page.php

awk '/^<!-- expected output of php\/examples\/example.php -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' php/README.md > target/php/example.expected
test -s target/php/example.expected
run_php php/examples/example.php > target/php/example.actual
diff -u target/php/example.expected target/php/example.actual
