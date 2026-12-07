# Worker notes: INTERP-MUTANTS-4-FLOAT-GRID-CUBIC
Plan: read src/float.rs narrow_f64, src/grid.rs find_interval, src/cubic.rs part; write tests in
tests/mutants_4_float_grid.rs (or cfg(test) modules for private fns) that kill the 11 missed mutants;
document equivalents and TIMEOUT loop analysis in docs/mutants/4-float-grid.md; run cargo mutants and gate.
- started: reading code
- wrote tests/mutants_4_float_grid.rs (NaN payload, 2^-150 boundary, grid edges); running tests
- manual mutation: float 149,153 killed; 157 survives full suite (equivalent); doc written; running gate
