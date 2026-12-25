#!/usr/bin/env bash
# Build the C library (if needed), then build and run the COBOL tests and the example.
# Run from anywhere. Needs cobc (GnuCOBOL 3 or later) and python3.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
lib="$root/target/release"
command -v cobc >/dev/null 2>&1 || { echo "cobol: required tool cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
cobc --version | head -1 | grep -Eq '\) ([3-9]|[1-9][0-9])\.' || { echo "cobol: cobc is older than 3" >&2; exit 1; }
test -f "$lib/libricemath_interp_capi.a" || { echo "cobol: build capi first (cargo build --release -p ricemath-interp-capi)" >&2; exit 1; }
out="$root/target/cobol"
mkdir -p "$out"
python3 -I "$here/test/gen_cases.py" "$root/tests/fixtures" "$out/cases.bin"
flags=(-x -free -static -I "$here/copybooks" -L "$lib" -Q -Wl,--whole-archive -l:libricemath_interp_capi.a -Q -Wl,--no-whole-archive -ldl -lpthread -lm)
quiet() { grep -v -e FORTIFY -e 'previous definition' || true; }
cobc "${flags[@]}" -o "$out/replay" "$here/test/replay.cob" 2>&1 | quiet
cobc "${flags[@]}" -o "$out/rational" "$here/test/rational.cob" 2>&1 | quiet
cobc "${flags[@]}" -o "$out/example" "$here/example/example.cob" 2>&1 | quiet
cobc "${flags[@]}" -o "$out/groups" "$here/example/groups.cob" 2>&1 | quiet
cobc "${flags[@]}" -o "$out/fd" "$here/test/fd.cob" 2>&1 | quiet
cobc "${flags[@]}" -o "$out/unc" "$here/test/unc.cob" 2>&1 | quiet
cobc "${flags[@]}" -o "$out/spl" "$here/test/spl.cob" 2>&1 | quiet
cobc "${flags[@]}" -o "$out/nd" "$here/test/nd.cob" 2>&1 | quiet
test -x "$out/replay" && test -x "$out/rational" && test -x "$out/example" && test -x "$out/groups" && test -x "$out/fd" && test -x "$out/unc" && test -x "$out/spl" && test -x "$out/nd" || { echo "cobol: build failed" >&2; exit 1; }
"$out/replay" "$out/cases.bin"
"$out/rational"
"$out/fd"
"$out/unc"
"$out/spl"
"$out/nd"
"$out/example"
"$out/groups" | diff - "$here/example/groups.out"
