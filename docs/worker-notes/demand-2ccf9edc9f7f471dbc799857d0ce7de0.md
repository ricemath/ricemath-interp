# demand-2ccf9edc worker notes (INTERP-PYTHON-PYO3-PYRMINTERP-3)
Plan: switch python/pyproject.toml to maturin (pyo3, abi3, module pyrminterp._native_pyo3), make test_replay run via pyo3,
update wheels.yml to maturin-action with owner pins, gate wheel step builds+installs wheel in fresh venv and runs replay,
add docs note on ctypes vs pyo3 overhead. Plain pytest (no pytest-bdd per project rules).
- pyo3 pinned =0.30.1, lockfile regenerated offline, clippy clean. Next: pyproject to maturin.
- pyproject -> maturin (cp311-abi3 wheel holds _native_pyo3 + ctypes files), setup.py removed; gate wheel step rewritten. Next: tests, workflow, docs.
- found _native_pyo3 lacked FUNCTION_NAMES (read by __init__): added it in api::register; rerunning wheel step.
- 2026-12-07T21:34:08Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-2ccf9edc9f7f471dbc799857d0ce7de0.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/api.rs, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- wheel tests 8 passed (pyo3 backend, contents, parity, replay); docs + wheels.yml done; overhead measured ctypes/pyo3 ~6-9x. Next: ruff + full gate.
- 2026-12-07T21:37:10Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2ccf9edc9f7f471dbc799857d0ce7de0.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/api.rs, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T21:38:10Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2ccf9edc9f7f471dbc799857d0ce7de0.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/api.rs, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
