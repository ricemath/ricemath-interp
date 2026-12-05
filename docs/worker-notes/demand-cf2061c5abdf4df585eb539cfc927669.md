Investigate the reported XLL include-cleaner failures against the merged base.
Read repository rules and gate configuration before changing the two affected C files.
Reproduce the missing direct size_t includes, apply the smallest fix, and run focused checks.
Run the project gate and record its outcome before handing the change back.
Both affected C files already include stddef.h; reproducing clang-tidy to identify why the direct include is not recognized with the Windows cross target.
