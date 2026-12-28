# Worker notes: INTERP-RATIONAL-EXAMPLE-IS-IN-ORDER-ON-FOUR-PAGES

- Plan: reorder the floater_hormann part on java, python, fortran, r README pages (code, then one text output block, then the error sentence as plain text).
- Add a page-check rule in tools/check_pages.py for a number line before a code opening line and for "The tests are in" inside a text block, with a self-test.
- Run only the focused checks for the changed files; the whole gate is not run in this session.
- Done: four pages reordered; check_pages.py fence_faults + KNOWN_FAULT_PAGES=docs/perl.md added with self-test.
- Ran: check_pages.py --self-test -> self-test ok; check_pages.py on work tree -> pages ok (perl.md still faulty, so the list entry is valid).
- tests/doc_examples.rs does not cover these pages; no Rust test run here (examples unchanged).
- Last line: committing now; about 5 minutes were not tight.
