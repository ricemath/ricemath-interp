# Worker notes: INTERP-REFACTORY-11-REPLAY

Plan: compile excel-xll/tests/replay.c with the v1 gcc flags from tools/gate.sh, fix each warning
(implicit declarations, builtin mismatch, unused functions, errors) without changing arithmetic,
then lower tools/lint/baseline.txt if it lists this file. Keep gate green.

- start: reading tools/gate.sh flags and replay.c
- 2026-12-07T10:49:19Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-dd6b126adcc7475194436fcb1b6e05ba.md, excel-xll/tests/replay.c.
- 2026-12-07T10:50:19Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-dd6b126adcc7475194436fcb1b6e05ba.md, excel-xll/tests/replay.c.
