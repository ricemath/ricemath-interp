Run note: bloat finding (3914 lines) checked.
This row's own diff against b70d00cc (INTERP-VALUES-WITH-UNCERTAINTY-RS head) is 2597 added lines, under the 3000 limit.
The other ~1300 lines (src/uncertain.rs, tests/uncertain.rs, spec/*.yaml, tools/oracle) come from that dependency, which is not merged to origin/main yet.
No safe cut exists in this row's code (capi, java, python); cutting would drop required bindings.
Remaining: csharp, perl, matlab, r, fortran, cobol, excel-xll bindings need about 400+ lines more; they do not fit the budget until the dependency merges and the base moves.
