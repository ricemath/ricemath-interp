Investigate the reported XLL include-cleaner failures against the merged base.
Read repository rules and gate configuration before changing the two affected C files.
Reproduce the missing direct size_t includes, apply the smallest fix, and run focused checks.
Run the project gate and record its outcome before handing the change back.
Both affected C files already include stddef.h; reproducing clang-tidy to identify why the direct include is not recognized with the Windows cross target.
The exact XLL clang-tidy command passes with LLVM 21 and the merged checkout already has both direct includes; the full declared gate is running to confirm whether any failure remains.
History confirms a prior fix moved stddef.h ahead of Windows headers in both files. Preserve that existing correction; the gate has passed prerequisite, fixture, spec, documentation, formatting, and Rust clippy checks so far.
Workspace tests are passing, including interpolation fixture replay and documentation examples; no new source change is warranted for the already-correct include order.
