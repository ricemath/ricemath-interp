"""Check the installed maturin wheel: pyo3 module in use, wheel contents and API parity.

The gate runs this file in a fresh virtual environment with the wheel installed and with
PYRMATHINTERP_WHEEL naming the wheel file.
"""

from __future__ import annotations

import importlib
import importlib.resources
import inspect
import os
import struct
import zipfile
from pathlib import Path

import pyrmathinterp as rm
import pytest

WHEEL = os.environ.get("PYRMATHINTERP_WHEEL", "")
needs_wheel = pytest.mark.skipif(not WHEEL, reason="PYRMATHINTERP_WHEEL names no built wheel")


@needs_wheel
def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when pyrmathinterp is imported, then the pyo3 module is in use."""
    _native_pyo3 = importlib.import_module("pyrmathinterp._native_pyo3")
    backend = vars(rm)["_BACKEND"]
    assert backend == "pyo3", backend
    assert vars(rm)["_impl"] is _native_pyo3
    assert "site-packages" in rm.__file__, rm.__file__
    native_file = _native_pyo3.__file__
    assert native_file is not None, "pyrmathinterp._native_pyo3 has no file"
    origin = Path(native_file)
    assert origin.parent == Path(rm.__file__).parent, origin
    assert origin.name.endswith(".abi3.so") or origin.suffix == ".pyd", origin.name
    inputs = ([0.0, 1.0, 2.0], [0.0, 1.0, 4.0])
    assert struct.pack("3d", *rm.pchip_slopes(*inputs)) == struct.pack(
        "3d", *_native_pyo3.pchip_slopes(*inputs)
    )


@needs_wheel
def test_wheel_contents() -> None:
    """Given the built wheel, when its file list is read, then it holds pyo3 abi3 and ctypes."""
    name = Path(WHEEL).name
    assert "-cp311-abi3-" in name, name
    with zipfile.ZipFile(WHEEL) as wheel:
        files = set(wheel.namelist())
        catalog = wheel.read("pyrmathinterp/assistant.json")
    documented = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    assert catalog == documented.read_bytes()
    resource = importlib.resources.files("pyrmathinterp").joinpath("assistant.json")
    assert resource.read_bytes() == catalog
    native = [f for f in files if f.startswith("pyrmathinterp/_native_pyo3.")]
    assert len(native) == 1, sorted(files)
    assert native[0].endswith((".abi3.so", ".pyd")), native
    for layer in ("_native.py", "_functions.py", "_errors.py", "_types.py", "__init__.py"):
        assert f"pyrmathinterp/{layer}" in files, f"ctypes layer file {layer} missing"
    assert "pyrmathinterp/py.typed" in files
    assert "pyrmathinterp/__init__.pyi" in files


CAPI = os.environ.get("PYRMATHINTERP_CAPI_LIB", "")


@needs_wheel
@pytest.mark.skipif(
    not CAPI, reason="PYRMATHINTERP_CAPI_LIB names no C library for the ctypes layer"
)
def test_ctypes_and_pyo3_names_agree(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given both layers, when public names are compared, then names and signatures agree."""
    monkeypatch.setenv("RICEMATH_INTERP_LIB", CAPI)
    _errors, _functions, _native_pyo3 = (
        importlib.import_module(f"pyrmathinterp.{name}")
        for name in ("_errors", "_functions", "_native_pyo3")
    )

    assert set(_functions.FUNCTIONS) == set(_native_pyo3.FUNCTION_NAMES)
    signature = inspect.signature
    for name, function in _functions.FUNCTIONS.items():
        compiled = getattr(_native_pyo3, name)
        # Defaults compare by value: the ctypes layer shows IntEnum members, pyo3 their integers.
        want = [(p.name, p.kind, p.default) for p in signature(function).parameters.values()]
        got = [(p.name, p.kind, p.default) for p in signature(compiled).parameters.values()]
        assert want == got, name
    for name in dir(_errors):
        if name.endswith("Error") and name != "LibraryNotFoundError":
            assert hasattr(_native_pyo3, name), name
            native = getattr(_native_pyo3, name)
            assert issubclass(native, _native_pyo3.InterpError), name
