KEY_TAIL: SVERIF-FIX-R3-1-ITEM-DOC-CITATIONS
TITLE: State the citation in each public item doc
SIZE: m
DEPENDS_ON: none
TEXT:
F2, D6.2: the spec files hold citation entries (read: none, locator missing), but the public item docs in src/ hold no citation. No ignored tests to turn on. Add to each public item doc (14 scope items, 5 helpers, each public method) a citation section that repeats its spec entry: source, locator and read state. Do not read a forbidden source and do not invent a locator; an unread source says so. Change documentation comments only, no code line.
Files it may change: src/ documentation comments, tests/fn_docs.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every public item and method in src/, when tests/fn_docs.rs reads its doc, then the doc has a citation section with a source, a locator and a read state.
2. Given each public item doc, when tests/fn_docs.rs compares its citation with the citation entry of its spec in spec/, then source, locator and read state are equal.
3. Given a doc with no citation section or an unread source with a locator other than missing, when the checker in tests/fn_docs.rs runs on that text, then it reports the item.
KEY_TAIL: SVERIF-FIX-R3-2-BINDING-NULL-LENGTH-PROBES
TITLE: Probe null and length status in Go cgo, Python and wasm
SIZE: m
DEPENDS_ON: none
TEXT:
F3, D5.16: C has null pointer and length probes (capi/tests/mutants_1_error_status.rs). Go cgo, Python and wasm have no test that passes an absent buffer, a zero length or a mismatched length and checks the status. No ignored tests to turn on. Where a binding cannot express an input (for example a single length in the C ABI), the test states that in a comment. Record a crash as a finding; do not fix binding code in this row.
Files it may change: go/cgo/*_test.go, python/tests/, wasm/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an empty grid and an empty output, when go/cgo/interpcgo_test.go calls each slope and evaluation function, then a status error with the C kind name is returned and no panic occurs.
2. Given empty and mismatched length inputs and None where the API takes a buffer, when python/tests/test_replay.py calls the functions, then the documented exception with the C kind name is raised.
3. Given empty, mismatched length and missing array arguments, when wasm/tests/replay.mjs calls the exports, then an InterpError with the C kind name is thrown and the module stays usable.
KEY_TAIL: SVERIF-FIX-R3-3-README-BRANCH-NAME
TITLE: Remove the branch name from tracked text
SIZE: m
DEPENDS_ON: none
TEXT:
F3, D6.11: tests/sverif.rs::audit::tracked_text_names_no_machine_branch_or_home_path records one exception: README.md holds the factory-written cycle status block, which names the development cycle branch. No ignored tests to turn on. The block is written by the factory; if the row cannot change what the factory writes, it stops and asks the owner. Do not weaken the audit.
Files it may change: README.md, tests/sverif.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the tracked files, when the audit in tests/sverif.rs runs, then it reports no branch name, no machine name and no absolute home path, with no exception for README.md.
2. Given docs/sverif/report.md, when the D6.11 row is read, then it says yes with no recorded exception.
