# INTERP-ROOT-RE-EXPORTS-AND-VALIDATION-REPORT

Plan: re-export public items of spline, periodic, pchip, akima, batch, bilinear and bicubic at the crate root (I14); drop the dead_code allow on all_finite; write examples/validation_report.rs that replays fixtures the same way the test files do and emits deterministic JSON; commit docs/validation-report.json; add a gate step that cmp's a fresh run against that file.

Why: the release needs root re-exports and a measured report the gate checks, without changing fixtures, tests/common, or the Petri net.

Next: read replay helpers and each test file's closures so the example matches them.
- 2026-12-01T05:13:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.
- 2026-12-01T05:14:42Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.
- 2026-12-01T05:15:42Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.
- 2026-12-01T05:16:42Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.
- 2026-12-01T05:17:42Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.
- 2026-12-01T05:18:42Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.
- 2026-12-01T05:19:42Z launcher: no commit for 60 s; 450 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.
- 2026-12-01T05:20:42Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md.

- Read replay closures in the eight test files. all_finite is used by the slope modules, so only the allow line goes. Writing re-exports, the example, and the gate step next.
- 2026-12-01T05:23:42Z launcher: no commit for 60 s; 690 s elapsed. Files changed so far: docs/validation-report.json, docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md, examples/validation_report.rs, src/error.rs, src/lib.rs, tools/gate.sh.
- 2026-12-01T05:24:42Z launcher: no commit for 60 s; 750 s elapsed. Files changed so far: docs/validation-report.json, docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md, examples/validation_report.rs, src/error.rs, src/lib.rs, tools/gate.sh.
- 2026-12-01T05:25:42Z launcher: no commit for 60 s; 810 s elapsed. Files changed so far: docs/validation-report.json, docs/worker-notes/demand-6ddeff0310714495a252bafb0c8ff5bc.md, examples/validation_report.rs, src/error.rs, src/lib.rs, tools/gate.sh.
