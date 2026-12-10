"""The pyo3 package python/pyo3: manifest, root workspace exclude, and the error classes.

The built module is found at $PYRMATHINTERP_PYO3_LIB, else at
python/pyo3/target/debug/lib_native_pyo3.so (`cargo build --manifest-path python/pyo3/Cargo.toml`).
"""

from __future__ import annotations

import ast
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
PKG = ROOT / "python" / "pyo3"
ERRORS = ROOT / "python" / "pyrmathinterp" / "_errors.py"


def _ctypes_classes() -> dict[str, tuple[int, tuple[str, ...]]]:
    """Name -> (kind number, base class names) of the ctypes layer, read from its source."""
    tree = ast.parse(ERRORS.read_text(encoding="utf-8"))
    out: dict[str, tuple[int, tuple[str, ...]]] = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.ClassDef) and node.name == "InterpError":
            out["InterpError"] = (0, tuple(ast.unparse(b) for b in node.bases))
        if (
            isinstance(node, ast.Call)
            and isinstance(node.func, ast.Name)
            and node.func.id == "_make"
        ):
            number, name, *bases = (
                ast.literal_eval(a) if isinstance(a, ast.Constant) else ast.unparse(a)
                for a in node.args
            )
            out[name] = (number, ("InterpError", *bases))
    return out


def _ctypes_fields() -> set[str]:
    """Return the attributes that InterpError.__init__ of the ctypes layer sets."""
    tree = ast.parse(ERRORS.read_text(encoding="utf-8"))
    fields: set[str] = set()
    for node in ast.walk(tree):
        if (
            isinstance(node, ast.Attribute)
            and isinstance(node.ctx, ast.Store)
            and ast.unparse(node.value) == "self"
        ):
            fields.add(node.attr)
        if isinstance(node, ast.Assign) and any(ast.unparse(t) == "_FLAGS" for t in node.targets):
            fields.update(attr for _, attr in ast.literal_eval(node.value))
    return fields


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the built module as pyrmathinterp._native_pyo3."""
    path = Path(
        os.environ.get("PYRMATHINTERP_PYO3_LIB", PKG / "target" / "debug" / "lib_native_pyo3.so")
    )
    if not path.is_file():
        if "PYRMATHINTERP_PYO3_LIB" in os.environ:
            pytest.fail(f"PYRMATHINTERP_PYO3_LIB names no file: {path}")
        pytest.skip(f"the pyo3 module is not built: {path}")
    spec = importlib.util.spec_from_file_location("pyrmathinterp._native_pyo3", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    sys.modules.setdefault("pyrmathinterp._native_pyo3", module)
    return module


def test_pyo3_package_builds() -> None:
    """Pin pyo3 with abi3-py311 and extension-module in a cdylib with its own Cargo.lock."""
    manifest = tomllib.loads((PKG / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["lib"]["name"] == "_native_pyo3"
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("="), "pyo3 must be pinned to one version"
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert manifest["dependencies"]["ricemath-interp"]["path"] == "../.."
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    lock = tomllib.loads((PKG / "Cargo.lock").read_text(encoding="utf-8"))
    locked = [p["version"] for p in lock["package"] if p["name"] == "pyo3"]
    assert locked == [pyo3["version"].lstrip("=")]


def test_root_workspace_excludes_pyo3() -> None:
    """Keep python/pyo3 out of the root workspace."""
    cargo = shutil.which("cargo")
    assert cargo is not None
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]
    assert root["workspace"]["members"] == ["capi", "wasm"]
    meta = subprocess.run(  # noqa: S603
        [cargo, "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=50,
    )
    manifests = [Path(p["manifest_path"]) for p in json.loads(meta.stdout)["packages"]]
    assert PKG / "Cargo.toml" not in manifests
    assert len(manifests) == 3


def test_error_classes_match_the_ctypes_layer(native: ModuleType) -> None:
    """Give each class the name, bases, fields and kind number of the ctypes layer."""
    expected = _ctypes_classes()
    assert len(expected) == 12
    for name, (number, bases) in expected.items():
        cls = getattr(native, name)
        assert cls.__name__ == name
        assert cls.__module__ == "pyrmathinterp._native_pyo3"
        assert tuple(b.__name__ for b in cls.__bases__) == bases, name
        assert cls.kind_number == number, name
    err = native.TooFewPointsError(1, {"field": "x", "expected": 2, "found": 1})
    fields = _ctypes_fields()
    assert fields <= set(vars(err)), fields - set(vars(err))
    assert (err.kind, err.kind_name, err.name, err.reason, err.position) == (
        1,
        "too_few_points",
        "x",
        "",
        None,
    )
    assert (err.expected, err.found, err.index, err.expected_value, err.found_value) == (
        2,
        1,
        None,
        None,
        None,
    )
    assert str(err) == "too_few_points: x"
    positioned = native.NotFiniteError(3 + 256 * 2, {"field": "y", "index": 4})
    assert (positioned.kind, positioned.position, positioned.index) == (3, 1, 4)
    assert native.UnknownError(99, {}).kind_name == "unknown"


def test_status_maps_to_the_same_class(native: ModuleType) -> None:
    """Raise for each C status the class that the ctypes layer raises."""
    by_kind = {number: name for name, (number, _) in _ctypes_classes().items() if number}
    assert sorted(by_kind) == list(range(1, 12))
    for kind, name in by_kind.items():
        with pytest.raises(native.InterpError) as info:
            native.raise_status(kind)
        assert type(info.value).__name__ == name
        assert type(info.value) is getattr(native, name)
        assert info.value.status == kind
    with pytest.raises(ValueError, match="x") as info:
        native.raise_status(1)
    assert (info.value.expected, info.value.found) == (2, 1)
    with pytest.raises(ArithmeticError):
        native.raise_status(8)
    with pytest.raises(RuntimeError):
        native.raise_status(10)
    with pytest.raises(native.NullPointerError, match="the pointer is null"):
        native.raise_status(9)
    for kind in (0, 12, -1):
        with pytest.raises(RuntimeError) as info:
            native.raise_status(kind)
        assert not isinstance(info.value, native.InterpError)
