"""Number dispatch, range checks and coverage of the shared number-form registry."""

import ast
import csv
import inspect
import os
import re
import struct
import subprocess
import sys
from fractions import Fraction
from operator import itemgetter
from pathlib import Path

import pyrmathinterp as rm
import pytest
from pyrmathinterp._number_forms_generated import C_FORMS, PLANS

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open() as source:
    ROWS = list(csv.DictReader(source, delimiter="\t"))


def _example(row):
    """Translate registry examples, dropping caller-owned outputs hidden by Python."""
    text = re.sub(r",?\s*&mut \[[^]]*\]", "", row["example"])
    text = re.sub(r"^[xy],", '"name",', text)
    text = re.sub(r"_(f64|f32)", "", text).replace("&", "")
    text = re.sub(r"\[([^\[\]]+); (\d+)\]", r"[\1] * \2", text)
    text = re.sub(r"\b(?:Extrapolate|Outside)::Error", "0", text)
    text = text.replace("EndCondition::Natural", "1").replace("BsplineEnd::NotAKnot", "0")
    text = text.replace("Kernel::Cubic", "1")
    # Expand Rust's repeated array syntax before literal_eval; no code is executed.
    text = re.sub(
        r"\[([^\[\]]+)\] \* (\d+)",
        lambda match: repr(ast.literal_eval("[" + match[1] + "]") * int(match[2])),
        text,
    )
    args = list(ast.literal_eval("(" + text + ",)"))
    name = row["function"]
    if name == "check_grid":
        args = args[1:]
    if name == "check_values":
        args = args[1:2]
    if name in {"smoothing_spline_lambda", "smoothing_spline_sse"}:
        args = [args[0], args[1], args[3], args[2]]
    return args


def _map(value, convert):
    """Map real leaves while preserving array nesting."""
    if isinstance(value, (list, tuple)):
        return [_map(item, convert) for item in value]
    return convert(value) if value is not None else None


def _bits(value):
    """Compare backend results by bits, including structures and nested outputs."""
    if isinstance(value, float):
        return struct.pack("d", value)
    if hasattr(value, "__dataclass_fields__"):
        return tuple(_bits(getattr(value, key)) for key in value.__dataclass_fields__)
    if isinstance(value, (tuple, list)):
        return tuple(_bits(item) for item in value)
    return value


@pytest.mark.parametrize("row", ROWS, ids=itemgetter("function"))
def test_registry_coverage(row):
    """Given each listed form, when checked, then dispatch exists or the page explains it."""
    page = (ROOT / "python/README.md").read_text()
    name = row["function"]
    for column, suffix in (("f32", "_f32"), ("ratio", "_ratio"), ("integer", "_i64")):
        if row[column] != "-":
            if name + suffix in C_FORMS:
                assert name in PLANS
                assert suffix in PLANS[name][1]
                assert callable(getattr(rm, name))
            else:
                assert f"`{name}{suffix}`:" in page


@pytest.mark.parametrize(
    "row",
    [
        row
        for row in ROWS
        if row["function"] in PLANS
        and PLANS[row["function"]][0]
        and row["example"] not in ("", "-")
    ],
    ids=itemgetter("function"),
)
def test_each_form_example(row):
    """Given the registry example, when each supported form runs, then the backend agrees."""
    numpy = pytest.importorskip("numpy")
    name = row["function"]
    function = getattr(rm, name)
    real, forms = PLANS[name]
    bound = inspect.signature(function).bind(*_example(row))
    function(*bound.args, **bound.kwargs)
    if "_f32" in forms:
        converted = dict(bound.arguments)
        for key in real:
            if key == "end" or key not in converted:
                continue
            converted[key] = _map(converted[key], numpy.float32)
        expected = getattr(rm, name + "_f32")(**converted)
        assert _bits(function(**converted)) == _bits(expected)
    if "_ratio" in forms:
        for convert in (Fraction, int):
            converted = {
                key: _map(value, convert) if key in real else value
                for key, value in bound.arguments.items()
            }
            expected = function(
                **{
                    key: _map(value, float) if key in real else value
                    for key, value in converted.items()
                }
            )
            assert function(**converted) == expected


def test_import_does_not_load_numpy():
    """Given no numpy import, when the package is imported, then numpy remains unloaded."""
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathinterp; assert 'numpy' not in sys.modules",
        ],
        env=env,
        check=True,
        timeout=20,
    )


def test_zero_denominator():
    """Given a zero denominator, when a Fraction is made, then Python refuses it."""
    with pytest.raises(ZeroDivisionError):
        rm.check_values([Fraction(1, 0)])


def test_f32_range():
    """Given a value beyond f32 range, when the f32 form runs, then it is refused."""
    with pytest.raises(OverflowError):
        rm.check_values_f32([2.0**128])


def test_mixed_float_integer_and_fraction():
    """Given mixed real types, when called, then the plain backend gives the same bits."""
    assert rm.find_interval([0, 1.0, Fraction(3)], Fraction(3, 2)) == 1
    with pytest.raises(ValueError):
        rm.find_interval([0.0, 2**53 + 1], 0.5)


def test_fraction_uses_ratio_backend(monkeypatch):
    """Given all Fractions, when called, then the C ratio symbol receives the call."""
    from pyrmathinterp import _number_types

    seen = []
    original = _number_types._call_ratio

    def record(name, arguments):
        seen.append(name)
        return original(name, arguments)

    monkeypatch.setattr(_number_types, "_call_ratio", record)
    assert rm.find_interval([Fraction(0), Fraction(1)], Fraction(1, 2)) == 0
    assert seen == ["find_interval"]


def test_fraction_range_and_missing_form():
    """Given unsupported ratios, when called, then no narrowing or invented form occurs."""
    with pytest.raises(OverflowError):
        rm.check_values([Fraction(1, 2**63)])
    with pytest.raises(TypeError, match="not in the C library"):
        rm.bspline_value(
            [Fraction(0), Fraction(0), Fraction(1), Fraction(1)],
            [Fraction(1), Fraction(3)],
            1,
            Fraction(1, 2),
        )


def test_control_only_single_precision_form():
    """Given integer control arguments, when explicitly requested, then f32 still works."""
    assert rm.fd_stencil_uniform_f32(1, 2, 0) == pytest.approx(rm.fd_stencil_uniform(1, 2, 0))


def test_existing_names_only():
    """Given the dispatcher, when exports are checked, then no ratio or integer name is added."""
    assert not any(name.endswith(("_ratio", "_i64")) for name in rm.__all__)


def test_numpy_import_after_package():
    """Given a later numpy import, when float32 data arrive, then dispatch still works."""
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import pyrmathinterp as rm; import numpy as np; "
                "assert rm.find_interval(np.array([0, 1, 3], dtype=np.float32), np.float32(1.5)) == 1"
            ),
        ],
        env=env,
        check=True,
        timeout=20,
    )


@pytest.mark.parametrize("suffix,convert", [("_ratio", Fraction), ("_i64", int)])
def test_c_form_receives_call(monkeypatch, suffix, convert):
    """Given each supported exact input kind, when called, then its C symbol does the work."""
    from pyrmathinterp._native import LIB

    values = [convert(0), convert(1)]
    rm.check_values(values)
    symbol = "rm_interp_check_values" + suffix
    original = getattr(LIB, symbol)
    seen = []

    def record(*args):
        seen.append(symbol)
        return original(*args)

    monkeypatch.setattr(LIB, symbol, record)
    rm.check_values(values)
    assert seen == [symbol]


def test_large_integer_is_rejected() -> None:
    """Given 2**53 + 1, when rounded input is requested, then it is refused."""
    with pytest.raises((ValueError, OverflowError)):
        rm.check_values([2**53 + 1])


def test_fraction_grid() -> None:
    """Given ratios, when the interval is requested, then the C ratio form is used."""
    assert rm.find_interval([Fraction(0), Fraction(1), Fraction(3)], Fraction(3, 2)) == 1


def test_boolean_is_rejected() -> None:
    """Given a bool in a real argument, when called, then it is refused."""
    with pytest.raises(TypeError):
        rm.check_values([True])


@pytest.mark.parametrize(
    "name,scalars",
    [
        ("linear_eval", ("t",)),
        ("linear_integral", ("a", "b")),
        ("cubic_eval", ("t",)),
        ("cubic_integral", ("a", "b")),
    ],
)
def test_combined_binding_real_arguments(name, scalars):
    """Given combined bindings, when dispatch is generated, then scalar reals are included."""
    assert set(scalars) <= set(PLANS[name][0])
    function = getattr(rm, name)
    arguments = {"x": [0.0, 1.0], "y": [0.0, 1.0]}
    if name.startswith("cubic"):
        arguments["d"] = [1.0, 1.0]
    arguments.update(dict.fromkeys(scalars, 0.5))
    for scalar in scalars:
        with pytest.raises(TypeError, match="bool"):
            function(**(arguments | {scalar: True}))
        with pytest.raises(ValueError, match="represented exactly"):
            function(**(arguments | {scalar: 2**53 + 1}))
