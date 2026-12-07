# demand-1b0cbd68db804c51a33e8747eb2cc3ec
Fix review finding: gate fails at check_lints because python/pyo3/Cargo.toml has local lint tables.
Plan: read tests/lint_standard.rs check_lints, adjust python/pyo3/Cargo.toml so it passes, run gate.
- moved lint tables to [workspace.lints.*] + [lints] workspace=true; running gate next
