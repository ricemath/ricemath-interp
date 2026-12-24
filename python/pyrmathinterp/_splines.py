# Copyright the ricemath-interp authors. MIT OR Apache-2.0.
"""B-splines and smoothing splines over the C library (ctypes), double and `_f32` variants."""

from __future__ import annotations

import ctypes
from typing import TYPE_CHECKING, Any, NamedTuple

from ._errors import check
from ._native import LIB, SCALARS, Detail

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

_SIZE = ctypes.c_size_t
_I32 = ctypes.c_int32
_DETAIL = ctypes.POINTER(Detail)
_MAX_DEGREE = 7


class SmoothingFit(NamedTuple):
    """Fit and slopes at the data points, with lambda, equivalent degrees of freedom and sse."""

    fit: list[float]
    slopes: list[float]
    lam: float
    edf: float
    sse: float


class _Ctx:
    """Scalar type and name suffix of one precision."""

    def __init__(self, suffix: str) -> None:
        self.suffix = suffix
        self.scalar = SCALARS[suffix]
        self.ptr = ctypes.POINTER(self.scalar)

    def arr(self, values: int | Sequence[float]) -> Any:  # noqa: ANN401
        if isinstance(values, int):
            return (self.scalar * values)()
        return (self.scalar * len(values))(*values)


def _run(cfunc: Callable[..., int], args: list) -> None:
    detail = Detail()
    check(cfunc(*args, ctypes.byref(detail)), detail)


def _declare(ctx: _Ctx, base: str, kinds: str) -> Callable[..., int]:
    """Declare `rm_interp_<base><suffix>`. Kinds: p array, z size, T scalar, i int32, s size_t out."""
    table = {"p": ctx.ptr, "z": _SIZE, "T": ctx.scalar, "i": _I32, "s": ctypes.POINTER(_SIZE)}
    func = getattr(LIB, f"rm_interp_{base}{ctx.suffix}")
    func.restype = _I32
    func.argtypes = [table[k] for k in kinds] + [_DETAIL]
    return func


def _build(suffix: str) -> dict[str, Callable[..., object]]:
    ctx = _Ctx(suffix)
    arr = ctx.arr
    work_len = LIB.rm_interp_bspline_work_len
    work_len.restype = _SIZE
    work_len.argtypes = [_SIZE, _SIZE]
    sm_work_len = LIB.rm_interp_smoothing_spline_work_len
    sm_work_len.restype = _SIZE
    sm_work_len.argtypes = [_SIZE]

    basis_c = _declare(ctx, "bspline_basis", "pzzTpzs")
    derivs_c = _declare(ctx, "bspline_basis_derivs", "pzzTzpzs")
    value_c = _declare(ctx, "bspline_value", "pzpzzTp")
    deriv_c = _declare(ctx, "bspline_derivative", "pzpzzTzip")
    integral_c = _declare(ctx, "bspline_integral", "pzpzzTTp")
    insert_c = _declare(ctx, "bspline_insert_knot", "pzpzzTpzpz")
    knots_c = _declare(ctx, "bspline_interpolate_knots", "pzppzzpzpz")
    interp_c = _declare(ctx, "bspline_interpolate", "ppzzpzpzpz")
    end_c = _declare(ctx, "bspline_interpolate_end", "ppzzippzpzpzpz")
    lsq_c = _declare(ctx, "bspline_least_squares", "pzppzzpzpz")
    smooth_c = {
        name: _declare(ctx, f"smoothing_spline_{name}", "pppzTpppzp")
        for name in ("lambda", "sse", "gcv")
    }

    def bspline_basis(t: Sequence[float], k: int, x: float) -> tuple[list[float], int]:
        """Return the k + 1 basis values at `x` and the span index."""
        out, span = arr(k + 1 if k >= 0 else 0), _SIZE()
        _run(basis_c, [arr(t), len(t), k, x, out, len(out), ctypes.byref(span)])
        return list(out), span.value

    def bspline_basis_derivs(
        t: Sequence[float], k: int, x: float, order: int
    ) -> tuple[list[float], int]:
        """Return the basis values and derivatives of orders 0 to `order` (row-major) and the span."""
        out, span = arr((order + 1) * (k + 1)), _SIZE()
        _run(derivs_c, [arr(t), len(t), k, x, order, out, len(out), ctypes.byref(span)])
        return list(out), span.value

    def bspline_value(t: Sequence[float], c: Sequence[float], k: int, x: float) -> float:
        """Return the value of the spline at `x`."""
        out = arr(1)
        _run(value_c, [arr(t), len(t), arr(c), len(c), k, x, out])
        return out[0]

    def bspline_derivative(
        t: Sequence[float], c: Sequence[float], k: int, x: float, order: int, extrapolate: int = 0
    ) -> float:
        """Return the derivative of the given order at `x`."""
        out = arr(1)
        _run(deriv_c, [arr(t), len(t), arr(c), len(c), k, x, order, int(extrapolate), out])
        return out[0]

    def bspline_integral(
        t: Sequence[float], c: Sequence[float], k: int, a: float, b: float
    ) -> float:
        """Return the integral of the spline from `a` to `b`."""
        out = arr(1)
        _run(integral_c, [arr(t), len(t), arr(c), len(c), k, a, b, out])
        return out[0]

    def bspline_insert_knot(
        t: Sequence[float], c: Sequence[float], k: int, x: float
    ) -> tuple[list[float], list[float]]:
        """Insert the knot `x`; return the new knots and coefficients."""
        t_out, c_out = arr(len(t) + 1), arr(len(c) + 1)
        _run(insert_c, [arr(t), len(t), arr(c), len(c), k, x, t_out, len(t_out), c_out, len(c_out)])
        return list(t_out), list(c_out)

    def bspline_interpolate_knots(
        t: Sequence[float], x: Sequence[float], y: Sequence[float], k: int
    ) -> list[float]:
        """Return the coefficients of the spline on the knots `t` through the points."""
        nc = max(len(t) - k - 1, 0)
        c, work = arr(nc), arr(int(work_len(nc, k)))
        n = len(x)
        _run(knots_c, [arr(t), len(t), arr(x), arr(y), n, k, c, nc, work, len(work)])
        return list(c)

    def bspline_interpolate(
        x: Sequence[float], y: Sequence[float], k: int
    ) -> tuple[list[float], list[float]]:
        """Interpolate with not-a-knot knots; return knots and coefficients."""
        n = len(x)
        t, c, work = arr(n + k + 1), arr(n), arr(int(work_len(n, k)))
        _run(interp_c, [arr(x), arr(y), n, k, t, len(t), c, n, work, len(work)])
        return list(t), list(c)

    def bspline_interpolate_end(
        x: Sequence[float],
        y: Sequence[float],
        k: int,
        end: int = 0,
        left: Sequence[float] = (),
        right: Sequence[float] = (),
    ) -> tuple[list[float], list[float]]:
        """Interpolate with end 0 not-a-knot, 1 natural or 2 clamped (odd k)."""
        n = len(x)
        nc, nt = (n, n + k + 1) if end == 0 else (n + k - 1, n + 2 * k)
        nc, nt = max(nc, 0), max(nt, 0)
        t, c, work = arr(nt), arr(nc), arr(int(work_len(nc, k)))
        lp = arr(left) if len(left) else None
        rp = arr(right) if len(right) else None
        _run(end_c, [arr(x), arr(y), n, k, int(end), lp, rp, len(left), t, nt, c, nc, work, len(work)])
        return list(t), list(c)

    def bspline_least_squares(
        t: Sequence[float], x: Sequence[float], y: Sequence[float], k: int
    ) -> list[float]:
        """Return the least-squares coefficients on the knots `t`."""
        nc = max(len(t) - k - 1, 0)
        c, work = arr(nc), arr(int(work_len(nc, k)))
        _run(lsq_c, [arr(t), len(t), arr(x), arr(y), len(x), k, c, nc, work, len(work)])
        return list(c)

    def _smoothing(name: str) -> Callable[..., SmoothingFit]:
        cfunc = smooth_c[name]

        def run(
            x: Sequence[float], y: Sequence[float], w: Sequence[float] | None, param: float
        ) -> SmoothingFit:
            n = len(x)
            fit, slopes, info = arr(n), arr(n), arr(3)
            work = arr(int(sm_work_len(n)))
            wp = None if w is None else arr(w)
            _run(cfunc, [arr(x), arr(y), wp, n, param, fit, slopes, work, len(work), info])
            return SmoothingFit(list(fit), list(slopes), info[0], info[1], info[2])

        return run

    s_lambda, s_sse, s_gcv = _smoothing("lambda"), _smoothing("sse"), _smoothing("gcv")

    def smoothing_spline_lambda(
        x: Sequence[float], y: Sequence[float], lam: float, w: Sequence[float] | None = None
    ) -> SmoothingFit:
        """Fit a smoothing spline with the penalty `lam`."""
        return s_lambda(x, y, w, lam)

    def smoothing_spline_sse(
        x: Sequence[float], y: Sequence[float], target: float, w: Sequence[float] | None = None
    ) -> SmoothingFit:
        """Fit a smoothing spline whose weighted squared error is `target`."""
        return s_sse(x, y, w, target)

    def smoothing_spline_gcv(
        x: Sequence[float], y: Sequence[float], w: Sequence[float] | None = None
    ) -> SmoothingFit:
        """Fit a smoothing spline with lambda from generalized cross-validation."""
        return s_gcv(x, y, w, 0.0)

    funcs = (
        bspline_basis,
        bspline_basis_derivs,
        bspline_value,
        bspline_derivative,
        bspline_integral,
        bspline_insert_knot,
        bspline_interpolate_knots,
        bspline_interpolate,
        bspline_interpolate_end,
        bspline_least_squares,
        smoothing_spline_lambda,
        smoothing_spline_sse,
        smoothing_spline_gcv,
    )
    result: dict[str, Callable[..., object]] = {}
    for f in funcs:
        f.__name__ = f.__qualname__ = f.__name__ + suffix
        if suffix:
            f.__doc__ = (f.__doc__ or "") + " Single precision."
        result[f.__name__] = f
    return result


SPLINE_FUNCTIONS: dict[str, Callable[..., object]] = {}
for _suffix in SCALARS:
    SPLINE_FUNCTIONS.update(_build(_suffix))
