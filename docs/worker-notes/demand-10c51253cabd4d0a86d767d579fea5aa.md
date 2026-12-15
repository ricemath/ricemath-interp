I will port the bicubic API into the existing Ada generic library.
I will first inspect the Rust definition and current Ada test harness, then add failing tests.
I will replay the fixtures in both precisions and port the Rust behavior checks.
I will keep changes under ada/ apart from this required work record, and run the project gate.
The existing spline and cubic packages provide the numerical kernels; bicubic needs the local Hermite kernel without extra intermediate result checks. I will expose that kernel inside Ada and add generic bicubic replay and property tests first.
- 2026-12-15T06:58:17Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-10c51253cabd4d0a86d767d579fea5aa.md.
Added the bicubic fixture replay and Rust property ports before implementation, including displaced buffer bounds and input/error precedence checks. The first focused build is running against the absent bicubic package.
The initial tests failed because the bicubic package did not exist. Implemented tensor slopes and evaluation using the Ada spline solver and the shared Hermite kernel; corrected Ada generic aggregate qualification during the first compile.
The implementation builds with warnings as errors. Split the solver and evaluation checks into short helpers, preserving Rust operation order; running the AUnit executable now before the full gate.
AUnit passed all existing checks and the new 140-row bicubic replay in each precision, including all 17 error rows per type. The full gate is running; bicubic checks now have explicit AUnit test names for each precision.
The full gate has passed prerequisite, provenance/spec/documentation checks, Rust clippy, and aarch64 SIMD batch tests so far. Bicubic implementation and tests are complete; waiting for the remaining integration checks.
Formatting checks pass. The gate has also passed C, JavaScript, Python and shell lint and is building the Rust test suite. Rebuilding the Ada runner after giving bicubic its two explicit AUnit entries.
The full gate stopped at the existing Rust tracked-text audit: it scanned only eight tracked files and requires more than 100. Numerical tests passed before that point. I will check the checkout metadata constraint and run the remaining Ada checks directly if the audit cannot run here.
The final named AUnit run passed all 13 tests in 0.33 seconds, including bicubic in both precisions. The checkout itself has many tracked files, so I am checking whether cached Rust compilation embedded a different manifest directory before declaring the gate blocked.
Found the audit cause: the launcher Git shim returns only eight paths for ls-files -z; system Git returns all 388. The failed audit passes with system Git. Re-running the unmodified gate with system Git selected in PATH; no repository workaround is needed.
System Git fixes the repository audit without any source change. Ada builds, formatting and the explicit bicubic AUnit tests pass; the direct SPARK proof and the corrected full gate are still running.
The first PATH adjustment selected the older system Node, so the gate correctly rejected its missing TypeScript support. Restarted with the existing Node and system Git; source files remain unchanged.
The corrected gate passed all 71 prerequisite checks and the early lint and aarch64 stages again. The source is complete and the AUnit run is below one second; remaining work is final gate verification.
The corrected gate passed Rust workspace tests, no_std tests, documentation, embedded-target build and C integration. It is now building WebAssembly and checking the language bindings. No implementation changes were required.
WebAssembly replay passed 30,412 calls with equal bits; Python wheel tests also passed. The gate is compiling the pyo3 checks. Direct Ada proof remains active without new diagnostics.
The gate reached Go lint, then staticcheck failed because its default cache directory is read-only. Ada proof completed with exit 0 and existing proof-timeout diagnostics in the shared error-text unit. Re-running with a writable XDG cache under target/ and the corrected tool PATH.
