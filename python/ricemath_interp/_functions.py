"""The public functions: one table, one factory, a few marshalling plans."""

from __future__ import annotations

import ctypes
import enum
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ._errors import check
from ._native import LIB, SCALARS, STRUCTS, Detail

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


class Extrapolate(enum.IntEnum):
    """Rule for a query outside the grid."""

    ERROR = 0
    END_PIECE = 1


class EndKind(enum.IntEnum):
    """End condition of a cubic spline."""

    NOT_A_KNOT = 0
    NATURAL = 1
    CLAMPED = 2
    SECOND_DERIVATIVE = 3


@dataclass(frozen=True)
class Gradient:
    """Value of a 2-D interpolant and its two partial derivatives."""

    value: float
    dx: float
    dy: float


def _arr(scalar: type, values: Sequence[float] | int) -> ctypes.Array[ctypes.c_double]:
    """Copy `values` to a C array, or make a zeroed one of that length."""
    if isinstance(values, int):
        return (scalar * values)()
    return (scalar * len(values))(*values)


def _slopes(scalar: type, _: str, x: Sequence[float], y: Sequence[float]) -> tuple:
    d = _arr(scalar, len(x))
    return [_arr(scalar, x), _arr(scalar, y), len(x), d], lambda: list(d)


def _periodic(scalar: type, _: str, x: Sequence[float], y: Sequence[float]) -> tuple:
    d = _arr(scalar, len(x))
    args = [_arr(scalar, x), _arr(scalar, y), len(x), _arr(scalar, 2 * len(x)), d]
    return args, lambda: list(d)


def _cubic(scalar: type, suffix: str, x: Sequence[float], y: Sequence[float], end: object) -> tuple:
    kind, left, right = (end, 0.0, 0.0) if isinstance(end, int) else end
    d = _arr(scalar, len(x))
    c_end = STRUCTS[suffix]["end"](int(kind), left, right)
    args = [_arr(scalar, x), _arr(scalar, y), len(x), c_end, _arr(scalar, len(x)), d]
    return args, lambda: list(d)


def _grid(
    scalar: type, suffix: str, x: Sequence[float], y: Sequence[float], z: Sequence[float]
) -> ctypes.Structure:
    grid = STRUCTS[suffix]["grid"]
    return grid(_arr(scalar, x), len(x), _arr(scalar, y), len(y), _arr(scalar, z))


def _bilinear(
    scalar: type,
    suffix: str,
    x: Sequence[float],
    y: Sequence[float],
    z: Sequence[float],
    p: Sequence[float],
    extrapolate: int,
) -> tuple:
    out = _arr(scalar, 3)
    args = [_grid(scalar, suffix, x, y, z), p[0], p[1], int(extrapolate), out]
    return args, lambda: Gradient(*out)


def _bicubic_slopes(
    scalar: type, suffix: str, x: Sequence[float], y: Sequence[float], z: Sequence[float]
) -> tuple:
    slopes = _arr(scalar, 3 * len(x) * len(y))
    args = [_grid(scalar, suffix, x, y, z), _arr(scalar, 3 * max(len(x), len(y))), slopes]
    return args, lambda: list(slopes)


def _bicubic(
    scalar: type,
    suffix: str,
    x: Sequence[float],
    y: Sequence[float],
    z: Sequence[float],
    slopes: Sequence[float],
    p: Sequence[float],
    extrapolate: int,
) -> tuple:
    out = _arr(scalar, 3)
    args = [_grid(scalar, suffix, x, y, z), _arr(scalar, slopes), p[0], p[1], int(extrapolate), out]
    return args, lambda: Gradient(*out)


def _check_grid(scalar: type, _: str, x: Sequence[float], min_points: int) -> tuple:
    return [_arr(scalar, x), len(x), min_points], lambda: None


def _check_values(scalar: type, _: str, v: Sequence[float]) -> tuple:
    return [_arr(scalar, v), len(v)], lambda: None


def _find_interval(scalar: type, _: str, x: Sequence[float], t: float) -> tuple:
    out = ctypes.c_size_t()
    return [_arr(scalar, x), len(x), t, ctypes.byref(out)], lambda: out.value


# name -> (parameter names, plan, one-line summary). Names follow the Rust functions, without the
# arguments that the C library does not take (`name`, `len`) and without the output buffers.
_TABLE: dict[str, tuple[tuple[str, ...], Callable[..., tuple], str]] = {
    "check_grid": (("x", "min_points"), _check_grid, "Check a strictly increasing finite grid."),
    "check_values": (("v",), _check_values, "Check that every value is finite."),
    "find_interval": (("x", "t"), _find_interval, "Return the index of the interval of `t`."),
    "akima_slopes": (("x", "y"), _slopes, "Return the Akima slopes."),
    "makima_slopes": (("x", "y"), _slopes, "Return the modified Akima slopes."),
    "pchip_slopes": (("x", "y"), _slopes, "Return the PCHIP slopes."),
    "periodic_spline_slopes": (("x", "y"), _periodic, "Return periodic cubic spline slopes."),
    "cubic_spline_slopes": (("x", "y", "end"), _cubic, "Return cubic spline slopes."),
    "bilinear": (
        ("x", "y", "z", "p", "extrapolate"),
        _bilinear,
        "Evaluate a bilinear surface at `p` and return a `Gradient`.",
    ),
    "bicubic_slopes": (
        ("x", "y", "z"),
        _bicubic_slopes,
        "Return the zx, zy and zxy blocks of a bicubic surface.",
    ),
    "bicubic": (
        ("x", "y", "z", "slopes", "p", "extrapolate"),
        _bicubic,
        "Evaluate a bicubic surface at `p` and return a `Gradient`.",
    ),
}
_DEFAULTS = {"extrapolate": Extrapolate.ERROR}


def _make(base: str, suffix: str) -> Callable[..., object]:
    """Build one public function from its table row."""
    names, plan, summary = _TABLE[base]
    scalar = SCALARS[suffix]
    cfunc = getattr(LIB, f"rm_interp_{base}{suffix}")
    signature = inspect.Signature(
        [
            inspect.Parameter(
                n,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                default=_DEFAULTS.get(n, inspect.Parameter.empty),
            )
            for n in names
        ]
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        c_args, result = plan(scalar, suffix, *bound.args)
        detail = Detail()
        code = cfunc(*c_args, ctypes.byref(detail))
        check(code, detail)
        return result()

    function.__name__ = function.__qualname__ = base + suffix
    function.__doc__ = summary + (" Single precision." if suffix else "")
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


FUNCTIONS: dict[str, Callable[..., object]] = {
    base + suffix: _make(base, suffix) for base in _TABLE for suffix in SCALARS
}
