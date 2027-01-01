"""Type dispatch over existing backends; all numerical work remains in the core."""

from __future__ import annotations

import ctypes
import inspect
import math
import sys
import typing
from collections.abc import Callable, Sequence
from fractions import Fraction
from functools import wraps

from ._number_forms_generated import PLANS


def _leaves(value):
    """Visit real inputs, including nested arrays, without importing numpy."""
    if value is None:
        return
    if isinstance(value, (str, bytes)):
        raise TypeError("real arguments must be numbers")
    if hasattr(value, "__iter__"):
        for item in value:
            yield from _leaves(item)
    else:
        yield value


def _real_values(name, value):
    """Exclude the kind tag of an end-condition tuple from its real inputs."""
    if name == "end":
        return value[1:] if isinstance(value, tuple) else None
    return value


def _is_float32(value):
    """Recognize the actual numpy scalar class only if numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _check_value(value, *, single):
    """Refuse bools, inexact integer conversions and finite f32 overflow."""
    numpy = sys.modules.get("numpy")
    if isinstance(value, bool) or numpy is not None and isinstance(value, numpy.bool_):
        raise TypeError("bool is not a real argument")
    if isinstance(value, int):
        rounded = float(value)
        if int(rounded) != value:
            raise ValueError("integer cannot be represented exactly as a float")
    if single and math.isfinite(float(value)) and abs(value) > (2 - 2**-23) * 2**127:
        raise OverflowError("real argument exceeds the f32 range")


class _Ratio(ctypes.Structure):
    """The C ABI ratio uses signed 64-bit numerator and denominator."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _ratio(value):
    """Convert a normalized Fraction without silently wrapping either integer."""
    value = Fraction(value)
    if not -(2**63) <= value.numerator < 2**63 or not 0 < value.denominator < 2**63:
        raise OverflowError("ratio is outside the signed 64-bit C range")
    return _Ratio(value.numerator, value.denominator)


def _integer(value):
    """Refuse integer narrowing at the signed 64-bit C boundary."""
    if not -(2**63) <= value < 2**63:
        raise OverflowError("integer is outside the signed 64-bit C range")
    return value


def _call_ratio(name, arguments):
    """Call one of the streaming C ratio forms with no core allocation."""
    from ._errors import check
    from ._native import LIB, Detail

    values = arguments["v" if name == "check_values" else "x"]
    integer = all(isinstance(value, int) for value in values) and (
        name != "find_interval" or isinstance(arguments["t"], int)
    )
    scalar, convert, suffix = (
        (ctypes.c_int64, _integer, "_i64") if integer else (_Ratio, _ratio, "_ratio")
    )
    array = (scalar * len(values))(*(convert(value) for value in values))
    function = getattr(LIB, "rm_interp_" + name + suffix)
    types = [ctypes.POINTER(scalar), ctypes.c_size_t]
    args = [array, len(values)]
    out = ctypes.c_size_t()
    if name == "check_grid":
        types.append(ctypes.c_size_t)
        args.append(arguments["min_points"])
    elif name == "find_interval":
        types.extend([scalar, ctypes.POINTER(ctypes.c_size_t)])
        args.extend([convert(arguments["t"]), ctypes.byref(out)])
    types.append(ctypes.POINTER(Detail))
    function.argtypes = types
    function.restype = ctypes.c_int32
    detail = Detail()
    code = function(*args, ctypes.byref(detail))
    check(code, detail)
    return out.value if name == "find_interval" else None


def _wrap(name, plain, single, real, forms, *, explicit=False):
    """Build one dispatcher while preserving the backend's public signature."""
    signature = inspect.signature(plain)

    @wraps(plain)
    def function(*args, **kwargs):
        bound = signature.bind(*args, **kwargs)
        # Inspect only supplied arguments; defaults must not change type selection.
        values = [
            item
            for key in real
            if key in bound.arguments
            for item in _leaves(_real_values(key, bound.arguments[key]))
        ]
        use_single = (
            explicit or bool(values) and all(_is_float32(value) for value in values)
        )
        for value in values:
            _check_value(value, single=use_single)
        has_fraction = any(isinstance(value, Fraction) for value in values)
        has_integer = any(isinstance(value, int) for value in values)
        has_float = any(
            isinstance(value, float) or _is_float32(value) for value in values
        )
        if (
            not explicit
            and not has_float
            and (has_fraction or has_integer)
            and "_ratio" in forms
        ):
            bound.apply_defaults()
            return _call_ratio(name, bound.arguments)
        if has_fraction and not has_float:
            raise TypeError("ratio form is not in the C library for " + name)
        if use_single and single is not None:
            return single(*args, **kwargs)
        return plain(*args, **kwargs)

    # String annotations belong to the original module, not the dispatcher module.
    if hasattr(plain, "__globals__"):
        function.__annotations__.update(
            typing.get_type_hints(
                plain,
                globalns={
                    **plain.__globals__,
                    "Sequence": Sequence,
                    "Callable": Callable,
                },
            )
        )
    return function


def _install(functions):
    """Install generated dispatch plans without changing the existing export names."""
    result = dict(functions)
    for name, (real, forms) in PLANS.items():
        if name not in functions or not real:
            continue
        plain = functions[name]
        single = functions.get(name + "_f32") if "_f32" in forms else None
        result[name] = _wrap(name, plain, single, real, forms)
        if single is not None:
            result[name + "_f32"] = _wrap(
                name, single, single, real, forms, explicit=True
            )
    return result
