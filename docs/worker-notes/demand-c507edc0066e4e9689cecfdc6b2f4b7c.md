Task: fix gate (noqa forbidden) and C901 complexity of fresh_call in python/tests/test_replay.py.
Plan: remove noqa comments, split fresh_call into helpers, run gate.
Refactored fresh_call into _fn/_one/_fresh_grid/_fresh_slopes; ruff C901 clean. Next: run gate.
- 2026-12-07T05:34:31Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c507edc0066e4e9689cecfdc6b2f4b7c.md, python/tests/test_replay.py, tests/fn_docs.rs, tests/sverif.rs.
- 2026-12-07T05:35:31Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c507edc0066e4e9689cecfdc6b2f4b7c.md, python/tests/test_replay.py, tests/fn_docs.rs, tests/sverif.rs.
- 2026-12-07T05:36:31Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c507edc0066e4e9689cecfdc6b2f4b7c.md, python/tests/test_replay.py, tests/fn_docs.rs, tests/sverif.rs.
Gate GREEN after refactor; done.
