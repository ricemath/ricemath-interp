Address the reported lint checker S603 finding and function-count budget.
Read the repository plan and provenance before changing implementation.
Preserve lint standard behavior and verify focused checks plus the project gate.
Reproduced S603; consolidated policy helpers and retained mutation coverage. Fixed Ruff invocation now uses fixed arguments and a resolved executable; finishing complexity cleanup before the gate.
Checker now has eight functions and no Ruff exceptions; raw Ruff, mutation self-tests, and the Rust lint-standard integration test pass. Running the full gate next.
Finished: tools/gate.sh ended GATE GREEN, all five lint stages appeared, fixture replays and validation report passed, and Cargo.lock plus fixture TSVs are unchanged. Checker has eight functions; the Rust baseline total is 37 and checker Ruff exceptions are zero.
