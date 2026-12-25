# Copyright the ricemath-interp authors. MIT OR Apache-2.0.
"""Finite-difference weights, derivatives of sampled data and values with uncertainty (ctypes).

Each function exists for `double` and, with the suffix `_f32`, for `float`. NumPy arrays of the right type
that are C-contiguous go to the library without a copy; other sequences are copied into a C array.
A query point `xq` may be a number or a sequence: a sequence gives two lists (values, uncertainties),
and three for PCHIP and Akima (the third has the rule switches).
"""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING, Any

from ._errors import check
from ._native import LIB, SCALARS, STRUCTS, Detail

if TYPE_CHECKING:
    from collections.abc import Callable

try:  # NumPy is optional.
    import numpy as _np
except ImportError:  # pragma: no cover
    _np = None

_SIZE = ctypes.c_size_t
# name -> (parameters, result kind, one-line text). Parameter kinds: in (array), out (array), work (array),
# s (number), z (count), i (int32), end. Result kinds: unit, one, pair, flag, count.
_SPEC: dict[str, tuple[tuple[tuple[str, str], ...], str, str]] = {
    "fd_weights": ((("s", "x0"), ("in", "nodes"), ("z", "derivative_order"), ("out", "out"), ("work", "work"),), "unit", 'Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.'),
    "fd_weights_all_orders": ((("s", "x0"), ("in", "nodes"), ("z", "max_order"), ("out", "out"),), "unit", 'Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.'),
    "fd_stencil_uniform": ((("z", "derivative_order"), ("z", "accuracy_order"), ("i", "kind"), ("out", "out"),), "count", 'Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points.'),
    "derivative_sampled": ((("in", "x"), ("in", "y"), ("z", "derivative_order"), ("z", "points"), ("out", "out"),), "unit", 'Derivative of sampled data at every sample: out has n_x values.'),
    "derivative_at": ((("in", "x"), ("in", "y"), ("s", "xq"), ("z", "derivative_order"), ("z", "points"),), "one", 'Derivative of sampled data at xq (inside the data); out: 1 value.'),
    "derivative_sampled_u": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("z", "derivative_order"), ("z", "points"), ("out", "out"), ("out", "out_u"),), "unit", 'Derivative and its uncertainty at every sample: out and out_u have n_x values.'),
    "derivative_at_u": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("s", "xq"), ("z", "derivative_order"), ("z", "points"),), "pair", 'Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).'),
    "noise_gain": ((("in", "weights"),), "one", 'Noise gain sqrt(sum w^2) of a weight table; out: 1 value.'),
    "influence_weights_linear": ((("in", "x"), ("s", "xq"), ("out", "out"),), "unit", 'Weights of the table values for linear interpolation at xq: out has n_x values.'),
    "influence_weights_cubic": ((("in", "x"), ("end", "end"), ("s", "xq"), ("out", "out"), ("work", "work"),), "unit", 'Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.'),
    "linear_u": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("s", "xq"),), "pair", 'Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).'),
    "linear_u_cov": ((("in", "x"), ("in", "y"), ("in", "cov"), ("s", "xq"),), "pair", 'Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.'),
    "linear_u_xq": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("s", "xq"), ("s", "u_xq"),), "pair", 'Linear interpolation with uncertainty of the table and of xq; out: 2 values.'),
    "covariance_between_linear": ((("in", "x"), ("in", "u_y"), ("s", "xq1"), ("s", "xq2"),), "one", 'Covariance of the linear values at xq1 and xq2; out: 1 value.'),
    "cubic_u": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("end", "end"), ("s", "xq"), ("work", "work"),), "pair", 'Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.'),
    "cubic_u_cov": ((("in", "x"), ("in", "y"), ("in", "cov"), ("end", "end"), ("s", "xq"), ("work", "work"),), "pair", 'Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.'),
    "cubic_u_xq": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("end", "end"), ("s", "xq"), ("s", "u_xq"), ("work", "work"),), "pair", 'Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.'),
    "covariance_between_cubic": ((("in", "x"), ("in", "u_y"), ("end", "end"), ("s", "xq1"), ("s", "xq2"), ("work", "work"),), "one", 'Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.'),
    "pchip_u": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("s", "xq"), ("work", "work"),), "flag", 'PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.'),
    "pchip_u_xq": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("s", "xq"), ("s", "u_xq"), ("work", "work"),), "flag", 'PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.'),
    "akima_u": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("s", "xq"), ("work", "work"),), "flag", 'Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.'),
    "akima_u_xq": ((("in", "x"), ("in", "y"), ("in", "u_y"), ("s", "xq"), ("s", "u_xq"), ("work", "work"),), "flag", 'Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.'),
}
_WORK = {
    "fd_weights": lambda n, a: n,
    "influence_weights_cubic": lambda n, a: 3 * n,
    "cubic_u": lambda n, a: 4 * n,
    "cubic_u_cov": lambda n, a: 4 * n,
    "cubic_u_xq": lambda n, a: 4 * n,
    "covariance_between_cubic": lambda n, a: 5 * n,
    "pchip_u": lambda n, a: 3 * n,
    "pchip_u_xq": lambda n, a: 3 * n,
    "akima_u": lambda n, a: 3 * n,
    "akima_u_xq": lambda n, a: 3 * n,
}
_OUT = {
    "fd_weights_all_orders": lambda n, a: (a["max_order"] + 1) * n,
    "fd_stencil_uniform": lambda n, a: a["derivative_order"] + a["accuracy_order"] + 2,
}


def _pack(ctx_scalar: type, values: Any) -> tuple[Any, int, Any]:
    """Return (pointer, length, keep-alive) for an input array without a copy when possible."""
    ptr = ctypes.POINTER(ctx_scalar)
    if _np is not None and isinstance(values, _np.ndarray):
        want = _np.float64 if ctx_scalar is ctypes.c_double else _np.float32
        arr = _np.ascontiguousarray(values, dtype=want)  # no copy when the type and layout fit
        return arr.ctypes.data_as(ptr), int(arr.size), arr
    arr = (ctx_scalar * len(values))(*values)
    return ctypes.cast(arr, ptr), len(values), arr


def _scalar_call(
    name: str, suffix: str, params: tuple[tuple[str, str], ...], ret: str, args: dict[str, Any]
) -> Any:
    scalar = SCALARS[suffix]
    func = getattr(LIB, f"rm_interp_{name}{suffix}")
    c_args: list[Any] = []
    keep: list[Any] = []
    n = 0
    outs: dict[str, Any] = {}
    packed = {}
    for kind, pname in params:
        if kind == "in":
            ptr, length, hold = _pack(scalar, args[pname])
            keep.append(hold)
            packed[pname] = (ptr, length)
            if not n:
                n = length
    for kind, pname in params:
        if kind == "in":
            c_args += list(packed[pname])
        elif kind == "out":
            length = n if name not in _OUT else _OUT[name](n, args)
            outs[pname] = (scalar * max(length, 1))()
            c_args += [outs[pname], length]
        elif kind == "work":
            length = _WORK[name](n, args)
            outs["work"] = (scalar * max(length, 1))()
            c_args += [outs["work"], length]
        elif kind == "end":
            kind_, left, right = (
                (int(args["end"]), 0.0, 0.0) if isinstance(args["end"], int) else args["end"]
            )
            c_args.append(STRUCTS[suffix]["end"](int(kind_), left, right))
        elif kind == "s":
            c_args.append(args[pname])
        else:
            c_args.append(int(args[pname]))
    res = (scalar * 2)()
    flag = ctypes.c_int32()
    count = _SIZE()
    if ret in ("pair", "flag", "one"):
        c_args.append(res)
    if ret == "flag":
        c_args.append(ctypes.byref(flag))
    if ret == "count":
        c_args.append(ctypes.byref(count))
    detail = Detail()
    check(func(*c_args, ctypes.byref(detail)), detail)
    out_names = [p for k, p in params if k == "out"]
    if ret == "one":
        return res[0]
    if ret == "pair":
        return (res[0], res[1])
    if ret == "flag":
        return (res[0], res[1], bool(flag.value))
    if ret == "count":
        return list(outs[out_names[0]])[: count.value]
    lists = [list(outs[o])[: _OUT[name](n, args) if name in _OUT else n] for o in out_names]
    return lists[0] if len(lists) == 1 else tuple(lists)


def _declare(name: str, suffix: str, params: tuple[tuple[str, str], ...], ret: str) -> None:
    scalar = SCALARS[suffix]
    ptr = ctypes.POINTER(scalar)
    types: list[Any] = []
    for kind, _ in params:
        if kind in ("in", "out", "work"):
            types += [ptr, _SIZE]
        elif kind == "s":
            types.append(scalar)
        elif kind == "z":
            types.append(_SIZE)
        elif kind == "i":
            types.append(ctypes.c_int32)
        else:
            types.append(STRUCTS[suffix]["end"])
    if ret in ("pair", "flag", "one"):
        types.append(ptr)
    if ret == "flag":
        types.append(ctypes.POINTER(ctypes.c_int32))
    if ret == "count":
        types.append(ctypes.POINTER(_SIZE))
    func = getattr(LIB, f"rm_interp_{name}{suffix}")
    func.restype = ctypes.c_int32
    func.argtypes = [*types, ctypes.POINTER(Detail)]


def _make(name: str, suffix: str) -> Callable[..., Any]:
    params, ret, text = _SPEC[name]
    _declare(name, suffix, params, ret)
    names = [p for k, p in params if k not in ("out", "work")]
    many = "xq" in names and ret in ("pair", "flag")

    def function(*args: Any, **kwargs: Any) -> Any:
        if len(args) > len(names):
            msg = f"{name} takes {len(names)} arguments"
            raise TypeError(msg)
        bound = dict(zip(names, args, strict=False))
        bound.update(kwargs)
        missing = [p for p in names if p not in bound]
        if missing:
            msg = f"{name} is missing {missing[0]}"
            raise TypeError(msg)
        xq = bound.get("xq")
        if many and hasattr(xq, "__len__"):
            rows = [_scalar_call(name, suffix, params, ret, {**bound, "xq": q}) for q in xq]
            cols = [[r[i] for r in rows] for i in range(len(rows[0]) if rows else 2)]
            if _np is not None and isinstance(xq, _np.ndarray):
                return tuple(_np.asarray(c) for c in cols)
            return tuple(cols)
        return _scalar_call(name, suffix, params, ret, bound)

    function.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in names]
    )
    function.__name__ = f"{name}{suffix}"
    function.__doc__ = text
    return function


DERIVATIVE_FUNCTIONS: dict[str, Callable[..., Any]] = {}
for _name in _SPEC:
    DERIVATIVE_FUNCTIONS[_name] = _make(_name, "")
    DERIVATIVE_FUNCTIONS[f"{_name}_f32"] = _make(_name, "_f32")
