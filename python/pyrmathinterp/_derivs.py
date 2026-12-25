# Copyright the ricemath-interp authors. MIT OR Apache-2.0.
"""Finite-difference weights, derivatives of sampled data and values with uncertainty (ctypes).

Each function exists for `double` and, with the suffix `_f32`, for `float`. NumPy arrays of the
right type that are C-contiguous go to the library without a copy; other sequences are copied into
a C array. A query point `xq` may be a number or a sequence: a sequence gives two lists (values,
uncertainties), and three for PCHIP and Akima (the third has the rule switches).
"""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING, Any, cast

from ._errors import check
from ._native import LIB, SCALARS, STRUCTS, Detail

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

try:  # NumPy is optional.
    import numpy as np
except ImportError:  # pragma: no cover
    np = None

_SIZE = ctypes.c_size_t
# name -> (parameters, result kind, one-line text). Parameter kinds: in (array), out (array),
# work (array), s (number), z (count), i (int32), end. Result kinds: unit, one, pair, flag, count.
_TABLE = """\
fd_weights | s:x0 in:nodes z:derivative_order out:out work:work | unit | Weights of the derivative
 of order derivative_order at x0 for the nodes: out has n_nodes values.
fd_weights_all_orders | s:x0 in:nodes z:max_order out:out | unit | Weights of all orders
 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
fd_stencil_uniform | z:derivative_order z:accuracy_order i:kind out:out | count | Weights of a
 standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of
 points.
derivative_sampled | in:x in:y z:derivative_order z:points out:out | unit | Derivative of sampled
 data at every sample: out has n_x values.
derivative_at | in:x in:y s:xq z:derivative_order z:points | one | Derivative of sampled data at
 xq (inside the data); out: 1 value.
derivative_sampled_u | in:x in:y in:u_y z:derivative_order z:points out:out out:out_u | unit |
 Derivative and its uncertainty at every sample: out and out_u have n_x values.
derivative_at_u | in:x in:y in:u_y s:xq z:derivative_order z:points | pair | Derivative and its
 uncertainty at xq; out: 2 values (value, uncertainty).
noise_gain | in:weights | one | Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
influence_weights_linear | in:x s:xq out:out | unit | Weights of the table values for linear
 interpolation at xq: out has n_x values.
influence_weights_cubic | in:x end:end s:xq out:out work:work | unit | Weights of the table values
 for the cubic spline at xq: out has n_x values; work needs 3*n_x.
linear_u | in:x in:y in:u_y s:xq | pair | Linear interpolation with uncertainty from independent
 u_y; out: 2 values (value, uncertainty).
linear_u_cov | in:x in:y in:cov s:xq | pair | Linear interpolation with uncertainty from a
 covariance matrix (n_x*n_x, row-major); out: 2 values.
linear_u_xq | in:x in:y in:u_y s:xq s:u_xq | pair | Linear interpolation with uncertainty of the
 table and of xq; out: 2 values.
covariance_between_linear | in:x in:u_y s:xq1 s:xq2 | one | Covariance of the linear values at xq1
 and xq2; out: 1 value.
cubic_u | in:x in:y in:u_y end:end s:xq work:work | pair | Cubic spline value with uncertainty;
 work needs 4*n_x; out: 2 values.
cubic_u_cov | in:x in:y in:cov end:end s:xq work:work | pair | Cubic spline value with uncertainty
 from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
cubic_u_xq | in:x in:y in:u_y end:end s:xq s:u_xq work:work | pair | Cubic spline value with
 uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
covariance_between_cubic | in:x in:u_y end:end s:xq1 s:xq2 work:work | one | Covariance of the
 cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
pchip_u | in:x in:y in:u_y s:xq work:work | flag | PCHIP value with uncertainty; work needs 3*n_x;
 out: 2 values; *rule_switch is 1 when the slope rule switches.
pchip_u_xq | in:x in:y in:u_y s:xq s:u_xq work:work | flag | PCHIP value with uncertainty of the
 table and of xq; out: 2 values; *rule_switch as for pchip_u.
akima_u | in:x in:y in:u_y s:xq work:work | flag | Akima value with uncertainty; work needs 3*n_x;
 out: 2 values; *rule_switch is 1 when the slope rule switches.
akima_u_xq | in:x in:y in:u_y s:xq s:u_xq work:work | flag | Akima value with uncertainty of the
 table and of xq; out: 2 values; *rule_switch as for akima_u.
"""
_ROWS = _TABLE.replace("\n ", " ").splitlines()  # a line that starts with a space continues the row
_SPEC = {f[0]: (f[1], f[2], f[3]) for f in (tuple(r.split(" | ")) for r in _ROWS)}
_WORK = {"fd_weights": 1, "influence_weights_cubic": 3, "covariance_between_cubic": 5}
_WORK.update(dict.fromkeys(("cubic_u", "cubic_u_cov", "cubic_u_xq"), 4))
_WORK.update(dict.fromkeys(("pchip_u", "pchip_u_xq", "akima_u", "akima_u_xq"), 3))


def _parse(name: str) -> tuple[list[tuple[str, str]], str, str]:
    text, ret, doc = _SPEC[name]
    return [tuple(p.split(":")) for p in text.split()], ret, doc  # type: ignore[misc]


def _out_len(name: str, n: int, args: dict[str, Any]) -> int:
    if name == "fd_weights_all_orders":
        return (args["max_order"] + 1) * n
    if name == "fd_stencil_uniform":
        return args["derivative_order"] + args["accuracy_order"] + 2
    return n


def _pack(
    scalar: type[ctypes.c_double | ctypes.c_float], values: Sequence[float]
) -> tuple[object, int, object]:
    """Return (pointer, length, keep-alive) for an input array without a copy when possible."""
    ptr = ctypes.POINTER(scalar)
    if np is not None and isinstance(values, np.ndarray):
        want = np.float64 if scalar is ctypes.c_double else np.float32
        arr = np.ascontiguousarray(values, dtype=want)  # no copy when the type and layout fit
        return arr.ctypes.data_as(ptr), int(arr.size), arr
    arr = (scalar * len(values))(*values)
    return ctypes.cast(arr, ptr), len(values), arr


def _end(suffix: str, end: int | tuple[int, float, float]) -> object:
    kind, left, right = (int(end), 0.0, 0.0) if isinstance(end, int) else end
    return STRUCTS[suffix]["end"](kind, left, right)


def _scalar_call(name: str, suffix: str, args: dict[str, Any]) -> object:
    params, ret, _ = _parse(name)
    scalar = SCALARS[suffix]
    packed = {p: _pack(scalar, args[p]) for k, p in params if k == "in"}
    n = next((v[1] for v in packed.values()), 0)
    bufs: dict[str, Any] = {}
    c_args: list[Any] = []
    for kind, pname in params:
        length = _out_len(name, n, args) if kind == "out" else _WORK.get(name, 1) * n
        if kind == "in":
            c_args += [packed[pname][0], packed[pname][1]]
        elif kind in ("out", "work"):
            bufs[pname] = (scalar * max(length, 1))()
            c_args += [bufs[pname], length]
        elif kind == "end":
            c_args.append(_end(suffix, args["end"]))
        else:
            c_args.append(args[pname] if kind == "s" else int(args[pname]))
    res, flag, count = (scalar * 2)(), ctypes.c_int32(), _SIZE()
    extra = {
        "one": [res],
        "pair": [res],
        "flag": [res, ctypes.byref(flag)],
        "count": [ctypes.byref(count)],
    }
    detail = Detail()
    check(
        getattr(LIB, f"rm_interp_{name}{suffix}")(
            *c_args, *extra.get(ret, []), ctypes.byref(detail)
        ),
        detail,
    )
    outs = [list(bufs[p])[: _out_len(name, n, args)] for k, p in params if k == "out"]
    results = {
        "one": lambda: res[0],
        "pair": lambda: (res[0], res[1]),
        "flag": lambda: (res[0], res[1], bool(flag.value)),
        "count": lambda: outs[0][: count.value],
        "unit": lambda: outs[0] if len(outs) == 1 else tuple(outs),
    }
    return results[ret]()


def _declare(name: str, suffix: str) -> None:
    params, ret, _ = _parse(name)
    scalar = SCALARS[suffix]
    ptr = ctypes.POINTER(scalar)
    kinds = {
        "in": [ptr, _SIZE],
        "out": [ptr, _SIZE],
        "work": [ptr, _SIZE],
        "s": [scalar],
        "z": [_SIZE],
        "i": [ctypes.c_int32],
        "end": [STRUCTS[suffix]["end"]],
    }
    types = [t for kind, _ in params for t in kinds[kind]]
    types += {
        "one": [ptr],
        "pair": [ptr],
        "flag": [ptr, ctypes.POINTER(ctypes.c_int32)],
        "count": [ctypes.POINTER(_SIZE)],
    }.get(ret, [])
    func = getattr(LIB, f"rm_interp_{name}{suffix}")
    func.restype = ctypes.c_int32
    func.argtypes = [*types, ctypes.POINTER(Detail)]


def _make(name: str, suffix: str) -> Callable[..., Any]:
    params, ret, text = _parse(name)
    _declare(name, suffix)
    names = [p for k, p in params if k not in ("out", "work")]
    many = "xq" in names and ret in ("pair", "flag")

    def function(*args: object, **kwargs: object) -> object:
        bound = {**dict(zip(names, args, strict=False)), **kwargs}
        if len(args) > len(names) or any(p not in bound for p in names):
            msg = f"{name} takes the arguments {', '.join(names)}"
            raise TypeError(msg)
        xq: Any = bound.get("xq", ())
        if not (many and hasattr(xq, "__len__")):
            return _scalar_call(name, suffix, bound)
        rows = [cast("Sequence[float]", _scalar_call(name, suffix, {**bound, "xq": q})) for q in xq]
        cols = [[r[i] for r in rows] for i in range(len(rows[0]) if rows else 2)]
        if np is not None and isinstance(xq, np.ndarray):
            return tuple(np.asarray(c) for c in cols)
        return tuple(cols)

    sig = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in names]
    )
    for key, value in (
        ("__signature__", sig),
        ("__name__", f"{name}{suffix}"),
        ("__doc__", text),
    ):
        setattr(function, key, value)
    return function


DERIVATIVE_FUNCTIONS: dict[str, Callable[..., Any]] = {}
for _name in _SPEC:
    DERIVATIVE_FUNCTIONS[_name] = _make(_name, "")
    DERIVATIVE_FUNCTIONS[f"{_name}_f32"] = _make(_name, "_f32")
