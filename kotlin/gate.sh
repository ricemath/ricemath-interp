#!/usr/bin/env bash
# Gate of the Kotlin package: generated files are current, Kotlin compiles, tests and the page example run.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate error: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLIN_HOME_LIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib"
STDLIB="$KOTLIN_HOME_LIB/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in $KOTLIN_HOME_LIB"

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-interp-capi
LIB="$PWD/target/release/libricemath_interp_capi.so"
test -f "$LIB" || fail "the C library was not built"

OUT=target/kotlin
mkdir -p "$OUT"
find "$OUT" -mindepth 1 -delete
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example/classes"
javac --release 22 -d "$OUT/java" $(find java/src/main -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" kotlin/src/main/kotlin kotlin/src/test/kotlin
CP="$OUT/classes:$OUT/java:$STDLIB"
run() { java --enable-native-access=ALL-UNNAMED "-Dricemath.interp.lib=$LIB" -cp "$1" "${@:2}"; }
# The replay data is the directory that the Java step reads: tests/fixtures (no command writes it).
run "$CP" TestMainKt coverage capi/include/ricemath_interp.h kotlin/not-in-this-package.tsv
run "$CP" TestMainKt replay tests/fixtures
run "$CP" TestMainKt errors
run "$CP" TestMainKt page kotlin/README.md

# The example of the page: the kotlin block that has "fun main", and the text block after the marker.
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

page = Path("kotlin/README.md").read_text()
code = re.search(r"```kotlin\n(.*?fun main.*?)```", page, re.DOTALL)
expected = re.search(
    r"<!-- expected output of kotlin/examples/Example.kt -->\n```text\n(.*?)```", page, re.DOTALL
)
if not code or not expected:
    sys.exit("Kotlin page: no example or no expected output")
Path(sys.argv[1], "Example.kt").write_text(code.group(1))
Path(sys.argv[1], "expected.txt").write_text(expected.group(1))
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example/classes" "$OUT/example/Example.kt"
run "$OUT/example/classes:$CP" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin: tests and example passed"
