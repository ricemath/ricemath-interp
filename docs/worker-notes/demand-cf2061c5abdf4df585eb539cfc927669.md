Investigate the reported XLL include-cleaner failures against the merged base.
Read repository rules and gate configuration before changing the two affected C files.
Reproduce the missing direct size_t includes, apply the smallest fix, and run focused checks.
Run the project gate and record its outcome before handing the change back.
Both affected C files already include stddef.h; reproducing clang-tidy to identify why the direct include is not recognized with the Windows cross target.
The exact XLL clang-tidy command passes with LLVM 21 and the merged checkout already has both direct includes; the full declared gate is running to confirm whether any failure remains.
History confirms a prior fix moved stddef.h ahead of Windows headers in both files. Preserve that existing correction; the gate has passed prerequisite, fixture, spec, documentation, formatting, and Rust clippy checks so far.
Workspace tests are passing, including interpolation fixture replay and documentation examples; no new source change is warranted for the already-correct include order.
Default and no_std Rust tests, C smoke checks, and 14,059 WebAssembly parity calls passed; the full gate is now checking language bindings before Excel and XLL.
The gate stopped at Go staticcheck because its default cache is read-only in this environment. Rerun the unchanged gate with XDG, staticcheck, and golangci-lint caches redirected into ignored target/ directories.
- 2026-12-05T18:26:23Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-cf2061c5abdf4df585eb539cfc927669.md.
The gate rerun again passed Rust, C, and WebAssembly checks and reached Go lint with writable local caches; waiting for the remaining binding checks.
Go lint and race tests passed with redirected caches; Go cross builds are running, with Excel and XLL checks still pending in the same gate invocation.
Go cross builds, all 151 Perl tests, and MATLAB/Octave checks passed. The gate has reached Excel metadata and TypeScript checks.
All 14 Excel tests and the add-in build passed; XLL cross compilation passed and the gate is checking the originally reported C files with clang-tidy and cppcheck.
XLL clang-tidy and cppcheck passed in the full gate. Wine was blocked by its read-only /run/user runtime directory; retry the harness and gate with a private writable XDG_RUNTIME_DIR under target/.
Final: preserve the existing stddef.h-first correction in both C files; no source or fixture edits were needed. Every gate stage through XLL clang-tidy/cppcheck passed, including all 14 Excel tests and the add-in build. The remaining Wine UDF harness cannot start because wineserver requires a read-only /run/user/1000/wine directory even with a writable XDG_RUNTIME_DIR; the full gate therefore could not print GATE GREEN in this sandbox.
