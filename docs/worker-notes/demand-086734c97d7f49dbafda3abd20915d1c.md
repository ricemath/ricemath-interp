# Worker notes: demand-086734c97d7f49dbafda3abd20915d1c

Task: INTERP-REFACTORY-24-TEST-BIBLIOGRAPHY-BIBLIOGRAPHY-GRIDS
Goal: Clear 102 lint standard v1 findings across 7 files (6 Python files + go/uncertain.go), update tools/lint/ruff-baseline.toml, and keep behaviour and public API unchanged.
Plan: Inspect ruff findings on the 6 Python files and line 265-268 of go/uncertain.go, fix each finding cleanly without changing public signatures or arithmetic, remove cleared entries from tools/lint/ruff-baseline.toml, and run focused checks (ruff, check_lints.py, python tests, bibliography tests, check_c_exports.py, go vet/gofmt/golangci-lint/go test).
- 2026-12-26T01:21:47Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-086734c97d7f49dbafda3abd20915d1c.md.
- Edited go/uncertain.go (shadowed err), python/tests/test_threads_four.py (S603), tools/check_c_exports.py (S603), python/pyrmathinterp/_grids.py and _splines.py (PLR0913/PLR0917 via inspect.Signature). Next: edit tests/bibliography/test_bibliography.py, tools/bibliography.py, and tools/lint/ruff-baseline.toml.
- Edited tests/bibliography/test_bibliography.py, tools/bibliography.py, and tools/lint/ruff-baseline.toml; fixed 101-char line in _splines.py.
- Verified: ruff check clean (0 errors on all 6 Python files), check_lints.py --self-test passed, test_bibliography.py (13 tests) passed, bibliography.py --check passed, test_check_c_exports.py (7 tests) passed, Go gofmt/vet/golangci-lint/test passed.
- Next: commit progress, build ricemath-interp-capi, and run python tests (test_grids, test_splines, test_threads_four) and check_c_exports.py on the real static library.
