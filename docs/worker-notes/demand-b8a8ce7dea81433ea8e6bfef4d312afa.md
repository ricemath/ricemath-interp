# Worker notes: INTERP-PYPI-NAME-PYRMATH, post-check fix (attempt 2)

- Plan: fix the post-check lint findings in python/pyrmathinterp only (pyi TypeAlias, pyright
  imports and __all__, _Ctx typing, vulture attribute assignments, refurb).
- Move LibraryNotFoundError to _types.py so both import branches share one class.
- Run ruff, pyright, vulture and refurb on the package, then the gate, and commit.
