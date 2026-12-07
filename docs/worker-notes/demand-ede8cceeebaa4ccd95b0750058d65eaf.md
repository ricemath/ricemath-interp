I will reproduce the wide cubic interval failure before changing its arithmetic.
I will keep the caller's floating-point type and preserve existing error names.
I will add independent value and derivative checks for ordinary and extreme intervals.
I will leave fixtures and oracle sources unchanged and run focused tests and the project gate.
Enabled regression fails as expected (0.0 versus 0.5); added independent scaled-polynomial and error tests before the arithmetic repair.
Added a normalized Hermite-basis fallback for coefficient range loss, preserving the ordinary local form and shared error checks; now running both focused suites.
Focused suites pass and gate passed Rust lint checks; extending edge coverage to overflowing endpoint differences and large constants before final validation.
The added large-constant test exposed derivative-basis overflow; changed derivatives to use the secant and added coverage for secants that underflow while values remain representable.
All 12 cubic tests and all 4 verification tests pass, including the enabled wide interval regression; the final gate has passed fixture, spec, formatting, and Clippy checks.
Final gate passed workspace tests and the unchanged validation report; waiting for no_std and cross-language checks, with no further code changes planned.
- 2026-12-07T00:54:34Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-ede8cceeebaa4ccd95b0750058d65eaf.md, spec/piecewise_cubic.yaml, src/cubic.rs, tests/cubic.rs, tests/sverif.rs.
Gate passed no_std, microcontroller, C, and 14059 bit-identical wasm calls, then staticcheck failed on a read-only cache; rerunning with XDG_CACHE_HOME under /tmp.
The cache-adjusted gate has repeated Rust/no_std/C/wasm checks successfully and reached Go linting; repository gate configuration remains unchanged.
Go static checks report zero issues and Go/cgo race tests pass; final gate continues through cross builds and the remaining bindings.
Go cross builds are still running without errors using the writable temporary cache; no additional source changes are needed.
Go cross builds and all 192 Perl checks pass; MATLAB lint and reported Octave tests pass, and the final gate is continuing.
MATLAB replay matched 14063 results with zero differences; all 17 Excel tests pass, and the gate has reached XLL build checks.
XLL cross build and lint pass, but Wine cannot write /run/user/1000; rerunning the unchanged gate with XDG_RUNTIME_DIR in /tmp as well as the temporary cache.
Final retry with writable cache and runtime directories has passed Rust, C, wasm, and Go again; continuing through binding checks without changing the patch.
Perl passed again and MATLAB replay is running in the final gate retry; waiting for completion before handoff.
Final retry passed MATLAB and Excel again and reached XLL checks with the temporary Wine runtime directory configured.
Final: implementation, spec, and all new tests are complete; focused tests pass and the full gate passes through XLL build/lint, but Wine cannot create /run/user/1000/wine/server-802-1600a03 on this read-only sandbox even with XDG_RUNTIME_DIR set. The XLL UDF harness remains unrun; no gate bypass or protected-path change was made.
