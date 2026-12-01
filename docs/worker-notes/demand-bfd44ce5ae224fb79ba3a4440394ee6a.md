Implement C slope entry points in capi/src/lib.rs only, plus this required work record.
Read boundary helpers and core signatures; add failing tests before implementation.
Preserve caller-owned buffers and thread-local error handling; verify both float widths.
Run focused C API tests and the declared gate; leave git writes to the launcher.
Read the C ABI and core slope contracts. CodeGraph index is empty; direct reads supply the missing source.
Added tests first; focused build failed on missing slope exports and RmInterpEnd as expected. Implemented wrappers using the existing guarded runner.
Both float-width slope tests and all six C API tests pass. Formatting is applied; the full gate is running.
Full tools/gate.sh exited 0 and ended GATE GREEN, including clippy, workspace tests, no_std tests, docs and the microcontroller build.
Final review: all five slope APIs support f64/f32, all four spline end kinds pass bit comparisons, and null/error/layout checks pass. Work is complete; launcher handles commits.
