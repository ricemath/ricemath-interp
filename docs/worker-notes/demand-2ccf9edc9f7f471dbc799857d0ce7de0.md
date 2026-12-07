# demand-2ccf9edc notes
Fix post-check lint findings in python/tests/test_pyo3_wheel.py: ruff I001 import sort and pyright str|None at line 31.
Plan: ruff --fix for imports, assert __file__ is not None before Path().
Applied ruff import sort and None guard on _native_pyo3.__file__; ruff check passes (default and baseline config); pyright run was not approved here. Done.
