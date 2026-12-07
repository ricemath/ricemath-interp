# demand-2ccf9edc worker notes (INTERP-PYTHON-PYO3-PYRMINTERP-3)
Plan: switch python/pyproject.toml to maturin (pyo3, abi3, module pyrminterp._native_pyo3), make test_replay run via pyo3,
update wheels.yml to maturin-action with owner pins, gate wheel step builds+installs wheel in fresh venv and runs replay,
add docs note on ctypes vs pyo3 overhead. Plain pytest (no pytest-bdd per project rules).
- pyo3 pinned =0.30.1, lockfile regenerated offline, clippy clean. Next: pyproject to maturin.
- pyproject -> maturin (cp311-abi3 wheel holds _native_pyo3 + ctypes files), setup.py removed; gate wheel step rewritten. Next: tests, workflow, docs.
- found _native_pyo3 lacked FUNCTION_NAMES (read by __init__): added it in api::register; rerunning wheel step.
