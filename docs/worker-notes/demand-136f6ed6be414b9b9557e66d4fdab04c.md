Implement lint standard v1 using the task packet as the scope.
Read the plan, provenance, existing lint configuration and gate before editing.
Preserve computed results, fixtures, public API and Cargo.lock.
Verify the checker mutations and run the project gate; record baseline totals and limitations.
Existing lint setup passes initial policy/clippy checks with 37 exceptions; adding regression mutations for commented reasons and item-level unsafe forbids before correcting the checker.
Regression self-test failed as intended on a commented reason; checker now matches reason syntax outside comments and requires an inner unsafe forbid. Focused checks pass; rerunning the full gate. Baseline remains 37 exceptions.
Completed: tools/gate.sh ends GATE GREEN, including std/no_std tests, unchanged validation report, Ruff, checker mutation tests and thumbv7em build. C and JavaScript steps explicitly skip absent files. Baseline total: 37; Cargo.lock and fixtures unchanged.
