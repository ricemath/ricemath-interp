Implement the exact-number checker and in-memory self-tests from the work packet.
Read repository rules first; keep library sources and lint settings unchanged.
Build the scope from tracked hand-written Rust files and document exclusions.
Run focused self-tests, scope validation and Ruff; leave the full gate to the factory.
- 2026-12-31T21:59:36Z launcher: no commit for 60 s; 156 s elapsed. Files changed so far: docs/worker-notes/demand-f106a1d610d849a8bf4b9d834a5effbe.md, tools/check_exact_numbers.py.
The initial rejection self-test failed on the stub as required; implemented lexical masking, exact rational checks, marks and in-memory cases next.
Self-tests pass after implementation; Ruff identified style changes, now fixed. Checking all tracked hand-written Rust files to establish the unchanged-source scope.
Scope is exactly 23 passing files; scattered.rs:493 and uncertain.rs:816 each have one refused literal and remain unchanged. Added the three-line gate step, two AGENTS lines, documentation and changelog; focused checker, self-test, Ruff and gate-step execution pass.
CLI integration in an isolated temporary tree confirmed exit 1 and exact file/line/literal diagnostics for a rounded fraction, exit 0 for 1.0 / 3.0, and rejection of a missing scope path. Original library files were not edited.
Final lexer review added exponent-separator cases and integer-suffix coverage; all self-tests and scope checks pass, and Ruff check/format are clean. Next verify the final base diff and required file contents.
Final audit verified exactly six authorized task files plus these required notes, the exact two-line AGENTS append, the exact three-line gate step, 23 sorted tracked scope files, and one refused literal in each documented exclusion. All focused checks pass; full tools/gate.sh is intentionally deferred to factory merge tests as instructed. Implementation complete.
An audit assertion compared against shortened git-show output; reran with base diff counts and exact appended lines instead. The complete final audit now passes, including all paths, scope counts, exclusions and gate contents. Finished with focused checks green; full gate remains for the factory.
- 2026-12-31T22:04:16Z launcher: no commit for 63 s; 437 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/exact-numbers.md, docs/expansion/exact-numbers-rs.md, docs/worker-notes/demand-f106a1d610d849a8bf4b9d834a5effbe.md, tools/check_exact_numbers.py, tools/exact_scope.txt, tools/gate.d/15-exact-numbers.sh.
