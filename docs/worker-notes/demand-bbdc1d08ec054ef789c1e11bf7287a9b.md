Port the Rust float, replay, and grid behavior into the four authorized Go files.
Write grid tests first and confirm they fail before implementing the functions.
Preserve fixture tolerances and verify that deliberately incorrect results fail replay.
Run the focused Go tests and the declared project gate; the launcher handles commits.

Progress: read grid semantics and fixture headers; the available index has no Rust symbols. Writing tests first, then shared replay helpers.
Progress: grid unit tests written before implementation; checking their expected missing-symbol failure. Replay will preserve Rust error encoding and scaling checks.
Progress: initial tests failed on undefined CheckGrid and CheckValues as required. Float wrappers, grid checks, binary search, and locate now implemented.
Progress: all four files written, with real linear fixture replay through grid helpers and a 1e-6 corruption check. Formatting revealed 490 lines; reducing duplication to meet the 400-line cap.
Progress: focused race tests and strict Go lint are running. Reviewing replay edge cases and reducing helper duplication without changing formulas.
Progress: focused race tests pass with 195 rows and 27 error rows per type; deliberate 1e-6 corruption is rejected. Corrected error wrapping and package-comment lint findings.
Progress: project gate is running through Rust and C checks. Reviewing final Go scope, replay reports, and mutation-test evidence before handoff.
Mutation evidence: changed successful CheckGrid to OutsideGridError; TestReplayGrid failed with failed rows. Restored the original implementation. The launcher owns commits; include this evidence in its commit message.
Progress: strict Go lint now passes. Mutation of CheckGrid caused the expected failed-rows report and was restored. Reducing duplication to satisfy the row size limit.
Progress: gate reached Go checks after Rust, C, and WebAssembly passed. Staticcheck cannot write its default cache; rerunning with caches under /tmp.
Progress: second gate passed Go lint and race tests and is completing cross builds. Final focused tests remain green; checking the 400-line bound.
Progress: all requested implementation and tests are complete. Final review checks only the four new Go files plus the mandatory worker notes are changed.
Progress: the four Go files now total 400 lines. Focused race tests, strict lint, and the gate passed; rerunning the gate after final size and formatting edits.
Progress: final diff check is clean. Exactly four new Go files (400 lines) and the required worker notes differ from the dependency head; final gate is completing.
Complete: final tools/gate.sh exited 0 with last line GATE GREEN. Focused race tests passed, strict lint reported zero issues, both deliberate corruptions were rejected, and CheckGrid was restored. No git writes or publishing performed.
