# Worker notes: INTERP-REFACTORY-11-REPLAY

Plan: compile excel-xll/tests/replay.c with the v1 gcc flags from tools/gate.sh, fix each warning
(implicit declarations, builtin mismatch, unused functions, errors) without changing arithmetic,
then lower tools/lint/baseline.txt if it lists this file. Keep gate green.

- start: reading tools/gate.sh flags and replay.c
- 2026-12-07T10:49:19Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-dd6b126adcc7475194436fcb1b6e05ba.md, excel-xll/tests/replay.c.
- 2026-12-07T10:50:19Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-dd6b126adcc7475194436fcb1b6e05ba.md, excel-xll/tests/replay.c.
- Cause of all 61 findings: replay.c is a text unit included by harness.c, so compiled alone it had no headers,
  no check/LOAD/Checker/Interval, and unused statics. Fix: own includes, an #ifndef LOAD fallback block, and
  __attribute__((unused)) on the shared statics only in standalone mode. No arithmetic changed.
- Native gcc cannot compile it (xll_abi.h needs windows.h and _WIN64; C11 _Static_assert), so checked with
  x86_64-w64-mingw32-gcc and the gate's XLL v1 flags (-std=c11 ... -fanalyzer): no warning. harness.c is also clean.
- tools/lint/baseline.txt has no entry for replay.c, so nothing to lower. tools/gate.sh: GATE GREEN, XLL replay 0 differences.
- done.
