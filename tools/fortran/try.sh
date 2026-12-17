#!/usr/bin/env bash
set -e
root=$(pwd)
cargo build --offline --locked --release -p ricemath-interp-capi 2>&1 | tail -2
cd fortran
F="-L$root/target/release -l:libricemath_interp_capi.a -ldl -lpthread -lm"
fpm build --link-flag "$F" 2>&1 | tail -12
fpm test --link-flag "$F" 2>&1 | tail -12
