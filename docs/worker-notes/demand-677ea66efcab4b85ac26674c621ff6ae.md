Implement the first-steps notebook from the existing guide examples.
Add deterministic standard-library generation, output validation, and regression tests.
Run the changed gate steps only; the full gate is reserved for the factory.
Read the guide inputs and Python API; CodeGraph has no indexed source symbols.
- 2026-12-29T17:04:38Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-677ea66efcab4b85ac26674c621ff6ae.md, tests/notebook.mjs.
Added failing Node acceptance tests, then notebook source, generator and checker.
Initial execution caught the grid point tuple signature; corrected it and integrated the notebook gate step.
All three acceptance tests passed; added edge cases for optional plotting, expression capture, tolerance and malformed outputs.
Seven notebook tests pass, including numeric tolerance, output capture and both plotting branches. Page checks, Ruff and shell syntax pass.
README tests: four pass; two also fail with the base README (stale section list and public-function count). No unrelated change made.
Final: notebook generation/replay and all seven Node tests pass; ten guide values checked. Ruff, user pages, user text, shell syntax and diff checks pass.
The two README test failures reproduce with the base README. The Colab link was not opened. Full gate deferred to the factory as instructed; implementation is complete.
