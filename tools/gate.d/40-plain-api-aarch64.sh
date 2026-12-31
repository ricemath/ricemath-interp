step "plain calls on x86-64 and on aarch64 (same bits)"
cargo test --offline --locked ${J:--j 2} --test plain_api
A64=aarch64-unknown-linux-gnu
if [ -n "$(type -P qemu-aarch64)" ] && [ -n "$(type -P aarch64-linux-gnu-gcc)" ] \
  && rustup target list --installed | grep -qx "$A64" && [ -d /usr/aarch64-linux-gnu ]; then
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked ${J:--j 2} --target "$A64" --test plain_api
else echo "SKIPPED: qemu-aarch64, aarch64-linux-gnu-gcc or the aarch64 target is not installed"; fi
