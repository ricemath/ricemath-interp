# Copyright the ricemath-interp authors. MIT OR Apache-2.0.
"""Grids in 3 and more dimensions, and scattered points, over the C library (ctypes)."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING

from ._errors import check
from ._native import LIB, SCALARS, Detail
from ._types import Outside, RbfFit

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

_SIZE = ctypes.c_size_t
_I32 = ctypes.c_int32
_DETAIL = ctypes.POINTER(Detail)
_EMPTY = inspect.Parameter.empty


def _make_func(
    name: str,
    doc: str,
    params: Sequence[tuple[str, object]],
    impl: Callable[[dict], object],
) -> Callable[..., object]:
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, default=default)
            for p, default in params
        ],
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        return impl(bound.arguments)

    metadata = (
        ("__name__", name),
        ("__qualname__", name),
        ("__doc__", doc),
        ("__signature__", signature),
    )
    for attr, value in metadata:
        setattr(function, attr, value)
    return function


def _lens() -> None:
    for name, args in (
        ("tricubic_slopes_len", 3),
        ("rbf_coef_len", 3),
        ("rbf_work_len", 3),
    ):
        func = getattr(LIB, f"rm_interp_{name}")
        func.restype = _SIZE
        func.argtypes = ([_I32] if name.startswith("rbf") else []) + [_SIZE] * (
            args - (1 if name.startswith("rbf") else 0)
        )


_lens()


def _declare(suffix: str, base: str, kinds: str) -> Callable[..., int]:
    """Declare `rm_interp_<base><suffix>`.

    Kinds: p array, z size, T scalar, i int32, u uint32, l size array.
    """
    scalar = SCALARS[suffix]
    table = {
        "p": ctypes.POINTER(scalar),
        "z": _SIZE,
        "T": scalar,
        "i": _I32,
        "u": ctypes.c_uint32,
        "l": ctypes.POINTER(_SIZE),
    }
    func = getattr(LIB, f"rm_interp_{base}{suffix}")
    func.restype = _I32
    func.argtypes = [table[k] for k in kinds] + [_DETAIL]
    return func


def _run(cfunc: Callable[..., int], args: list) -> None:
    detail = Detail()
    check(cfunc(*args, ctypes.byref(detail)), detail)


def _arr(
    scalar: type[ctypes.c_double | ctypes.c_float], values: int | Sequence[float]
) -> ctypes.Array:
    if isinstance(values, int):
        return (scalar * values)()
    return (scalar * len(values))(*values)


def _finish(
    funcs: Sequence[Callable[..., object]], suffix: str
) -> dict[str, Callable[..., object]]:
    result: dict[str, Callable[..., object]] = {}
    for f in funcs:
        f.__name__ += suffix
        f.__doc__ = (f.__doc__ or "") + (" Single precision." if suffix else "")
        result[f.__name__] = f
    return result


def _build_nd(suffix: str) -> dict[str, Callable[..., object]]:
    scalar = SCALARS[suffix]

    def arr(values: int | Sequence[float]) -> ctypes.Array:
        return _arr(scalar, values)

    def axes_args(axes: Sequence[Sequence[float]]) -> tuple[ctypes.Array, ctypes.Array]:
        flat = [v for axis in axes for v in axis]
        return arr(flat), (_SIZE * len(axes))(*[len(a) for a in axes])

    def point_value(cfunc: Callable[..., int]) -> Callable[..., float]:
        def call(
            axes: Sequence[Sequence[float]],
            z: Sequence[float],
            p: Sequence[float],
            outside: int = Outside.ERROR,
        ) -> float:
            flat, lens = axes_args(axes)
            out = arr(1)
            _run(
                cfunc,
                [flat, lens, len(axes), arr(z), len(z), arr(p), len(p), int(outside), out],
            )
            return out[0]

        return call

    grad_c = _declare(suffix, "linear_nd_grad", "plzpzpzippz")
    linear_nd = point_value(_declare(suffix, "linear_nd", "plzpzpzip"))
    linear_nd.__name__ = "linear_nd"
    linear_nd.__doc__ = (
        "Return the multilinear value at `p` on a grid of 1 to 8 axes (last axis fastest in `z`)."
    )
    nearest_nd = point_value(_declare(suffix, "nearest_nd", "plzpzpzip"))
    nearest_nd.__name__ = "nearest_nd"
    nearest_nd.__doc__ = "Return the value of the grid knot nearest to `p`."

    def linear_nd_grad(
        axes: Sequence[Sequence[float]],
        z: Sequence[float],
        p: Sequence[float],
        outside: int = Outside.ERROR,
    ) -> tuple[float, list[float]]:
        """Return the multilinear value at `p` and its partial derivative along each axis."""
        flat, lens = axes_args(axes)
        out, grad = arr(1), arr(len(axes))
        _run(
            grad_c,
            [
                flat,
                lens,
                len(axes),
                arr(z),
                len(z),
                arr(p),
                len(p),
                int(outside),
                out,
                grad,
                len(grad),
            ],
        )
        return out[0], list(grad)

    funcs = (linear_nd, linear_nd_grad, nearest_nd)
    return _finish(funcs, suffix)


def _build_cubic(suffix: str) -> dict[str, Callable[..., object]]:
    scalar = SCALARS[suffix]

    def arr(values: int | Sequence[float]) -> ctypes.Array:
        return _arr(scalar, values)

    lin3_c = _declare(suffix, "linear3", "pzpzpzpzpip")
    slopes_c = _declare(suffix, "tricubic_slopes", "pzpzpzpzpzpz")
    cubic_c = _declare(suffix, "tricubic", "pzpzpzpzpzpip")

    def _linear3(a: dict) -> list[float]:
        x, y, w, z, p = a["x"], a["y"], a["w"], a["z"], a["p"]
        out = arr(4)
        _run(
            lin3_c,
            [
                arr(x),
                len(x),
                arr(y),
                len(y),
                arr(w),
                len(w),
                arr(z),
                len(z),
                arr(p),
                int(a["outside"]),
                out,
            ],
        )
        return list(out)

    linear3 = _make_func(
        "linear3",
        "Return value, d/dx, d/dy and d/dw of the trilinear interpolant at `p`.",
        (
            ("x", _EMPTY),
            ("y", _EMPTY),
            ("w", _EMPTY),
            ("z", _EMPTY),
            ("p", _EMPTY),
            ("outside", Outside.ERROR),
        ),
        _linear3,
    )

    def tricubic_slopes(
        x: Sequence[float],
        y: Sequence[float],
        w: Sequence[float],
        z: Sequence[float],
    ) -> list[float]:
        """Return the 7 blocks of slopes that `tricubic` needs (7 nx ny nw values)."""
        n = int(LIB.rm_interp_tricubic_slopes_len(len(x), len(y), len(w)))
        out = arr(n)
        work = arr(3 * max(len(x), len(y), len(w), 1))
        _run(
            slopes_c,
            [
                arr(x),
                len(x),
                arr(y),
                len(y),
                arr(w),
                len(w),
                arr(z),
                len(z),
                work,
                len(work),
                out,
                n,
            ],
        )
        return list(out)

    def _tricubic(a: dict) -> list[float]:
        x, y, w, z, slopes, p = a["x"], a["y"], a["w"], a["z"], a["slopes"], a["p"]
        out = arr(4)
        _run(
            cubic_c,
            [
                arr(x),
                len(x),
                arr(y),
                len(y),
                arr(w),
                len(w),
                arr(z),
                len(z),
                arr(slopes),
                len(slopes),
                arr(p),
                int(a["outside"]),
                out,
            ],
        )
        return list(out)

    tricubic = _make_func(
        "tricubic",
        "Return value, d/dx, d/dy and d/dw of the tricubic interpolant at `p`.",
        (
            ("x", _EMPTY),
            ("y", _EMPTY),
            ("w", _EMPTY),
            ("z", _EMPTY),
            ("slopes", _EMPTY),
            ("p", _EMPTY),
            ("outside", Outside.ERROR),
        ),
        _tricubic,
    )

    funcs = (linear3, tricubic_slopes, tricubic)
    return _finish(funcs, suffix)


def _build_scattered(suffix: str) -> dict[str, Callable[..., object]]:
    scalar = SCALARS[suffix]

    def arr(values: int | Sequence[float]) -> ctypes.Array:
        return _arr(scalar, values)

    fit_c = _declare(suffix, "rbf_fit", "izppzTTpzpzp")
    val_c = _declare(suffix, "rbf_value", "izpzpzTpp")
    idw_c = _declare(suffix, "idw_value", "zppzupp")

    def _rbf_fit(a: dict) -> RbfFit:
        kernel, dim, pts, y = a["kernel"], a["dim"], a["pts"], a["y"]
        n = len(y)
        nc = int(LIB.rm_interp_rbf_coef_len(int(kernel), dim, n))
        nw = int(LIB.rm_interp_rbf_work_len(int(kernel), dim, n))
        if nc >= 2**48 or nw >= 2**48:
            msg = "kernel must be 0 to 3 and the number of points must fit in memory"
            raise ValueError(msg)
        coef, cond = arr(nc), arr(1)
        _run(
            fit_c,
            [
                int(kernel),
                dim,
                arr(pts),
                arr(y),
                n,
                a["shape"],
                a["smoothing"],
                arr(nw),
                nw,
                coef,
                nc,
                cond,
            ],
        )
        return RbfFit(list(coef), cond[0])

    rbf_fit = _make_func(
        "rbf_fit",
        "Fit a radial basis function surface; `pts` holds the points one after the other.",
        (
            ("kernel", _EMPTY),
            ("dim", _EMPTY),
            ("pts", _EMPTY),
            ("y", _EMPTY),
            ("shape", 1.0),
            ("smoothing", 0.0),
        ),
        _rbf_fit,
    )

    def _rbf_value(a: dict) -> float:
        kernel, dim, pts, coef = a["kernel"], a["dim"], a["pts"], a["coef"]
        out = arr(1)
        n = len(pts) // dim if dim > 0 else 0
        _run(
            val_c,
            [int(kernel), dim, arr(pts), n, arr(coef), len(coef), a["shape"], arr(a["p"]), out],
        )
        return out[0]

    rbf_value = _make_func(
        "rbf_value",
        "Return the value of a fitted surface at `p`.",
        (
            ("kernel", _EMPTY),
            ("dim", _EMPTY),
            ("pts", _EMPTY),
            ("coef", _EMPTY),
            ("shape", _EMPTY),
            ("p", _EMPTY),
        ),
        _rbf_value,
    )

    def idw_value(
        dim: int,
        pts: Sequence[float],
        y: Sequence[float],
        power: int,
        p: Sequence[float],
    ) -> float:
        """Return the inverse-distance-weighted value at `p`."""
        out = arr(1)
        _run(idw_c, [dim, arr(pts), arr(y), len(y), power, arr(p), out])
        return out[0]

    return _finish((rbf_fit, rbf_value, idw_value), suffix)


def _build(suffix: str) -> dict[str, Callable[..., object]]:
    return {**_build_nd(suffix), **_build_cubic(suffix), **_build_scattered(suffix)}


GRID_FUNCTIONS: dict[str, Callable[..., object]] = {}
for _suffix in SCALARS:
    GRID_FUNCTIONS.update(_build(_suffix))
