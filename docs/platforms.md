# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or a
start by hand. To start it by hand, use
`gh workflow run release-ci.yml --ref <branch>` or select **Run workflow** on the
workflow's Actions page. The local check for every change is `tools/gate.sh`.

The workflow runs these jobs:

- `gate` on `ubuntu-latest` runs `tools/gate.sh`, with Rust clippy and rustfmt,
  the `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node 22.
  It checks that the gate's last line is `GATE GREEN`. Optional tools that are
  absent follow the gate's own `SKIPPED` paths.
- `native` runs release workspace tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64).
  When `capi/tests/smoke.c` exists, it also builds `ricemath-interp-capi` and
  compiles and runs the C smoke test with the platform's C compiler.
- `emulated` on `ubuntu-latest` uses cross-rs with QEMU user emulation inside
  its Docker images to run the root crate's release tests and full fixture
  replay with the spec tolerances for `s390x-unknown-linux-gnu` (big-endian)
  and `riscv64gc-unknown-linux-gnu`.

In a private repository, macOS, Windows and arm runner minutes count against
the account's allowance. The workflow publishes nothing.

The result table of each run is added to this page by hand after the run.
