Start: read AGENTS.md, inspect excel-xll/ structure, add missing functions per existing pattern.
Read xll.c/harness/replay; design: add a generic ABI path (arrays + scalars) per function.
turn ~14: designing generic Q-args dispatcher in excel-xll/src/xll_more.h
- 2026-12-25T19:27:13Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-1a89cf5fa8d74e6bb7015abcc9b4a798.md.
wrote xll_more.h (50 ops); next: udf_list entries, xll.c includes/types, harness, coverage test, docs
harness: more_udfs added; next build+run under wine, coverage test, docs
docs table + invoke_curve added; running wine harness; then coverage test, CHANGELOG, functions.md
harness green under wine (67 regs, 0 failures). Now coverage test, CHANGELOG, functions.md
final: all done, harness green under wine, coverage test passes
