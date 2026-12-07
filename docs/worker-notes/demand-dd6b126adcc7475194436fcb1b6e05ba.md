# Worker notes: INTERP-REFACTORY-11-REPLAY

Plan: compile excel-xll/tests/replay.c with the v1 gcc flags from tools/gate.sh, fix each warning
(implicit declarations, builtin mismatch, unused functions, errors) without changing arithmetic,
then lower tools/lint/baseline.txt if it lists this file. Keep gate green.

- start: reading tools/gate.sh flags and replay.c
