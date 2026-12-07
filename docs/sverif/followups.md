KEY_TAIL: SVERIF-FIX-R2-1-DOC-CITATIONS
TITLE: Complete public item citation evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F2, D6.2: public function docs still lack per-item source/locator evidence. No ignored tests to turn on; strengthen the existing content test rather than relying on spec-key presence. Respect read:none and missing locators; do not invent citations.
Files it may change: src/ documentation, spec/, tests/fn_docs.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every public scope item and method, when documentation is checked in tests/fn_docs.rs, then units, range, errors and source/locator evidence are present for each item, with unread sources explicitly identified.
2. Given a function doc with missing citation content, when the content checker runs in tests/fn_docs.rs, then it rejects that omission even when the associated spec has a citations key.
KEY_TAIL: SVERIF-FIX-R2-2-CORE-EDGE-MATRIX
TITLE: Complete fresh core edge and error field probes
SIZE: m
DEPENDS_ON: none
TEXT:
F3, D3.1-D3.10, D3.15-D3.21, D3.23: extend the partial matrix to constructors, all end conditions, two-dimensional queries and both precisions. No ignored tests to turn on. Keep each new test under 5 seconds and the suite under one minute; record implementation defects without repairing them here.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given malformed grids, values, slopes, end values, work/output buffers and queries, when the full matrix runs in tests/sverif.rs, then variant, field, index and count/length details and precedence match the input rules in both precisions, including one-ulp periodic mismatch and both 2-D coordinates.
2. Given fresh sign-pattern, extreme and subnormal cases, when tests/sverif.rs evaluates all applicable functions, then independent formulas or the required OutOfRange are observed, including f32/f64 range differences and both PCHIP endpoint limits.
3. Given more than 100000 knots, when each slope family runs in tests/sverif.rs, then it completes without panic or stack overflow within the runtime limit.
KEY_TAIL: SVERIF-FIX-R2-3-CORE-ORACLE-PROPERTIES
TITLE: Complete independent slope and surface properties
SIZE: m
DEPENDS_ON: none
TEXT:
F3, D2.13, D2.16, D4.3, D4.10, D4.13, D4.14, D4.16: direct node-slope S comparison, small-grid probes, route-S derivative quadrature, recomputed reflected slopes, central gradients and transpose checks remain absent; C2 neighbors are not uniformly one representable step. No ignored tests to turn on. Generate reference values; never type fixture digits.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh two-/three-point grids and tensor grids, when generated O/S references are replayed by tests/sverif.rs, then each applicable slope family and every zx/zy/zxy node component agrees within the generated tolerance; periodic requires at least three points.
2. Given fresh piece bounds and surface points, when tests/sverif.rs replays route-S derivative quadrature and high-precision central gradients, then value differences and returned partial derivatives agree with those independent references.
3. Given reflected inputs and transposed surfaces, when tests/sverif.rs recomputes slopes and evaluates both forms, then reflected slopes change sign and swapping axes preserves values and swaps gradients in both precisions.
4. Given interior knots for all four spline end conditions, when tests/sverif.rs queries the immediately adjacent representable points, then d1 and d2 agree within the oracle tolerance.
KEY_TAIL: SVERIF-FIX-R2-4-C-WASM-TRACES
TITLE: Complete fresh C and wasm binding traces
SIZE: m
DEPENDS_ON: none
TEXT:
F3, D5.13-D5.16: add fresh-vector replay and exhaustive status/kind checks to C and wasm; wasm still excludes two helpers from its coverage assertion. No ignored tests to turn on. Retain ordinary fixture replay and equal-bit checks where promised.
Files it may change: capi/tests/, wasm/tests/, wasm/examples/fixture_results.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the generated fresh vectors, when capi/tests/replay.rs and wasm/tests/replay.mjs replay each present API in both precisions, then numerical results and all applicable error fields agree with core/native traces and independent references.
2. Given every status and error kind plus all 17 function names, when wasm/tests/replay.mjs runs, then names are checked and coverage includes check_grid and check_values rather than slicing them away.
KEY_TAIL: SVERIF-FIX-R2-5-GO-PYTHON-TRACES
TITLE: Complete fresh Go cgo and Python replay
SIZE: m
DEPENDS_ON: none
TEXT:
F3, D5.13-D5.16: ordinary fixture replay, including cgo TestAgreement over all eight tables, does not establish a complete fresh trace. No ignored tests to turn on. Use the existing generated inputs, independent Go tolerances and equal bits for C-backed bindings where promised.
Files it may change: go/*_test.go, go/cgo/*_test.go, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all generated fresh cases, when go/replay_test.go and go/cgo/interpcgo_test.go replay every present API in both precisions, then pure Go agrees within the declared tolerance and cgo agrees with C bits and error details.
2. Given the same fresh cases and error variants, when python/tests/test_replay.py runs, then every present API agrees with C result bits and the complete applicable error record.
KEY_TAIL: SVERIF-FIX-R2-6-VALIDATION-AUDIT
TITLE: Finish reproducibility provenance and mutation audit
SIZE: m
DEPENDS_ON: none
TEXT:
F3, D6.11, D7.3, D7.6, D7.9, D7.11: the path scan is partial, regenerated data match but provenance headers differ, and exhaustive property/error-field and per-slope hand-mutation evidence remains missing. No ignored tests to turn on. Do not change protected fixtures or loosen tolerances. Record the exact provenance environment needed for literal reproduction; keep changes to validation tests/documentation. D7.11 also needs an execution environment with a writable Wine server runtime before the final gate can pass; do not bypass that check or change the gate.
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given tracked code, docs and comments, when the audit in tests/sverif.rs runs, then forbidden machine/branch/path names are detected without reading logs or external files; the report states the audit boundaries.
2. Given isolated regeneration under the recorded fixture environment, when the eight tables are compared, then the report records literal equality or the exact remaining provenance mismatch without changing canonical fixtures.
3. Given each spec's property and error obligations, when its tests are audited and one constant per slope family is mutated in an isolated scratch copy, then the report maps each obligation to a test and records a failing fixture test for each mutation, with every new test under 5 seconds.
