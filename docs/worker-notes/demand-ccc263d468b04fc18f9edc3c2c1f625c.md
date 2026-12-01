# Worker notes: INTERP-WASM-5-DOCUMENT-EXAMPLE-AND-README

- Plan: add wasm/js/example.mjs, complete docs/wasm.md, one gate step, README/CHANGELOG/PLAN lines.
- Why: users need one document; the gate compares the example output with it so it stays current.
- Read the sources (wasm.md, interp.js, gate.sh, README, CHANGELOG, PLAN, AGENTS). Next: example.mjs and gate step.
- Wrote example, gate step, docs, README/CHANGELOG/PLAN. Direct `node` call needed approval; not retried, output taken from the gate run.
- Changed-number try: the example step failed on the diff; value restored; full gate then printed GATE GREEN (about 4 s, warm cache). Done.
