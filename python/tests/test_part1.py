"""Tests of the ctypes package: bits of the core, errors, stubs, version and loader."""

from __future__ import annotations

import ast
import hashlib
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_interp as rm

ROOT = Path(__file__).resolve().parents[2]
NAN = float("nan")
X1, Y1 = [0.0, 1.0, 2.5, 3.0, 4.5, 6.0], [1.0, 2.0, 0.5, 3.0, 2.5, 4.0]
X2, Y2 = [-1.0, 0.0, 0.5, 2.0, 3.0, 5.0], [0.0, 1.5, 1.0, -1.0, 2.0, 0.5]
GX, GY = [0.0, 1.0, 2.5, 4.0], [0.0, 2.0, 3.0]
Z1 = [float(i * i % 7) + 0.25 * i for i in range(12)]
Z2 = [float((3 * i + 1) % 5) - 0.5 * i for i in range(12)]
P1, P2 = [1.5, 1.25], [2.75, 2.5]
CLAMPED = (rm.EndKind.CLAMPED, 0.5, -0.5)
SLOPES = {
    (s, i): getattr(rm, "bicubic_slopes" + s)(GX, GY, z)
    for s in ("", "_f32")
    for i, z in enumerate((Z1, Z2))
}
# Name of the function, then the arguments for each of the two valid inputs.
CALLS = {
    "check_grid": [(X1, 2), (X2, 6)],
    "check_values": [(Y1,), (Y2,)],
    "find_interval": [(X1, 2.0), (X2, 0.25)],
    "akima_slopes": [(X1, Y1), (X2, Y2)],
    "makima_slopes": [(X1, Y1), (X2, Y2)],
    "pchip_slopes": [(X1, Y1), (X2, Y2)],
    "periodic_spline_slopes": [(X1, [*Y1[:-1], Y1[0]]), (X2, [*Y2[:-1], Y2[0]])],
    "cubic_spline_slopes": [(X1, Y1, rm.EndKind.NATURAL), (X2, Y2, CLAMPED)],
    "bilinear": [(GX, GY, Z1, P1), (GX, GY, Z2, P2)],
    "bicubic_slopes": [(GX, GY, Z1), (GX, GY, Z2)],
    "bicubic": [("S", 0, Z1, P1), ("S", 1, Z2, P2)],
}
# Hex bits of one run of the Rust core, through the C library: f64 as "<d", f32 via
# struct.pack("<f", v). The bicubic slope blocks hold 36 values and are stored as a sha256.
EXPECTED: dict[str, str] = {
    "akima_slopes#0": (
        "0000000000000040000000000000e03f6074d145175de43f6074d145175de43f"
        "787777777777e73faaaaaaaaaaaafa3f"
    ),
    "akima_slopes#1": (
        "0000000000000640989696969696e6bff331381f83f3f1bfd687c6fad058efbf"
        "1c7454e08babef3f00000000000005c0"
    ),
    "akima_slopes_f32#0": "000000400000003fbce8223fb8e8223fbcbb3b3f5655d53f",
    "akima_slopes_f32#1": "00003040b4b434bf199c8fbf88c67abf605c7d3f000028c0",
    "bicubic#0": "abaaaaaaaa7201408de3388ee398e1bfacaaaaaaaaaad03f",
    "bicubic#1": "d94b682fa13f07c00cda4b682f01edbf378ee3388e5301c0",
    "bicubic_f32#0": "55950b401dc70cbf5455853e",
    "bicubic_f32#1": "0afd39c07d0968bf739c0ac0",
    "bicubic_slopes#0": "sha256:d19df3b4380cdfbb262da049a4b3c0d6f4dcff56e87752ed9864db30fca7eee1",
    "bicubic_slopes#1": "sha256:afe4e27fef51715ff38628913168ba5c1e8de414cf06e54b7d61744a41a44c24",
    "bicubic_slopes_f32#0": (
        "sha256:7a8ebb5940e3883273b269b19fb70d9529afbee4aaff278ae1b76048d390870f"
    ),
    "bicubic_slopes_f32#1": (
        "sha256:5959d2ca41247e58a2a15f13025aba35df8982f0f602e5f7a77e2c3f21a6f420"
    ),
    "bilinear#0": "abaaaaaaaaea0440abaaaaaaaaaae2bf405555555555a5bf",
    "bilinear#1": "00000000000006c00000000000000000acaaaaaaaaaafabf",
    "bilinear_f32#0": "55552740555515bfc0aa2abd",
    "bilinear_f32#1": "000030c0000000005455d5bf",
    "check_grid#0": "None",
    "check_grid#1": "None",
    "check_grid_f32#0": "None",
    "check_grid_f32#1": "None",
    "check_values#0": "None",
    "check_values#1": "None",
    "check_values_f32#0": "None",
    "check_values_f32#1": "None",
    "cubic_spline_slopes#0": (
        "e8480b6d0c4a0040a2232db43128f1bfb8ebdf9e69750e4005de835077d11040"
        "e246bbc963eff0bfb8d16ef2d83b0040"
    ),
    "cubic_spline_slopes#1": (
        "000000000000e03f1f5f244a8d3dd43f58479bf7292effbf6af33ec52543fa3f"
        "c32c205f244a0140000000000000e0bf"
    ),
    "cubic_spline_slopes_f32#0": "645002408e4189bf4eab7340ba8b86401f7b87bfc8de0140",
    "cubic_spline_slopes_f32#1": "0000003f6beca13e5071f9bf2e19d23f23510a40000000bf",
    "find_interval#0": "1",
    "find_interval#1": "1",
    "find_interval_f32#0": "1",
    "find_interval_f32#1": "1",
    "makima_slopes#0": (
        "000000000000f83f565555555555d53f5058ee6984e5ce3f50232cf734c2e23f"
        "000000000000e43fd05e427b09edf53f"
    ),
    "makima_slopes#1": (
        "cff33ccff33c01401cc7711cc771dcbfa41d2b1046daf1bf181414141414d4bf"
        "2ccd1a170b24f53f000000000080ffbf"
    ),
    "makima_slopes_f32#0": "0000c03faaaaaa3e202c773ea811163f0000203f4c68af3f",
    "makima_slopes_f32#1": "9ee70940388ee3be31d28ebfa0a0a0be5820a93f0000fcbf",
    "pchip_slopes#0": (
        "cdccccccccccfc3f000000000000000000000000000000000000000000000000"
        "0000000000000000abaaaaaaaaaafa3f"
    ),
    "pchip_slopes#1": (
        "5555555555550940000000000000000077c41d7147dcf1bf0000000000000000"
        "000000000000000000000000000002c0"
    ),
    "pchip_slopes_f32#0": "6666e63f000000000000000000000000000000005555d53f",
    "pchip_slopes_f32#1": "abaa4a40000000003ce28ebf0000000000000000000010c0",
    "periodic_spline_slopes#0": (
        "20fbb11ffbb1ef3fe0e514bc9c82e7bf2c6137bf85800d40030837debea41140"
        "b4a316217fcd02c020fbb11ffbb1ef3f"
    ),
    "periodic_spline_slopes#1": (
        "77ec6a587a11e33f4e549e16ba63d33f587a11272a4fffbf891395a785eefb3f"
        "721070ebb319fd3f77ec6a587a11e33f"
    ),
    "periodic_spline_slopes_f32#0": "d78f7d3fe4143cbf2c046c40f7258d40f96b16c0d78f7d3f",
    "periodic_spline_slopes_f32#1": "d48b183fd01d9b3e5079fabf2d74df3fa0cde83fd48b183f",
}
# Error cases: function, arguments, status, name, reason, position (C argument position).
ERRORS = [
    ("check_grid", ([0.0, 1.0, 1.0], 2), 258, "x", "", 0),
    ("akima_slopes", ([0.0], [1.0]), 257, "x", "", 0),
    (
        "bilinear",
        (
            [0.0, 1.0, 2.5, 4.0],
            [0.0, 2.0, 3.0],
            [0.0, 1.25, 4.5, 2.75, 3.0, 5.25, 2.5, 1.75, 3.0, 6.25, 4.5, 4.75],
            [9.0, 1.0],
        ),
        7,
        "",
        "",
        None,
    ),
    ("pchip_slopes", ([0.0, 1.0, 2.0], [0.0, NAN, 1.0]), 515, "y", "", 1),
    (
        "periodic_spline_slopes",
        ([0.0, 1.0, 2.0], [0.0, 1.0, 5.0]),
        518,
        "y",
        "endpoint values must be equal",
        1,
    ),
    (
        "cubic_spline_slopes",
        ([0.0, 1.0, 2.0], [0.0, 1.0, 2.0], 9),
        1030,
        "end",
        "kind must be 0 to 3",
        3,
    ),
    (
        "bicubic",
        (
            [0.0, 1.0, 2.5, 4.0],
            [0.0, 2.0, 3.0],
            [0.0, 1.25, 4.5, 2.75, 3.0, 5.25, 2.5, 1.75, 3.0, 6.25, 4.5, 4.75],
            [
                5.201388888888887,
                3.9847222222222216,
                2.768055555555555,
                0.8125000000000006,
                -0.00416666666666643,
                -0.8208333333333331,
                0.010416666666666297,
                -0.5812499999999998,
                -1.1729166666666666,
                6.145833333333334,
                5.329166666666667,
                4.5125,
                -1.125,
                2.375,
                4.125,
                -1.2916666666666667,
                1.5416666666666667,
                2.9583333333333335,
                -1.4583333333333333,
                0.7083333333333333,
                1.7916666666666665,
                -1.625,
                -0.125,
                0.625,
                -0.20277777777777634,
                -1.0138888888888886,
                -1.4194444444444447,
                -0.1361111111111114,
                -0.6805555555555556,
                -0.9527777777777777,
                -0.09861111111111057,
                -0.4930555555555556,
                -0.690277777777778,
                -0.1361111111111118,
                -0.6805555555555556,
                -0.9527777777777774,
            ],
            [9.0, 1.0],
        ),
        7,
        "",
        "",
        None,
    ),
]


def pack(value: object, *, single: bool) -> str:
    """Return the bits of a result as hex text."""
    if isinstance(value, rm.Gradient):
        value = [value.value, value.dx, value.dy]
    if value is None or isinstance(value, int):
        return str(value)
    text = "".join(struct.pack("<f" if single else "<d", v).hex() for v in value)
    return (
        text
        if len(text) <= 100
        else "sha256:" + hashlib.sha256(bytes.fromhex(text)).hexdigest()
    )


def arguments(name: str, index: int, args: tuple, suffix: str) -> tuple:
    """Fill in the slopes of the bicubic call."""
    if name != "bicubic":
        return args
    return (GX, GY, args[2], SLOPES[suffix, index], args[3])


def cases() -> list[tuple[str, int, str, tuple]]:
    """Return (key, index, function name, arguments) for every function and its twin."""
    return [
        (f"{name}{suffix}#{i}", i, name + suffix, arguments(name, i, args, suffix))
        for name, rows in CALLS.items()
        for suffix in ("", "_f32")
        for i, args in enumerate(rows)
    ]


@pytest.mark.parametrize(("key", "index", "name", "args"), cases())
def test_bits_of_the_core(key: str, index: int, name: str, args: tuple) -> None:
    """Given valid input, when a function runs, then it returns the bits of the Rust core."""
    assert index in (0, 1)
    result = getattr(rm, name)(*args)
    assert pack(result, single=name.endswith("_f32")) == EXPECTED[key]


@pytest.mark.parametrize(
    ("name", "args", "detail"),
    [
        (name, args, (status, field, reason, position))
        for name, args, status, field, reason, position in ERRORS
    ],
)
def test_error_carries_status_and_detail(
    name: str, args: tuple, detail: tuple[int, str, str, int | None]
) -> None:
    """Given a bad input, when a function runs, then the error has the code and the detail."""
    status, field, reason, position = detail
    for suffix in ("", "_f32"):
        with pytest.raises(rm.InterpError) as caught:
            getattr(rm, name + suffix)(*args)
        err = caught.value
        assert (err.status, err.kind, err.name, err.reason, err.position) == (
            status,
            status & 255,
            field,
            reason,
            position,
        )
        assert err.kind_name


def test_error_classes_follow_the_kind() -> None:
    """Given a status, then the class is a ValueError or an ArithmeticError as the kind says."""
    with pytest.raises(rm.NotIncreasingError) as caught:
        rm.check_grid([0.0, 0.0], 2)
    assert isinstance(caught.value, ValueError)
    assert issubclass(rm.OutOfRangeError, ArithmeticError)


def _stub_signatures() -> dict[str, list[str]]:
    tree = ast.parse((ROOT / "python/ricemath_interp/__init__.pyi").read_text())
    return {
        n.name: [a.arg for a in n.args.args]
        for n in tree.body
        if isinstance(n, ast.FunctionDef)
    }


@pytest.mark.parametrize("name", rm.__all__)
def test_stub_names_match(name: str) -> None:
    """Given __all__, then each name is in the stub, functions with the same parameter names."""
    stub = _stub_signatures()
    tree = ast.parse((ROOT / "python/ricemath_interp/__init__.pyi").read_text())
    declared = {
        n.name for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))
    }
    assert name in declared
    obj = getattr(rm, name)
    if inspect.isfunction(obj):
        assert list(inspect.signature(obj).parameters) == stub[name]


def test_version_equals_cargo_toml() -> None:
    """Given Cargo.toml, then __version__ is its package version."""
    text = (ROOT / "Cargo.toml").read_text()
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    assert match
    assert match.group(1) == rm.__version__


def test_missing_library_fails_the_import() -> None:
    """Given a missing library path, when the package imports, then it raises the error."""
    env = {
        **os.environ,
        "RICEMATH_INTERP_LIB": str(ROOT / "target/none/missing.so"),
        "PYTHONPATH": str(ROOT / "python"),
    }
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_interp"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
