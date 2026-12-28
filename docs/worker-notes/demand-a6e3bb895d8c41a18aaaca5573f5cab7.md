# INTERP-SIMD-IS-FASTER-THAN-THE-LOOP-OR-IS-REMOVED

Resolve the CHANGELOG.md merge conflict, then fix the failing benchmarks_doc test (table header / three measurements). Keep SIMD bits equal to scalar; drop AVX2 paths that are not faster at 1000 elements. Do not run the whole gate.

- t0: reading AGENTS.md, PLAN.md, conflict, benchmarks doc test, and current SIMD kernels.
- t1: review fails because the table header says "AVX2" and the test requires "Batch, SIMD kernel (ns)". AVX2 paths are already off (`AVX2_KERNELS_WIN = false`). Next: keep both CHANGELOG lines, restore the header, add an after table from a real bench run.
- t2: CHANGELOG conflict resolved (both bullets). Header restored. CPU is Xeon E5-2650 v4 (Broadwell, AVX2). Next: run the doc test, then five bench runs for the after table.
- t3: `cargo test --test benchmarks_doc` passed (3 tests). Next: bit-equality tests, then five release bench runs for the after table.
- t4: `kernels_have_equal_bits` passed with and without `--features simd`. Bench run 1 done (release). The SIMD column is the scalar path (`AVX2_KERNELS_WIN` is false) but one run is noisy. Next: four more runs, then the median table.
- t5: five release runs done. Medians written as the after table. Both batch columns are the scalar kernel; gaps are noise. Next: re-run `benchmarks_doc`.
- t6: `benchmarks_doc` passed again (3 tests) after the after table. `check_user_text` ok. Full `tools/gate.sh` not run (session limit). Done.
- 2026-12-28T04:03:04Z launcher: no commit for 64 s; 96 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .gitignore, AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, csharp/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md.
- 2026-12-28T04:04:20Z launcher: no commit for 72 s; 172 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .gitignore, AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, csharp/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md.
- 2026-12-28T04:05:23Z launcher: no commit for 60 s; 235 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .gitignore, AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, csharp/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md.
- 2026-12-28T04:10:12Z launcher: no commit for 60 s; 524 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .gitignore, AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, csharp/README.md, docs/ada.md, docs/benchmarks.md, docs/c-api.md, docs/excel.md.
- 2026-12-28T04:11:45Z launcher: no commit for 60 s; 617 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .gitignore, AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, csharp/README.md, docs/ada.md, docs/benchmarks.md, docs/c-api.md, docs/excel.md.
