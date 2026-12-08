"""Load the C library of the crate and declare its functions with ctypes."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
_ENV = "RICEMATH_INTERP_LIB"
_SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
_PREFIX = "" if sys.platform == "win32" else "lib"
_NAME = f"{_PREFIX}ricemath_interp_capi{_SUFFIX}"
_BUNDLED = Path(__file__).resolve().parent / "_lib" / _NAME
_DEFAULT = _ROOT / "target" / "release" / _NAME


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places that `load` searches."""


class Detail(ctypes.Structure):
    """Mirror of `rm_interp_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _structs(scalar: type) -> dict[str, type[ctypes.Structure]]:
    """Make the curve, end and grid mirrors for one scalar type."""
    ptr = ctypes.POINTER(scalar)

    class Curve(ctypes.Structure):
        _fields_ = (
            ("x", ptr),
            ("y", ptr),
            ("d", ptr),
            ("n", ctypes.c_size_t),
            ("extrapolate", ctypes.c_int32),
        )

    class End(ctypes.Structure):
        _fields_ = (("kind", ctypes.c_int32), ("left", scalar), ("right", scalar))

    class Grid2(ctypes.Structure):
        _fields_ = (
            ("x", ptr),
            ("nx", ctypes.c_size_t),
            ("y", ptr),
            ("ny", ctypes.c_size_t),
            ("z", ptr),
        )

    return {"curve": Curve, "end": End, "grid": Grid2}


STRUCTS = {"": _structs(ctypes.c_double), "_f32": _structs(ctypes.c_float)}
SCALARS = {"": ctypes.c_double, "_f32": ctypes.c_float}

# C argument kinds: ptr (array of the scalar), size, T (scalar), i32, size_out, end, grid, curve,
# detail. Each entry has the outputs and `detail` last. Export order of capi/src/lib.rs.
PROTOTYPES: dict[str, tuple[str, ...]] = {
    "cubic_spline_slopes": ("ptr", "ptr", "size", "end", "ptr", "ptr", "detail"),
    "periodic_spline_slopes": ("ptr", "ptr", "size", "ptr", "ptr", "detail"),
    "pchip_slopes": ("ptr", "ptr", "size", "ptr", "detail"),
    "akima_slopes": ("ptr", "ptr", "size", "ptr", "detail"),
    "makima_slopes": ("ptr", "ptr", "size", "ptr", "detail"),
    "check_grid": ("ptr", "size", "size", "detail"),
    "check_values": ("ptr", "size", "detail"),
    "find_interval": ("ptr", "size", "T", "size_out", "detail"),
    "linear_eval": ("curve", "T", "ptr", "detail"),
    "linear_integral": ("curve", "T", "T", "ptr", "detail"),
    "cubic_eval": ("curve", "T", "ptr", "detail"),
    "cubic_integral": ("curve", "T", "T", "ptr", "detail"),
    "linear_values_sorted": ("curve", "ptr", "size", "ptr", "detail"),
    "cubic_values_sorted": ("curve", "ptr", "size", "ptr", "detail"),
    "bilinear": ("grid", "T", "T", "i32", "ptr", "detail"),
    "bicubic_slopes": ("grid", "ptr", "ptr", "detail"),
    "bicubic": ("grid", "ptr", "T", "T", "i32", "ptr", "detail"),
}
# Functions without a scalar type: name -> (result type, argument types).
FIXED = {
    "rm_interp_error_kind": (ctypes.c_int32, (ctypes.c_int32,)),
    "rm_interp_error_kind_name": (ctypes.c_char_p, (ctypes.c_int32,)),
    "rm_interp_status_name": (ctypes.c_char_p, (ctypes.c_int32,)),
    "rm_interp_version": (ctypes.c_char_p, ()),
}


def _ctype(kind: str, suffix: str) -> type:
    scalar = SCALARS[suffix]
    simple = {
        "ptr": ctypes.POINTER(scalar),
        "size": ctypes.c_size_t,
        "T": scalar,
        "i32": ctypes.c_int32,
        "size_out": ctypes.POINTER(ctypes.c_size_t),
        "detail": ctypes.POINTER(Detail),
    }
    if kind in simple:
        return simple[kind]
    struct = STRUCTS[suffix][kind]
    return ctypes.POINTER(struct) if kind != "end" else struct


def load() -> ctypes.CDLL:
    """Return the C library with every prototype declared."""
    given = os.environ.get(_ENV)
    if given:
        path = Path(given)
    elif _BUNDLED.is_file():
        path = _BUNDLED
    else:
        path = _DEFAULT
    if not path.is_file():
        msg = f"C library not found: {_ENV}={given!r}, {_BUNDLED} or {_DEFAULT}"
        raise LibraryNotFoundError(msg)
    lib = ctypes.CDLL(str(path))
    for base, kinds in PROTOTYPES.items():
        for suffix in SCALARS:
            func = getattr(lib, f"rm_interp_{base}{suffix}")
            func.restype = ctypes.c_int32
            func.argtypes = [_ctype(kind, suffix) for kind in kinds]
    for name, (restype, argtypes) in FIXED.items():
        func = getattr(lib, name)
        func.restype = restype
        func.argtypes = list(argtypes)
    return lib


LIB = load()
