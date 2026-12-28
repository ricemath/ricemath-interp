#!/usr/bin/env bash
# Visual Basic step: build the example and the tests over the C# assembly, offline, then run them.
# The tests replay tests/fixtures (the data of the C# tests) and check the function names of vb/README.md.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-interp-capi
LIB="$PWD/target/release/libricemath_interp_capi.so"
case "$(uname -s)" in
  Darwin) LIB="$PWD/target/release/libricemath_interp_capi.dylib" ;;
esac
test -f "$LIB" || { echo "FAIL: $LIB is not built" >&2; exit 1; }

OUT=target/vb
rm -rf "$OUT"
mkdir -p "$OUT/nosrc"
for project in vb/tests/RiceMath.Interp.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$project" -c Release --artifacts-path "$OUT/out" --nologo -v q -warnaserror \
    -p:RestoreSources="$PWD/$OUT/nosrc"
done

export RICEMATH_INTERP_LIB="$LIB"
dotnet "$OUT/out/bin/RiceMath.Interp.Vb.Tests/release/RiceMath.Interp.Vb.Tests.dll" tests/fixtures vb/README.md

# The example of the page: its output must be the block of the page.
awk '/^<!-- expected output of vb\/example\/Program.vb -->$/ { marked = 1; next }
     marked && /^```/ { fence++; next }
     marked && fence == 1 { print }
     fence == 2 { exit }' vb/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected"
dotnet "$OUT/out/bin/Example/release/Example.dll" > "$OUT/example.actual"
diff -u "$OUT/example.expected" "$OUT/example.actual"
echo "Visual Basic steps passed"
