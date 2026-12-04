Previously uncaught: 2; killed by this row: 2; equivalent: 0.

| Location | Mutation | Regression test and reason |
|---|---|---|
| `capi/src/lib.rs:858`, `error_status` | Delete `Error::LengthMismatch { .. } => 4` | `every_core_error_has_its_stable_status`, `length_errors_double`, and `length_errors_single` require status 4, while deleting the arm selects the wildcard status 11. |
| `capi/src/lib.rs:859`, `error_status` | Delete `Error::BufferTooShort { .. } => 5` | The same tests require status 5 for a core short-work error, while deleting the arm selects the wildcard status 11. |

These mutants are observable through the public Rust helper `error_status` and
are not equivalent. As documented in `docs/c-api.md`, the computational C
functions cannot produce either error: each count fixes the corresponding slice
lengths. Supplying an undersized allocation would violate the C safety contract
and is not a valid regression test.

The tests in `capi/tests/mutants_1_error_status.rs` obtain errors from core
PCHIP and spline calls for both precisions, check the exact helper status, and
check its kind and name through the exported C functions. They cover zero,
one-short, oversized output, and exact-sized work boundaries, with output bits
checked on error and at the successful work boundary. A separate table checks
all core status mappings and every exported kind/name with argument bits.

Validation with cargo-mutants 27.1.0: the initial 74-mutant sweep reported
62 caught, 2 missed, and 10 unviable; the final sweep reported 64 caught,
0 missed, 0 timeouts, and 10 unviable, including both deletions caught.
The final sweep used `TMPDIR` under `target/` after an intervening sweep
encountered build failures with nearly full system temporary storage.
All four new tests passed in 0.00 seconds, including in the workspace run.

`tools/gate.sh` passed Rust tests and documentation, C checks, and WebAssembly
checks, but did not reach `GATE GREEN`: Go compilation ran out of temporary
storage. A retry with temporary storage under `target/` reached Go but reported
missing standard packages; a fresh-cache diagnostic could not start because
the sandbox itself then reported no space left on `/tmp`.
