"""Interpolation over the crate: the pyo3 module when it is present, else the C library (ctypes).

The pyo3 module `pyrmathinterp._native_pyo3` has every public function of the ctypes layer with
the same names, parameter names, defaults, error classes, fields and messages.
"""

from __future__ import annotations

from ._types import EndKind, Extrapolate, Gradient, LibraryNotFoundError

try:
    from . import _native_pyo3 as _impl  # pyright: ignore[reportAttributeAccessIssue]
except ImportError:
    _impl = None

if _impl is not None:
    from ._native_pyo3 import (  # pyright: ignore[reportMissingImports]
        BufferTooShortError,
        InterpError,
        InvalidInputError,
        LengthMismatchError,
        NotFiniteError,
        NotIncreasingError,
        NullPointerError,
        OutOfRangeError,
        OutsideGridError,
        PanicError,
        TooFewPointsError,
        UnknownError,
    )

    _BACKEND = "pyo3"
    __version__ = _impl.__version__
    FUNCTIONS = {name: getattr(_impl, name) for name in _impl.FUNCTION_NAMES}
else:
    from ._errors import (
        BufferTooShortError,
        InterpError,
        InvalidInputError,
        LengthMismatchError,
        NotFiniteError,
        NotIncreasingError,
        NullPointerError,
        OutOfRangeError,
        OutsideGridError,
        PanicError,
        TooFewPointsError,
        UnknownError,
    )
    from ._functions import FUNCTIONS
    from ._native import LIB

    _BACKEND = "ctypes"
    __version__ = LIB.rm_interp_version().decode()

globals().update(FUNCTIONS)

__all__ = [
    "BufferTooShortError",
    "EndKind",
    "Extrapolate",
    "Gradient",
    "InterpError",
    "InvalidInputError",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "NotFiniteError",
    "NotIncreasingError",
    "NullPointerError",
    "OutOfRangeError",
    "OutsideGridError",
    "PanicError",
    "TooFewPointsError",
    "UnknownError",
]
__all__ += list(FUNCTIONS)  # pyright: ignore[reportUnsupportedDunderAll]
