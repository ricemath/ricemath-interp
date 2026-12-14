I will inspect the plan and scalar APIs, then choose arithmetic batch candidates.
I will first add tests that compare lane bits and errors and check length atomicity.
I will implement scalar chunk kernels, add specifications and required user documentation.
I will run focused tests and the declared gate, and record any limits here.
Source review found no eligible public fixed-arithmetic lane function: evaluators search, slope builders use variable whole-grid work, and local Hermite is private. Wrote the task-authorized candidate report; next run existing batch tests and the full gate.
Existing tests/batch.rs passed all 8 tests in 0.33 seconds. The full offline project gate is running; this documentation-only outcome adds no public items or fixtures.
Gate passed specification and page checks, formatting, Clippy and language lints; workspace tests are compiling. Clarified the report's numeric support methods; no timing claims or API changes are made.
