# Worker notes: INTERP-PYPI-NAME-PYRMATH, post-check fix (attempt 2)

- Plan: fix the post-check lint findings in python/pyrmathinterp only (pyi TypeAlias, pyright
  imports and __all__, _Ctx typing, vulture attribute assignments, refurb).
- Move LibraryNotFoundError to _types.py so both import branches share one class.
- Run ruff, pyright, vulture and refurb on the package, then the gate, and commit.
- Done: edits committed (99cf411). ruff on python/pyrmathinterp is clean.
- Blocked: pyright, vulture, refurb, pytest and the gate needed Bash approval and were not run.
- Last: the pyright, vulture and refurb findings are fixed by reading only, not by re-running them.
