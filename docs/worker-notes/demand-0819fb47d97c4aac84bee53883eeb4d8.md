Plan: fix the post-check finding (FURB123) in python/tests/test_pypi_docs.py and reduce its branching.
Why: the documents and metadata are written; only the author post-check failed.
- Rewrote the test: os.environ.copy(), fewer loops. Next: lint, tests, gate.
