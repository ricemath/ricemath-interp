# Worker notes: INTERP-RATIONAL-EXAMPLE-IS-IN-ORDER-ON-FOUR-PAGES

- Plan: fix the floater_hormann example block on java, python, fortran, r README pages so the order is plain words, call table, end-piece sentence, **Example:**, code, one text block with output, then the error sentence as plain text.
- Plan: teach tools/check_pages.py two faults (number line before code fence; text block with "The tests are in") and add self-test pages for each.
- Plan: run only the page check and the focused tests; do not run the full gate (too slow for this session).
- Found: the four pages and the fence checks were already on HEAD (commit b6f35cb1). Base 0bca0a33 has the bad order.
- Fixed: tools/check_pages.py line 206 was 102 chars (ruff E501, the gate lint failure); wrapped it.
- Ran: check_pages.py --self-test ok; check_pages.py on the tree says "pages ok"; ruff on check_pages.py clean; cargo test --test doc_examples 14 passed.
- Last: commit the one-line wrap plus this note; full gate not run in this session.
