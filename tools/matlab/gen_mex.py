"""Generate the MATLAB/Octave gateway table and wrappers from the C header.

Writes matlab/generated/. `--check` regenerates in memory and fails with a diff;
`--list` prints the bound functions; `--list-skipped` prints the others.
"""

import difflib
import re
import sys
import textwrap
from collections.abc import Mapping, Sequence
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_interp.h"
OUT = ROOT / "matlab/generated"
COPY = "Copyright (c) 2026 Kevin J. Rice"
KINDS = (
    "too_few_points not_increasing not_finite length_mismatch buffer_too_short "
    "invalid_input outside_grid out_of_range null_pointer panic unknown_error"
)
DOC = {
    "x": "x    real vector, strictly increasing grid (unit of the abscissa).",
    "y": "y    real vector, values at x (same length as x; for a grid: second axis).",
    "d": "d    real vector, slopes at x (same length as x).",
    "v": "v    real vector of values.",
    "z": "z    real matrix, numel(x)-by-numel(y), z(i,j) at (x(i), y(j)).",
    "t": "t    real array, query points (unit of x); the result keeps its size.",
    "a": "a    real array, lower limit (unit of x).",
    "b": "b    real array, upper limit (unit of x).",
    "px": "px   real array, first query coordinate (unit of x).",
    "py": "py   real array, second query coordinate (unit of y); size of px or scalar.",
    "min_points": "min_points  real scalar, least number of points (count).",
}
EXT = "extrapolate  0 (default): error outside the grid; 1: evaluate the end piece."
# name: (what, arrays, scalars, has_ext, outputs, call kind, text)
SPEC = {
    "check_grid": (
        "Check a grid",
        "x",
        "min_points",
        0,
        [],
        "check_grid",
        "Throws when the grid is not valid; returns true otherwise.",
    ),
    "check_values": (
        "Check that all values are finite",
        "v",
        "",
        0,
        [],
        "check_values",
        "Throws when a value is not finite; returns true otherwise.",
    ),
    "find_interval": (
        "Find the interval of a point",
        "x",
        "t",
        0,
        ["index"],
        "find",
        "Result: zero-based interval index (as the C library gives it).",
    ),
    "linear_eval": (
        "Evaluate a linear interpolant",
        "x y",
        "t",
        1,
        ["value", "derivative"],
        "curve",
        "Result: struct, size of t.",
    ),
    "linear_integral": (
        "Integrate a linear interpolant",
        "x y",
        "a b",
        1,
        ["integral"],
        "curve",
        "Result: integral from a to b.",
    ),
    "cubic_eval": (
        "Evaluate a cubic Hermite interpolant",
        "x y d",
        "t",
        1,
        ["value", "first_derivative", "second_derivative"],
        "curve",
        "Result: struct, size of t.",
    ),
    "cubic_integral": (
        "Integrate a cubic Hermite interpolant",
        "x y d",
        "a b",
        1,
        ["integral"],
        "curve",
        "Result: integral from a to b.",
    ),
    "bilinear": (
        "Evaluate a bilinear grid interpolant",
        "x y z",
        "px py",
        1,
        ["value", "dz_dx", "dz_dy"],
        "grid",
        "Result: struct, size of px.",
    ),
}
DOC.update(
    {
        "slopes": "slopes  real vector, 3*numel(x)*numel(y), row-major zx, zy, zxy blocks.",
        "kind": ("kind  scalar end code: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative."),
        "left": "left  scalar left endpoint slope or second derivative (codes 2 or 3).",
        "right": "right  scalar right endpoint slope or second derivative (codes 2 or 3).",
    }
)
for _name in (
    "akima_slopes",
    "makima_slopes",
    "pchip_slopes",
    "periodic_spline_slopes",
    "cubic_spline_slopes",
):
    SPEC[_name] = (
        "Compute " + _name.replace("_", " "),
        "x y",
        "kind left right" if _name == "cubic_spline_slopes" else "",
        0,
        ["slopes"],
        "slopes",
        "Result: column vector, numel(x) elements.",
    )
SPEC["bicubic_slopes"] = (
    "Compute bicubic grid slopes",
    "x y z",
    "",
    0,
    ["slopes"],
    "grid_slopes",
    "Result: column vector of row-major zx, zy, zxy blocks.",
)
SPEC["bicubic"] = (
    "Evaluate a bicubic grid interpolant",
    "x y z slopes",
    "px py",
    1,
    ["value", "dz_dx", "dz_dy"],
    "grid",
    "Result: struct, size of px.",
)
for _name, _arrays in (("linear_values_sorted", "x y t"), ("cubic_values_sorted", "x y d t")):
    SPEC[_name] = (
        "Evaluate sorted query points",
        _arrays,
        "",
        1,
        ["values"],
        "batch",
        "Result: column vector, numel(t) elements; t must be nondecreasing.",
    )
PRE = {
    "grid": (
        "  if numel(z) == numel(x) * numel(y) && ~isequal(size(z), [numel(x), numel(y)])\n"
        "    error('ricemath:interp:length_mismatch', 'z must be numel(x)-by-numel(y)');\n"
        "  end\n  z = z.';\n"
    )
}


# Spline functions: name -> (summary, [(parameter, default or None, help)], call order,
# result text).
# The adapter code is in matlab/src/mex_splines.h. Weights and end values are optional.
_T = "t    real vector, knots, not decreasing; n coefficients need n + k + 1 knots."
_C = "c    real vector, coefficients."
_K = "k    degree, a whole number from 0 to 7."
_X = "x    real scalar, the point (inside the knots)."
_XY = "x, y  real vectors, the data points (same length)."
_SW = "w    real vector of weights, or [] (default) for unit weights."
SPLINES = {
    "bspline_basis": (
        "Basis functions of a B-spline",
        [("t", None, _T), ("k", None, _K), ("x", None, _X)],
        "t k x",
        "Result: struct with values (k+1 basis values) and span (zero-based span index).",
    ),
    "bspline_basis_derivs": (
        "Basis functions and derivatives of a B-spline",
        [
            ("t", None, _T),
            ("k", None, _K),
            ("x", None, _X),
            ("order", None, "order  highest derivative order."),
        ],
        "t k x order",
        (
            "Result: struct with values ((order+1)-by-(k+1), row r holds the derivative of order r)"
            " and span."
        ),
    ),
    "bspline_value": (
        "Value of a B-spline",
        [("t", None, _T), ("c", None, _C), ("k", None, _K), ("x", None, _X)],
        "t c k x",
        "Result: the value at x.",
    ),
    "bspline_derivative": (
        "Derivative of a B-spline",
        [
            ("t", None, _T),
            ("c", None, _C),
            ("k", None, _K),
            ("x", None, _X),
            ("order", None, "order  derivative order."),
            ("extrapolate", "0", EXT),
        ],
        "t c k x order extrapolate",
        "Result: the derivative at x.",
    ),
    "bspline_integral": (
        "Integral of a B-spline",
        [
            ("t", None, _T),
            ("c", None, _C),
            ("k", None, _K),
            ("a", None, "a    real scalar, lower limit."),
            ("b", None, "b    real scalar, upper limit."),
        ],
        "t c k a b",
        "Result: the integral from a to b.",
    ),
    "bspline_insert_knot": (
        "Insert a knot into a B-spline",
        [("t", None, _T), ("c", None, _C), ("k", None, _K), ("x", None, _X)],
        "t c k x",
        "Result: struct with t and c; the curve does not change.",
    ),
    "bspline_interpolate_knots": (
        "Interpolating spline on given knots",
        [
            ("t", None, _T),
            ("x", None, "x    real vector, abscissae."),
            ("y", None, "y    real vector, values at x."),
            ("k", None, _K),
        ],
        "t x y k",
        "Result: column vector of coefficients.",
    ),
    "bspline_interpolate": (
        "Interpolating spline with not-a-knot ends",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, values at x."),
            ("k", None, _K),
        ],
        "x y k",
        "Result: struct with knots t and coefficients c.",
    ),
    "bspline_interpolate_end": (
        "Interpolating spline with an end rule",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, values at x."),
            ("k", None, _K),
            ("end", "0", "end  0 not-a-knot (default), 1 natural, 2 clamped (odd k)."),
            ("left", "[]", "left, right  (k-1)/2 end derivatives for end 2; [] otherwise."),
            ("right", "[]", None),
        ],
        "x y k end left right",
        "Result: struct with knots t and coefficients c.",
    ),
    "bspline_least_squares": (
        "Least-squares spline on given knots",
        [
            ("t", None, _T),
            ("x", None, "x    real vector, abscissae."),
            ("y", None, "y    real vector, values at x."),
            ("k", None, _K),
        ],
        "t x y k",
        "Result: column vector of coefficients.",
    ),
    "smoothing_spline_lambda": (
        "Smoothing spline with a given penalty",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, noisy values at x."),
            ("lambda", None, "lambda  penalty, at least 0."),
            ("w", "[]", _SW),
        ],
        "x y w lambda",
        "Result: struct with fit, slopes, lambda, edf and sse.",
    ),
    "smoothing_spline_sse": (
        "Smoothing spline with a given weighted squared error",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, noisy values at x."),
            ("target", None, "target  the weighted squared error to reach."),
            ("w", "[]", _SW),
        ],
        "x y w target",
        "Result: struct with fit, slopes, lambda, edf and sse.",
    ),
    "smoothing_spline_gcv": (
        "Smoothing spline, penalty by cross-validation",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, noisy values at x."),
            ("w", "[]", _SW),
        ],
        "x y w 0",
        "Result: struct with fit, slopes, lambda, edf and sse.",
    ),
    "floater_hormann_weights": (
        "Weights of a Floater-Hormann rational interpolant",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("d", None, "d    blending degree, a whole number from 0 to numel(x)-1."),
        ],
        "x d",
        "Result: column vector of numel(x) weights.",
    ),
    "barycentric_rational_eval": (
        "Value of a barycentric rational interpolant",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, values at x."),
            ("w", None, "w    real vector, weights from floater_hormann_weights."),
            ("t", None, "t    real scalar, the point (unit of x)."),
            ("extrapolate", "0", EXT),
        ],
        "x y w t extrapolate",
        "Result: the value at t.",
    ),
    "barycentric_rational_derivative": (
        "Derivative of a barycentric rational interpolant",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, values at x."),
            ("w", None, "w    real vector, weights from floater_hormann_weights."),
            ("t", None, "t    real scalar, the point (unit of x)."),
            ("extrapolate", "0", EXT),
        ],
        "x y w t extrapolate",
        "Result: the first derivative at t.",
    ),
    "floater_hormann": (
        "Floater-Hormann rational interpolation at one point",
        [
            ("x", None, "x    real vector, abscissae, strictly increasing."),
            ("y", None, "y    real vector, values at x."),
            (
                "d",
                None,
                "d    blending degree, a whole number from 0 to numel(x)-1 (3 is a good start).",
            ),
            ("t", None, "t    real scalar, the point (unit of x)."),
            ("extrapolate", "0", EXT),
        ],
        "x y d t extrapolate",
        "Result: the value at t.",
    ),
}


# Functions of mex_misc.h: name -> (summary, [(parameter, default or None, help)],
# call order, result).
_P = {
    "x": "x    real vector, abscissae, strictly increasing.",
    "y": "y    real vector, values at x.",
    "u_y": "u_y  real vector, standard uncertainty of each value of y (not negative).",
    "cov": "cov  real vector or matrix, covariance of y, numel(x)-by-numel(x).",
    "xq": "xq   real scalar, the query point (inside the grid).",
    "u_xq": "u_xq  real scalar, standard uncertainty of xq.",
    "kind": "kind  end rule: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative.",
    "left": "left  slope or second derivative at the left end (kind 2 or 3).",
    "right": "right  slope or second derivative at the right end (kind 2 or 3).",
    "order": "order  derivative order, a whole number from 1.",
    "points": "points  number of stencil points, a whole number.",
    "dim": "dim  number of coordinates, 1 to 3.",
    "pts": "pts  real vector, n*dim coordinates, point by point.",
    "p": "p    real vector, the query point (dim or ndim values).",
    "outside": "outside  0 error, 1 edge value, 2 extend.",
    "axes": "axes  real vector, all axes one after the other.",
    "axis_len": "axis_len  real vector, the length of each axis (1 to 8 axes).",
    "z": "z    real vector, values, row-major, last axis fastest.",
    "xyw": "x, y, w  real vectors, the three axes (strictly increasing).",
}
_E = ("kind", "left", "right")
_UV = "Result: struct with value and uncertainty."
_RS = "Result: struct with value, uncertainty and rule_switch (1 when the slope rule switches)."


def _m(
    what: str,
    names: Sequence[str],
    result: str,
    order: str | None = None,
    extra: Mapping[str, str | None] | None = None,
) -> tuple:
    """Return one MISC entry; names without a default; extra: {name: help}."""
    extra = extra or {}
    params = [(n, None, extra.get(n, _P.get(n))) for n in names]
    return (what, params, order or " ".join(names), result)


MISC = {
    "linear_u": _m("Linear interpolation with uncertainty", ("x", "y", "u_y", "xq"), _UV),
    "linear_u_cov": _m(
        "Linear interpolation with a covariance matrix", ("x", "y", "cov", "xq"), _UV
    ),
    "linear_u_xq": _m(
        "Linear interpolation, uncertainty of the table and of xq",
        ("x", "y", "u_y", "xq", "u_xq"),
        _UV,
    ),
    "covariance_between_linear": _m(
        "Covariance of linear values at two points",
        ("x", "u_y", "xq1", "xq2"),
        "Result: the covariance.",
        extra={"xq1": "xq1  real scalar, first query point.", "xq2": "xq2  real scalar, second."},
    ),
    "cubic_u": _m(
        "Cubic spline with uncertainty", ("x", "y", "u_y", *_E, "xq"), _UV
    ),
    "cubic_u_cov": _m(
        "Cubic spline with a covariance matrix", ("x", "y", "cov", *_E, "xq"), _UV
    ),
    "cubic_u_xq": _m(
        "Cubic spline, uncertainty of the table and of xq",
        ("x", "y", "u_y", *_E, "xq", "u_xq"),
        _UV,
    ),
    "covariance_between_cubic": _m(
        "Covariance of cubic spline values at two points",
        ("x", "u_y", *_E, "xq1", "xq2"),
        "Result: the covariance.",
        extra={"xq1": "xq1  real scalar, first query point.", "xq2": "xq2  real scalar, second."},
    ),
    "pchip_u": _m("PCHIP with uncertainty", ("x", "y", "u_y", "xq"), _RS),
    "akima_u": _m("Akima interpolation with uncertainty", ("x", "y", "u_y", "xq"), _RS),
    "pchip_u_xq": _m(
        "PCHIP, uncertainty of the table and of xq", ("x", "y", "u_y", "xq", "u_xq"), _RS
    ),
    "akima_u_xq": _m(
        "Akima, uncertainty of the table and of xq", ("x", "y", "u_y", "xq", "u_xq"), _RS
    ),
    "fd_weights": _m(
        "Finite-difference weights at a point",
        ("x0", "nodes", "order"),
        "Result: row vector, one weight for each node.",
        extra={"x0": "x0   real scalar, the point.", "nodes": "nodes  real vector, the nodes."},
    ),
    "fd_weights_all_orders": _m(
        "Finite-difference weights of all orders",
        ("x0", "nodes", "order"),
        "Result: matrix, (order+1)-by-numel(nodes); row m holds the weights of order m.",
        extra={
            "x0": "x0   real scalar, the point.",
            "nodes": "nodes  real vector, the nodes.",
            "order": "order  highest derivative order, a whole number from 0.",
        },
    ),
    "fd_stencil_uniform": _m(
        "Weights of a standard stencil on spacing 1",
        ("order", "accuracy", "kind"),
        "Result: column vector of weights.",
        extra={
            "accuracy": "accuracy  accuracy order, a whole number from 1.",
            "kind": "kind  0 central, 1 forward, 2 backward.",
        },
    ),
    "noise_gain": _m(
        "Noise gain of a weight table",
        ("weights",),
        "Result: sqrt(sum(weights.^2)).",
        extra={"weights": "weights  real vector."},
    ),
    "derivative_sampled": _m(
        "Derivative of sampled data at every sample",
        ("x", "y", "order", "points"),
        "Result: column vector, numel(x) elements.",
    ),
    "derivative_sampled_u": _m(
        "Derivative of sampled data with uncertainty",
        ("x", "y", "u_y", "order", "points"),
        "Result: struct with value and uncertainty vectors.",
    ),
    "derivative_at": _m(
        "Derivative of sampled data at one point",
        ("x", "y", "xq", "order", "points"),
        "Result: the derivative at xq.",
    ),
    "derivative_at_u": _m(
        "Derivative of sampled data at one point, with uncertainty",
        ("x", "y", "u_y", "xq", "order", "points"),
        _UV,
    ),
    "influence_weights_linear": _m(
        "Weights of the table values for linear interpolation",
        ("x", "xq"),
        "Result: column vector, numel(x) weights.",
    ),
    "influence_weights_cubic": _m(
        "Weights of the table values for the cubic spline",
        ("x", *_E, "xq"),
        "Result: column vector, numel(x) weights.",
    ),
    "aaa_fit": _m(
        "AAA rational approximation: fit",
        ("z", "f", "tolerance", "max_degree"),
        "Result: column vector fit, 3*m values (support points, values, weights).",
        extra={
            "z": "z    real vector, sample points (all different).",
            "f": "f    real vector, values at z.",
            "tolerance": "tolerance  relative error to reach, above 0.",
            "max_degree": "max_degree  most support points, 1 to 60.",
        },
    ),
    "aaa_eval": _m(
        "AAA rational approximation: value",
        ("fit", "x"),
        "Result: the value at x.",
        extra={"fit": "fit  real vector from aaa_fit.", "x": "x    real scalar, the point."},
    ),
    "linear3": _m(
        "Trilinear interpolation",
        ("x", "y", "w", "z", "p", "outside"),
        "Result: column vector [value; d/dx; d/dy; d/dw]. z(i,j,k) is at (i*ny + j)*nw + k.",
        extra={"x": _P["xyw"], "y": None, "w": None, "p": "p    real vector, 3 values."},
    ),
    "tricubic_slopes": _m(
        "Slopes for tricubic interpolation",
        ("x", "y", "w", "z"),
        "Result: column vector of slopes; pass it to tricubic.",
        extra={"x": _P["xyw"], "y": None, "w": None},
    ),
    "tricubic": _m(
        "Tricubic interpolation",
        ("x", "y", "w", "z", "slopes", "p", "outside"),
        "Result: column vector [value; d/dx; d/dy; d/dw].",
        extra={
            "x": _P["xyw"],
            "y": None,
            "w": None,
            "slopes": "slopes  real vector from tricubic_slopes.",
            "p": "p    real vector, 3 values.",
        },
    ),
    "linear_nd": _m(
        "Multilinear interpolation on a grid",
        ("axes", "axis_len", "z", "p", "outside"),
        "Result: the value at p.",
    ),
    "linear_nd_grad": _m(
        "Multilinear interpolation with gradient",
        ("axes", "axis_len", "z", "p", "outside"),
        "Result: struct with value and grad (ndim partial derivatives).",
    ),
    "nearest_nd": _m(
        "Value of the nearest grid knot",
        ("axes", "axis_len", "z", "p", "outside"),
        "Result: the value of the nearest knot.",
    ),
    "idw_value": _m(
        "Inverse-distance weighting",
        ("dim", "pts", "y", "power", "p"),
        "Result: the value at p.",
        extra={
            "y": "y    real vector, one value for each point.",
            "power": "power  whole number from 1.",
        },
    ),
    "rbf_fit": _m(
        "Radial basis function fit",
        ("kernel", "dim", "pts", "y", "shape", "smoothing"),
        "Result: struct with coef (coefficients) and cond (condition estimate).",
        extra={
            "kernel": "kernel  0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric.",
            "y": "y    real vector, one value for each point.",
            "shape": "shape  shape parameter of the kernel.",
            "smoothing": "smoothing  at least 0.",
        },
    ),
    "rbf_value": _m(
        "Radial basis function value",
        ("kernel", "dim", "pts", "coef", "shape", "p"),
        "Result: the value at p.",
        extra={
            "kernel": "kernel  0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric.",
            "coef": "coef  real vector from rbf_fit.",
            "shape": "shape  shape parameter of the kernel.",
        },
    ),
}


def spline_wrapper(name: str, spec: tuple) -> str:
    """Return the text of one spline wrapper file."""
    what, params, order, result = spec
    names = [p[0] for p in params]
    required = [p[0] for p in params if p[1] is None]
    lines = [
        f"function [out, err] = {name}({', '.join(names)})",
        f"%{name.upper()} {what}.",
        f"%   out = ricemath.interp.{name}({', '.join(required)})",
        "%",
        "%   Inputs (real, double or single; single calls the f32 export)",
    ]
    lines += ["%     " + p[2] for p in params if p[2]]
    kinds = textwrap.wrap(
        KINDS.replace(" ", ", "), 80, initial_indent="%     ", subsequent_indent="%     "
    )
    lines += [
        "%",
        f"%   {result}",
        "%",
        "%   Errors: identifier ricemath:interp:<kind>, kind one of:",
        *kinds,
        "%   [out, err] returns [] and C error details on failure; err is [] on success.",
        "%   One output throws with the Rust Display message.",
        "%",
        "%   " + COPY,
    ]
    for p in params:
        if p[1] is not None:
            lines += [f"  if nargin < {names.index(p[0]) + 1}", f"    {p[0]} = {p[1]};", "  end"]
    call = f"ricemath_interp_call('{name}', {', '.join(order.split())})"
    lines += [
        "  if nargout > 1",
        f"    [out, err] = {call};",
        "  else",
        f"    out = {call};",
        "  end",
    ]
    return mstyle("\n".join(lines) + "\nend\n")


def parse() -> dict:
    """Return {name without rm_interp_: parameter list} from the header."""
    text = HEADER.read_text()
    found = {}
    pattern = r"^(?:int32_t|const char \*)\s*(rm_interp_\w+)\(([^)]*)\);"
    for m in re.finditer(pattern, text, re.MULTILINE):
        found[m.group(1)[10:]] = [p.strip() for p in m.group(2).split(",")]
    return found


def split(found: dict) -> tuple:
    """Return (bound names, {skipped name: reason})."""
    bound, skipped = [], {}
    for name, params in found.items():
        # The number forms of this language come with their own task.
        number_base = re.sub(r"_(ratio|i64)$", "", name)
        if number_base != name and number_base in found:
            skipped[name] = "the forms of this language come with its own task"
            continue
        base = name.removesuffix("_f32")
        if base != name or base in skipped or base in bound:
            continue
        words = {p.split()[-1].lstrip("*") for p in params}
        if base in SPLINES or base in SPEC or base in MISC:
            if base + "_f32" not in found:
                sys.exit(f"gen_mex: the header lost rm_interp_{base}_f32")
            if base in SPEC:
                bound.append(base)
        elif base in {"version", "error_kind", "error_kind_name", "status_name"}:
            # Metadata and decoding helpers are outside the computational wrapper list.
            continue
        elif "slopes" in base or words & {"work", "end", "t"}:
            skipped[base] = "slice, buffer or struct argument (part 2)"
        else:
            skipped[base] = "decoding helper (part 3)"
    missing = [n for n in SPEC if n not in bound]
    if missing:
        sys.exit(f"gen_mex: the header lost rm_interp_{missing[0]}")
    return bound, skipped


def buffer_body(name: str, kind: str, ty: str, sfx: str, a: list) -> list:
    """Return one adapter that owns its output and scratch buffers."""
    fn = f"rm_interp_{name}{sfx}"
    lines = [f"{ty} *o = ({ty} *)mxCalloc(c->count + 1U, sizeof({ty}));"]
    work = None
    if kind == "slopes":
        args = f"{a[0]}, {a[1]}, c->len[0]"
        if name == "cubic_spline_slopes":
            lines += [
                "int32_t end_kind;",
                (
                    "if (!(c->s[0] >= 0.0 && c->s[0] <= 3.0) || "
                    "c->s[0] != (double)(int32_t)c->s[0]) { end_kind = -1; } "
                    "else { end_kind = (int32_t)c->s[0]; }"
                ),
                (f"rm_interp_end{sfx} end = {{end_kind, ({ty})c->s[1], ({ty})c->s[2]}};"),
            ]
            args += ", end"
        if "spline" in name:
            work = "c->len[0]" + (" * 2U" if name == "periodic_spline_slopes" else "")
    elif kind == "grid_slopes":
        lines += [(f"rm_interp_grid2{sfx} g = {{{a[0]}, c->len[0], {a[1]}, c->len[1], {a[2]}}};")]
        args = "&g"
        work = "3U * (c->len[0] > c->len[1] ? c->len[0] : c->len[1])"
    else:
        dd = a[2] if len(a) == 4 else "NULL"
        lines += [f"rm_interp_curve{sfx} cv = {{{a[0]}, {a[1]}, {dd}, c->len[0], c->ext}};"]
        args = f"&cv, {a[-1]}, c->count"
    if work is not None:
        lines += [f"{ty} *work = ({ty} *)mxCalloc({work} + 1U, sizeof({ty}));"]
        args += ", work"
    lines += [
        f"int32_t st = {fn}({args}, o, d);",
        "for (size_t i = 0; i < c->count; i++) { out[i] = (double)o[i]; }",
    ]
    if work is not None:
        lines += ["mxFree(work);"]
    return [*lines, "mxFree(o);", "return st;"]


def body(name: str, spec: tuple, ty: str, sfx: str, key: str) -> list:
    """Return the C lines of one adapter branch."""
    kind, outs = spec[5], spec[4]
    arr = spec[1].split()
    a = [f"c->{key}[{i}]" for i in range(len(arr))]
    s = ", ".join(f"({ty})c->s[{i}]" for i in range(len(spec[2].split())))
    fn = f"rm_interp_{name}{sfx}"
    n = max(len(outs), 1)
    if kind == "curve":
        dd = a[2] if len(a) == 3 else "NULL"
        return [
            f"rm_interp_curve{sfx} cv = {{{a[0]}, {a[1]}, {dd}, c->len[0], c->ext}};",
            f"{ty} o[{n}] = {{0}};",
            f"int32_t st = {fn}(&cv, {s}, o, d);",
            f"for (size_t i = 0; i < {n}; i++) {{ out[i] = (double)o[i]; }}",
            "return st;",
        ]
    if kind in {"slopes", "grid_slopes", "batch"}:
        return buffer_body(name, kind, ty, sfx, a)
    if kind == "grid":
        slopes = f"{a[3]}, " if name == "bicubic" else ""
        return [
            f"rm_interp_grid2{sfx} g = {{{a[0]}, c->len[0], {a[1]}, c->len[1], {a[2]}}};",
            f"{ty} o[3] = {{0}};",
            f"int32_t st = {fn}(&g, {slopes}{s}, c->ext, o, d);",
            "for (size_t i = 0; i < 3; i++) { out[i] = (double)o[i]; }",
            "return st;",
        ]
    if kind == "find":
        return [
            "size_t o = 0;",
            f"int32_t st = {fn}({a[0]}, c->len[0], {s}, &o, d);",
            "out[0] = (double)o;",
            "return st;",
        ]
    if kind == "check_grid":
        return [
            (
                "if (!(c->s[0] >= 0.0 && c->s[0] < 1e9 && "
                "c->s[0] == (double)(size_t)c->s[0])) { return RM_INTERP_INVALID_INPUT; }"
            ),
            f"return {fn}({a[0]}, c->len[0], (size_t)c->s[0], d);",
        ]
    return [f"return {fn}({a[0]}, c->len[0], d);"]


def table() -> str:
    """Return the gateway table header text."""
    bound, _ = split(parse())
    out = [
        "/* Generated by tools/matlab/gen_mex.py from capi/include/ricemath_interp.h. */",
        "/* Do not edit by hand. */",
        "",
    ]
    rows = []
    for name in bound:
        spec = SPEC[name]
        out.extend(
            (
                (
                    f"static int32_t ad_{name}(const rm_ctx *c, rm_interp_error_detail *d, "
                    "double *out)\n{"
                ),
                "    out[0] = 1.0;",
            )
        )
        for cond, ty, sfx, key in (
            ("c->f32 != 0", "float", "_f32", "a32"),
            (None, "double", "", "a64"),
        ):
            out.append(f"    if ({cond}) {{" if cond else "    {")
            out += ["        " + ln for ln in body(name, spec, ty, sfx, key)]
            out.append("    }")
        out += ["}", ""]
        buffer = {"slopes": 1, "grid_slopes": 2, "batch": 3}.get(spec[5], 0)
        f = (spec[4] + ["NULL"] * 3)[:3]
        f = [x if x == "NULL" else f'"{x}"' for x in f]
        rows.append(
            f'    {{"{name}", ad_{name}, {len(spec[1].split())}, '
            f"{len(spec[2].split())}, {len(spec[4]) or 1}, {spec[3]}, "
            f"{int(spec[5] in {'grid', 'grid_slopes'})}, {buffer}, {{{', '.join(f)}}}}},"
        )
    out += ["static const rm_entry rm_table[] = {", *rows, "};", ""]
    return "\n".join(out)


def wrapper(name: str, spec: tuple) -> str:
    """Return the text of one wrapper file."""
    what, arrays, scalars = spec[0], spec[1].split(), spec[2].split()
    args = arrays + scalars + (["extrapolate"] if spec[3] else [])
    shown = ", ".join(args[:-1] if spec[3] else args)
    lines = [
        f"function [out, err] = {name}({', '.join(args)})",
        f"%{name.upper()} {what}.",
        f"%   out = ricemath.interp.{name}({shown})",
    ]
    if spec[3]:
        lines.append(f"%   out = ricemath.interp.{name}({shown}, extrapolate)")
    lines += ["%", "%   Inputs (real, double or single; single calls the f32 export)"]
    docs = DOC.copy()
    if spec[5] == "batch":
        docs["t"] = "t    real vector, sorted query points; an empty vector is allowed."
    lines += ["%     " + docs[k] for k in arrays + scalars]
    lines += ["%     " + EXT] if spec[3] else []
    outs = ", ".join(spec[4]) or "logical true"
    kinds = textwrap.wrap(
        KINDS.replace(" ", ", "), 80, initial_indent="%     ", subsequent_indent="%     "
    )
    lines += [
        "%",
        f"%   Outputs: {outs}. {spec[6]}",
        "%",
        "%   Errors: identifier ricemath:interp:<kind>, kind one of:",
        *kinds,
        "%   [out, err] returns [] and C error details on failure; err is [] on success.",
        "%   One output throws with the Rust Display message.",
        "%",
        "%   " + COPY,
    ]
    if spec[3]:
        lines += ["  if nargin < " + str(len(args)), "    extrapolate = 0;", "  end"]
    if spec[5] in {"grid", "grid_slopes"}:
        lines.append(PRE["grid"].rstrip("\n"))
    call = f"ricemath_interp_call('{name}', {', '.join(args)})"
    lines += [
        "  if nargout > 1",
        f"    [out, err] = {call};",
        "  else",
        f"    out = {call};",
        "  end",
    ]
    if not spec[4]:
        lines += ["  if ~isempty(out)", "    out = logical(out);", "  end"]
    return mstyle("\n".join(lines) + "\nend\n")


def mstyle(text: str) -> str:
    """Give MATLAB text the miss_hit layout: help and code indented by four spaces."""
    out = []
    for ln in text.splitlines():
        if ln.startswith(("function", "end")):
            out.append(ln)
        elif ln.startswith("%"):
            out.append("    % " + ln[1:].lstrip(" ") if ln[1:2].isalpha() else "    " + ln)
        else:
            out.append(" " * (len(ln) - len(ln.lstrip())) + ln)
    return "\n".join(out) + "\n"


def files() -> dict:
    """Return {relative path: text} of every generated file."""
    bound, _ = split(parse())
    res = {"ricemath_interp_mex_table.h": table(), "miss_hit.cfg": "enable: false\n"}
    for name in bound:
        res[f"+ricemath/+interp/{name}.m"] = wrapper(name, SPEC[name])
    for name, spec in (SPLINES | MISC).items():
        res[f"+ricemath/+interp/{name}.m"] = spline_wrapper(name, spec)
    res["+ricemath/+interp/version.m"] = mstyle(
        "function [v, err] = version()\n%VERSION Version of the C library.\n"
        "%   v = ricemath.interp.version()\n%\n%   "
        + COPY
        + "\n  [v, err] = ricemath_interp_call('version');\nend\n"
    )
    return res


def check() -> None:
    """Fail with a diff when matlab/generated differs from the generator output."""
    want, bad = files(), False
    have = {str(p.relative_to(OUT)) for p in OUT.rglob("*") if p.is_file()}
    for rel in sorted(have | set(want)):
        path = OUT / rel
        old = path.read_text() if path.exists() else ""
        new = want.get(rel, "")
        if old != new:
            bad = True
            sys.stdout.writelines(
                difflib.unified_diff(
                    old.splitlines(keepends=True),
                    new.splitlines(keepends=True),
                    f"a/{rel}",
                    f"b/{rel}",
                )
            )
    if bad:
        sys.exit("gen_mex: matlab/generated is stale or edited; run tools/matlab/gen_mex.py")


def main(argv: list) -> None:
    """Run the command line."""
    if "--check" in argv:
        check()
    elif "--list" in argv:
        print("\n".join(sorted(files_names())))
    elif "--list-skipped" in argv:
        for k, v in split(parse())[1].items():
            print(f"{k}: {v}")
    else:
        for rel, text in files().items():
            path = OUT / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)


def files_names() -> list:
    """Return the wrapper names."""
    return [r.rsplit("/", 1)[-1][:-2] for r in files() if r.endswith(".m")]


if __name__ == "__main__":
    main(sys.argv[1:])
