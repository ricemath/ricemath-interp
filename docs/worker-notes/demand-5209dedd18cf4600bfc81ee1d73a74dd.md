Implement the PCHIP slope row using the repository formulas and approved oracle.
Write replay and property tests first and confirm failure against the stub.
Keep implementation changes in the assigned module, test, and spec files.
Run focused tests and the project gate; record results here for the launcher.
Read the spec, shared API, replay helpers and approved PCHIP oracle; wrote replay and property tests using generated fixture inputs directly. Focused tests fail as required because pchip_slopes is absent; implement the formulas next.
Implemented the specified harmonic mean and limited three-point end formulas without allocation; all 12 focused tests pass in 0.07 seconds, including exact replay counts for both types. Running the complete gate next.
The first gate run found import ordering from standalone rustfmt's default edition; formatted the assigned Rust files with the project edition and rerun the gate. Fixtures and spec checks already pass.
Completed: the full gate exits 0 with GATE GREEN; default and no_std host tests, clippy, docs, fixture integrity and spec checks pass. The microcontroller target check is skipped because the target is not installed. Final review confirms only the assigned module, test, spec and required worker notes changed; no fixture tolerance exceptions.
