# INTERP-C-LIBRARY-1-CRATE-CODES-LINEAR-AND-CUBIC

Add workspace member `capi/` (`ricemath-interp-capi`): status codes, a 128-byte thread-local error record, grid checks, and `f64`/`f32` C exports for `Linear` and `PiecewiseCubic`. The core crate keeps `unsafe_code = "forbid"`. `unsafe` stays at the C boundary with a `// SAFETY:` comment. No formula of its own.

Read AGENTS.md, PLAN.md, `Error`, `Linear`, `PiecewiseCubic`, `grid`, and `tools/gate.sh`. Next: write the five files and prove the step-12 tests with `tools/gate.sh`.

- Notes file is in place. Next: workspace lines, `capi` manifest, and `lib.rs` (tests with the implementation).
