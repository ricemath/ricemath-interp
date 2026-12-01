Implement the bicubic tensor spline within the assigned module, test, and spec paths.
Read the plan and contracts, then write replay and property tests before implementation.
Follow the oracle operation order and reuse the existing not-a-knot spline solver.
Run focused tests and the full gate, preserving fixtures and shared code.
Read the plan, contracts, oracle functions, and replay helpers; new tests fail as required because both bicubic functions are missing. Implementing the documented tensor calculation next.
Implemented both functions and marked both specs implemented; all six focused tests pass, including 140 rows and 17 errors per float type. Running the full gate next.
Full gate passed with GATE GREEN: fixture integrity, specs, formatting, clippy, default/no_std host tests, doctests, and docs. Microcontroller build was skipped because its target is not installed. Work complete; no fixture tolerance exceptions.
