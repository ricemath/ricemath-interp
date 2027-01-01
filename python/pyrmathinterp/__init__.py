"""Interpolation over the crate: the pyo3 module when it is present, else the C library (ctypes).

The pyo3 module `pyrmathinterp._native_pyo3` has every public function of the ctypes layer with
the same names, parameter names, defaults, error classes, fields and messages.
"""

from __future__ import annotations

from ._types import (
    EndKind,
    Extrapolate,
    Gradient,
    Kernel,
    LibraryNotFoundError,
    Outside,
    RbfFit,
)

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

# The spline functions use the C library in both backends; the pyo3 module does not have them yet.
try:
    from ._splines import SPLINE_FUNCTIONS, SmoothingFit
except LibraryNotFoundError:
    SPLINE_FUNCTIONS = {}
    SmoothingFit = None  # type: ignore[assignment,misc]
try:
    from ._derivs import DERIVATIVE_FUNCTIONS
except LibraryNotFoundError:
    DERIVATIVE_FUNCTIONS = {}
# The grid and scattered-point functions use the C library in both backends.
try:
    from ._grids import GRID_FUNCTIONS
except LibraryNotFoundError:
    GRID_FUNCTIONS = {}
FUNCTIONS = {**FUNCTIONS, **SPLINE_FUNCTIONS, **DERIVATIVE_FUNCTIONS, **GRID_FUNCTIONS}

from ._number_types import _install

FUNCTIONS = _install(FUNCTIONS)

globals().update(FUNCTIONS)

__all__ = [
    "BufferTooShortError",
    "EndKind",
    "Extrapolate",
    "Gradient",
    "InterpError",
    "InvalidInputError",
    "Kernel",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "NotFiniteError",
    "NotIncreasingError",
    "NullPointerError",
    "OutOfRangeError",
    "Outside",
    "OutsideGridError",
    "PanicError",
    "RbfFit",
    "SmoothingFit",
    "TooFewPointsError",
    "UnknownError",
]
__all__ += list(FUNCTIONS)  # pyright: ignore[reportUnsupportedDunderAll]
