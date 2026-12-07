Task: fix gate (noqa forbidden) and C901 complexity of fresh_call in python/tests/test_replay.py.
Plan: remove noqa comments, split fresh_call into helpers, run gate.
Refactored fresh_call into _fn/_one/_fresh_grid/_fresh_slopes; ruff C901 clean. Next: run gate.
