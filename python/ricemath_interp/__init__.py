"""Interpolation in pure Python over the C library of the crate (ctypes, standard library)."""

from __future__ import annotations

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
from ._functions import FUNCTIONS, EndKind, Extrapolate, Gradient
from ._native import LIB, LibraryNotFoundError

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
__all__ += list(FUNCTIONS)
