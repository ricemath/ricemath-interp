Implement lint standard v1 using the task packet as the scope.
Read the plan, provenance, existing lint configuration and gate before editing.
Preserve computed results, fixtures, public API and Cargo.lock.
Verify the checker mutations and run the project gate; record baseline totals and limitations.
Existing lint setup passes initial policy/clippy checks with 37 exceptions; adding regression mutations for commented reasons and item-level unsafe forbids before correcting the checker.
