#!/usr/bin/env bash
# Build the C library (if needed), then build, test and run the example of the Fortran binding.
# Run from anywhere. Needs gfortran and fpm (PATH, or $HOME/.local/rlang/bin).
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
lib="$root/target/release"
test -f "$lib/libricemath_interp_capi.a" || { echo "fortran: build capi first (cargo build --release -p ricemath-interp-capi)" >&2; exit 1; }
cd "$here"
flags="-L$lib -Wl,--whole-archive -l:libricemath_interp_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm"
fpm build --link-flag "$flags"
fpm test --link-flag "$flags"
fpm run --example example --link-flag "$flags"
