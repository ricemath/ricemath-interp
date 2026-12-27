#!/bin/bash
# Build the WebAssembly module and copy it and the licence files into wasm/js/ for `npm pack` or `npm publish`.
# The copied files are git-ignored. Extra cargo flags (for example --offline) come from CARGO_FLAGS.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target_dir=${CARGO_TARGET_DIR:-$root/target}
# shellcheck disable=SC2086 # CARGO_FLAGS is a list of flags.
cargo build --locked ${CARGO_FLAGS:-} --release --target wasm32-unknown-unknown \
  --manifest-path "$root/wasm/Cargo.toml" --target-dir "$target_dir"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_interp_wasm.wasm" "$root/wasm/js/ricemath_interp_wasm.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$root/$f" "$root/wasm/js/$f"; done
echo "wasm/js: ricemath_interp_wasm.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
