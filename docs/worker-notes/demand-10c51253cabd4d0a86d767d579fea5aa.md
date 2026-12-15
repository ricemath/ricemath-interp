I will port the bicubic API into the existing Ada generic library.
I will first inspect the Rust definition and current Ada test harness, then add failing tests.
I will replay the fixtures in both precisions and port the Rust behavior checks.
I will keep changes under ada/ apart from this required work record, and run the project gate.
The existing spline and cubic packages provide the numerical kernels; bicubic needs the local Hermite kernel without extra intermediate result checks. I will expose that kernel inside Ada and add generic bicubic replay and property tests first.
- 2026-12-15T06:58:17Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-10c51253cabd4d0a86d767d579fea5aa.md.
Added the bicubic fixture replay and Rust property ports before implementation, including displaced buffer bounds and input/error precedence checks. The first focused build is running against the absent bicubic package.
The initial tests failed because the bicubic package did not exist. Implemented tensor slopes and evaluation using the Ada spline solver and the shared Hermite kernel; corrected Ada generic aggregate qualification during the first compile.
The implementation builds with warnings as errors. Split the solver and evaluation checks into short helpers, preserving Rust operation order; running the AUnit executable now before the full gate.
