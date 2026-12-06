KEY_TAIL: SVERIF-FIX-1-CUBIC-RANGE
TITLE: Preserve cubic values over wide finite intervals
SIZE: m
DEPENDS_ON: none
TEXT:
F1: enable tests/sverif.rs::wide_cubic_interval after repairing finite extreme-scale evaluation. May change src/cubic.rs, tests/sverif.rs, tests/cubic.rs, spec/piecewise_cubic.yaml; keep fixtures and oracle unchanged. Use general caller-type arithmetic and preserve error names.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the wide interval regression, when evaluated, then 0.5 is returned and wide_cubic_interval is enabled in tests/sverif.rs.
2. Given ordinary and extreme intervals in both precisions, when cubic values and derivatives run, then independent formula/error checks pass in tests/cubic.rs within one minute.
KEY_TAIL: SVERIF-FIX-2-DOC-CONTENT
TITLE: State numerical policy and interpolation scope precisely
SIZE: m
DEPENDS_ON: none
TEXT:
F2: no ignored tests to enable. May change public documentation in src/, spec/, PLAN.md and tests/fn_docs.rs. State D45 caller-type policy, units/ranges/citations, periodic continuation, bicubic comparison and classify uncovered upstream families without adding functions.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given public functions, when docs are checked, then D45 policy and units/range/source content are verified in tests/fn_docs.rs.
2. Given upstream inventory and periodic/bicubic behavior, when documentation is checked, then scope and outside-rule distinctions are explicit in tests/fn_docs.rs.
KEY_TAIL: SVERIF-FIX-3-VERIFICATION-GAPS
TITLE: Complete independent edge and binding verification
SIZE: m
DEPENDS_ON: none
TEXT:
F3: no ignored tests to enable. May change tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/, capi/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, wasm/tests/, matlab/tests/test_pkg.m, docs/sverif/. Diagnose the local-TMPDIR packaging conflict recorded under D7.11. Limits: tests only. Complete the exact SKIPPED probes recorded in report.md without widening tolerances; split remaining work at a useful boundary if writing exceeds 40 minutes.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given skipped edge/property matrices, when independent probes run, then every completed check records observable evidence in tests/sverif.rs and report.md, each test under one minute.
2. Given fresh vectors, when each present binding replays them, then status/error fields and numerical agreement are checked in the binding test files, with independent Go tolerances where equal bits are not promised.
