# Copyright the ricemath-interp authors. MIT OR Apache-2.0.
"""The public functions: one table, one factory, a few marshalling plans."""

from __future__ import annotations

import ctypes
import enum
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING, NamedTuple

from ._errors import check
from ._native import LIB, SCALARS, STRUCTS, Detail

if TYPE_CHECKING:
    from collections.abc import Callable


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


class _Ctx(NamedTuple):
    """Scalar type and name suffix (`""` or `"_f32"`) of one function."""

    scalar: type
    suffix: str

    def arr(self, values: object) -> ctypes.Array:
        """Copy `values` to a C array, or make a zeroed one when `values` is a length."""
        if isinstance(values, int):
            return (self.scalar * values)()
        return (self.scalar * len(values))(*values)

    def grid(self, a: dict) -> ctypes.Structure:
        """Build the grid descriptor from the arguments x, y and z."""
        x, y = a["x"], a["y"]
        grid = STRUCTS[self.suffix]["grid"]
        return grid(self.arr(x), len(x), self.arr(y), len(y), self.arr(a["z"]))


# A plan turns the bound arguments into the C arguments before `detail`, and a result function.
def _slopes(c: _Ctx, a: dict) -> tuple:
    n = len(a["x"])
    d = c.arr(n)
    return [c.arr(a["x"]), c.arr(a["y"]), n, d], lambda: list(d)


def _periodic(c: _Ctx, a: dict) -> tuple:
    n = len(a["x"])
    d = c.arr(n)
    return [c.arr(a["x"]), c.arr(a["y"]), n, c.arr(2 * n), d], lambda: list(d)


def _cubic(c: _Ctx, a: dict) -> tuple:
    end = a["end"]
    kind, left, right = (end, 0.0, 0.0) if isinstance(end, int) else end
    n = len(a["x"])
    d = c.arr(n)
    c_end = STRUCTS[c.suffix]["end"](int(kind), left, right)
    return [c.arr(a["x"]), c.arr(a["y"]), n, c_end, c.arr(n), d], lambda: list(d)


def _bilinear(c: _Ctx, a: dict) -> tuple:
    px, py = a["p"]
    out = c.arr(3)
    return [c.grid(a), px, py, int(a["extrapolate"]), out], lambda: Gradient(*out)


def _bicubic_slopes(c: _Ctx, a: dict) -> tuple:
    nx, ny = len(a["x"]), len(a["y"])
    slopes = c.arr(3 * nx * ny)
    return [c.grid(a), c.arr(3 * max(nx, ny)), slopes], lambda: list(slopes)


def _bicubic(c: _Ctx, a: dict) -> tuple:
    px, py = a["p"]
    out = c.arr(3)
    args = [c.grid(a), c.arr(a["slopes"]), px, py, int(a["extrapolate"]), out]
    return args, lambda: Gradient(*out)


def _check_grid(c: _Ctx, a: dict) -> tuple:
    return [c.arr(a["x"]), len(a["x"]), a["min_points"]], lambda: None


def _check_values(c: _Ctx, a: dict) -> tuple:
    return [c.arr(a["v"]), len(a["v"])], lambda: None


def _find_interval(c: _Ctx, a: dict) -> tuple:
    out = ctypes.c_size_t()
    return [c.arr(a["x"]), len(a["x"]), a["t"], ctypes.byref(out)], lambda: out.value


# name -> (parameter names, plan, one-line summary). Names follow the Rust functions, without the
# arguments that the C library does not take (`name`, `len`) and without the output buffers.
_TABLE: dict[str, tuple[tuple[str, ...], Callable[[_Ctx, dict], tuple], str]] = {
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
    ctx = _Ctx(SCALARS[suffix], suffix)
    cfunc = getattr(LIB, f"rm_interp_{base}{suffix}")
    signature = inspect.Signature(
        [
            inspect.Parameter(
                n,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                default=_DEFAULTS.get(n, inspect.Parameter.empty),
            )
            for n in names
        ],
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        c_args, result = plan(ctx, bound.arguments)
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
