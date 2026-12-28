#!/usr/bin/env bash
# Gate of the Swift package: generated files are current, Swift builds without a warning, the tests
# and the example of the page run.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "Swift gate error: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-interp-capi
LIBDIR="$PWD/target/release"
test -f "$LIBDIR/libricemath_interp_capi.so" || fail "the C library was not built"

SCRATCH="$PWD/target/swift"
mkdir -p "$SCRATCH"
FLAGS=(--package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors
    -Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")
# The replay data is the folder tests/fixtures that the Java step reads: no command writes it.
test -f tests/fixtures/slopes.tsv || fail "tests/fixtures is missing"

LOG="$SCRATCH/test.log"
swift test "${FLAGS[@]}" 2>&1 | tee "$LOG"
COUNT="$(grep -E '^[[:space:]]*Executed [0-9]+ tests?, with' "$LOG" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
[ -n "$COUNT" ] && [ "$COUNT" -gt 0 ] || fail "no XCTest test ran"
grep -qE 'Executed [0-9]+ tests?, with 0 failures \(0 unexpected\)' "$LOG" || fail "a test failed"
if grep -qiE 'skipped' "$LOG"; then fail "a test was skipped"; fi
grep -q '^replayed [0-9]* rows in double' "$LOG" || fail "the replay in double did not run"
grep -q '^replayed [0-9]* rows in float' "$LOG" || fail "the replay in float did not run"

# The example of the page: the swift block before the expected output, and the text block after it.
EXAMPLE="$SCRATCH/example"
mkdir -p "$EXAMPLE"
python3 -I - "$EXAMPLE" <<'PY'
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text()
found = re.search(
    r"```swift\n(.*?)```\n\n<!-- expected output of swift/Sources/RiceMathInterpExample/main.swift -->\n"
    r"```text\n(.*?)```",
    page,
    re.DOTALL,
)
if not found:
    sys.exit("Swift page: no example or no expected output")
Path(sys.argv[1], "main.swift").write_text(found.group(1))
Path(sys.argv[1], "expected.txt").write_text(found.group(2))
PY
diff -u "$EXAMPLE/main.swift" swift/Sources/RiceMathInterpExample/main.swift \
    || fail "the example of the page is not the program of the package"
swift build "${FLAGS[@]}" --product RiceMathInterpExample
"$SCRATCH/debug/RiceMathInterpExample" > "$EXAMPLE/actual.txt"
diff -u "$EXAMPLE/expected.txt" "$EXAMPLE/actual.txt"
echo "Swift: $COUNT tests and the example passed"
