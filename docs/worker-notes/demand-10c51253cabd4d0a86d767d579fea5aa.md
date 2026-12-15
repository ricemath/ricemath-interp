I will port the bicubic API into the existing Ada generic library.
I will first inspect the Rust definition and current Ada test harness, then add failing tests.
I will replay the fixtures in both precisions and port the Rust behavior checks.
I will keep changes under ada/ apart from this required work record, and run the project gate.
The existing spline and cubic packages provide the numerical kernels; bicubic needs the local Hermite kernel without extra intermediate result checks. I will expose that kernel inside Ada and add generic bicubic replay and property tests first.
