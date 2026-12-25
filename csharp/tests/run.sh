#!/usr/bin/env bash
# Build the C# binding offline, check its format, and run its tests, the example of csharp/README.md and the loader checks.
# Usage: csharp/tests/run.sh   (run from the repository root; the C library must be built in target/release)
set -euo pipefail

command -v dotnet >/dev/null 2>&1 || { echo "FAIL: required tool dotnet is not installed" >&2; exit 1; }

OUT=target/csharp
LIB="$PWD/target/release/libricemath_interp_capi.so"
case "$(uname -s)" in
  Darwin) LIB="$PWD/target/release/libricemath_interp_capi.dylib" ;;
esac
test -f "$LIB" || { echo "FAIL: $LIB is not built" >&2; exit 1; }

rm -rf "$OUT"
for project in csharp/src csharp/tests csharp/examples/Example; do
  dotnet build "$project" --artifacts-path "$OUT" --nologo -v q -warnaserror
done
for project in csharp/src csharp/tests csharp/examples/Example; do
  dotnet format "$project" --verify-no-changes --no-restore
done

TESTS="$OUT/bin/RiceMath.Interp.Tests/debug/RiceMath.Interp.Tests.dll"
export RICEMATH_INTERP_LIB="$LIB"
dotnet "$TESTS" replay tests/fixtures
dotnet "$TESTS" coverage capi/include/ricemath_interp.h csharp/README.md
dotnet "$TESTS" splines tests
dotnet "$TESTS" rational
dotnet "$TESTS" aaa tests
dotnet "$TESTS" derivs tests

dotnet "$TESTS" grids tests csharp/README.md
dotnet "$TESTS" errors
dotnet "$TESTS" threads

# The example of the page: its output must be the block of the page.
awk '/^<!-- expected output of csharp\/examples\/Example\/Program.cs -->$/ { marked = 1; next }
     marked && /^```/ { fence++; next }
     marked && fence == 1 { print }
     fence == 2 { exit }' csharp/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected"
dotnet "$OUT/bin/Example/debug/Example.dll" > "$OUT/example.actual"
diff -u "$OUT/example.expected" "$OUT/example.actual"

# A missing library: the message names the variable and the file.
RICEMATH_INTERP_LIB=/nonexistent/libricemath_interp_capi.so dotnet "$TESTS" loader
env -u RICEMATH_INTERP_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH dotnet "$TESTS" loader
echo "C# steps passed"
