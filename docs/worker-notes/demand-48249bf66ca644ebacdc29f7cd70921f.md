Plan: fix redundant-cast tidy errors in matlab/src/mex_misc.h and mex_core.c (double build); then check ruff baseline.
Fixed redundant casts via SP_NUM/SP_D macros; clang-tidy on mex_core.c clean. Done.
