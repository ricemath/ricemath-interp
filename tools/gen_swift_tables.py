"""Tables for tools/gen_swift.py: output lengths, result fields, units and fixed Swift text.

Standard library only. Keys are the C function name without `rm_interp_` and without `_f32`.
An expression is Swift text. It uses the Swift names of the arguments, and the lengths that the
generator makes from arrays (`n`, `nX`, `nt`, `nc`, `nx`, `ny`, `nw`, `ndim`).
"""

# Output arrays that the wrapper makes: (function, C name) -> length expression.
BSPLINE_WORK = "Int(rm_interp_bspline_work_len(nc, k))"
OUT: dict[tuple[str, str], str] = {
    ("cubic_spline_slopes", "work"): "n",
    ("cubic_spline_slopes", "d"): "n",
    ("periodic_spline_slopes", "work"): "2 &* n",
    ("periodic_spline_slopes", "d"): "n",
    ("pchip_slopes", "d"): "n",
    ("akima_slopes", "d"): "n",
    ("makima_slopes", "d"): "n",
    ("linear_eval", "out"): "2",
    ("cubic_eval", "out"): "3",
    ("linear_values_sorted", "out"): "m",
    ("cubic_values_sorted", "out"): "m",
    ("bilinear", "out"): "3",
    ("bicubic", "out"): "3",
    ("bicubic_slopes", "work"): "3 &* max(nx, ny)",
    ("bicubic_slopes", "slopes"): "3 &* nx &* ny",
    ("bspline_basis", "out"): "k &+ 1",
    ("bspline_basis_derivs", "out"): "(order &+ 1) &* (k &+ 1)",
    ("bspline_insert_knot", "t_out"): "nt &+ 1",
    ("bspline_insert_knot", "c_out"): "nc &+ 1",
    ("bspline_interpolate_knots", "c"): "max(nt &- k &- 1, 0)",
    ("bspline_interpolate_knots", "work"): BSPLINE_WORK,
    ("bspline_interpolate", "t"): "n &+ k &+ 1",
    ("bspline_interpolate", "c"): "n",
    ("bspline_interpolate", "work"): "Int(rm_interp_bspline_work_len(n, k))",
    ("bspline_interpolate_end", "t"): "end == .notAKnot ? n &+ k &+ 1 : n &+ 2 &* k",
    ("bspline_interpolate_end", "c"): "end == .notAKnot ? n : n &+ k &- 1",
    ("bspline_interpolate_end", "work"): BSPLINE_WORK,
    ("bspline_least_squares", "c"): "max(nt &- k &- 1, 0)",
    ("bspline_least_squares", "work"): BSPLINE_WORK,
    ("aaa_fit", "out"): "3 &* maxDegree",
    ("aaa_fit", "work"): "Int(rm_interp_aaa_work_len(n, maxDegree))",
    ("fd_weights", "out"): "nNodes",
    ("fd_weights", "work"): "nNodes",
    ("fd_weights_all_orders", "out"): "(maxOrder &+ 1) &* nNodes",
    ("fd_stencil_uniform", "out"): "derivativeOrder &+ accuracyOrder &+ 2",
    ("derivative_sampled", "out"): "nX",
    ("derivative_sampled_u", "out"): "nX",
    ("derivative_sampled_u", "out_u"): "nX",
    ("derivative_at_u", "out"): "2",
    ("influence_weights_linear", "out"): "nX",
    ("influence_weights_cubic", "out"): "nX",
    ("influence_weights_cubic", "work"): "3 &* nX",
    ("linear_u", "out"): "2",
    ("linear_u_cov", "out"): "2",
    ("linear_u_xq", "out"): "2",
    ("cubic_u", "out"): "2",
    ("cubic_u", "work"): "4 &* nX",
    ("cubic_u_cov", "out"): "2",
    ("cubic_u_cov", "work"): "4 &* nX",
    ("cubic_u_xq", "out"): "2",
    ("cubic_u_xq", "work"): "4 &* nX",
    ("covariance_between_cubic", "work"): "5 &* nX",
    ("pchip_u", "out"): "2",
    ("pchip_u", "work"): "3 &* nX",
    ("pchip_u_xq", "out"): "2",
    ("pchip_u_xq", "work"): "3 &* nX",
    ("akima_u", "out"): "2",
    ("akima_u", "work"): "3 &* nX",
    ("akima_u_xq", "out"): "2",
    ("akima_u_xq", "work"): "3 &* nX",
    ("floater_hormann_weights", "w"): "n",
    ("floater_hormann", "w"): "n",
    ("linear_nd_grad", "grad"): "ndim",
    ("tricubic_slopes", "work"): "3 &* max(nx, ny, nw)",
    ("tricubic_slopes", "slopes"): "Int(rm_interp_tricubic_slopes_len(nx, ny, nw))",
    ("tricubic", "out"): "4",
    ("linear3", "out"): "4",
    ("rbf_fit", "work"): "Int(rm_interp_rbf_work_len(kernel.rawValue, dim, n))",
    ("rbf_fit", "coef"): "Int(rm_interp_rbf_coef_len(kernel.rawValue, dim, n))",
}
for _name in ("smoothing_spline_lambda", "smoothing_spline_sse", "smoothing_spline_gcv"):
    OUT[(_name, "fit")] = "n"
    OUT[(_name, "slopes")] = "n"
    OUT[(_name, "info")] = "3"
    OUT[(_name, "work")] = "Int(rm_interp_smoothing_spline_work_len(n))"

# Arrays that the wrapper makes and does not give back (every `work` array is hidden too).
HIDDEN = {("floater_hormann", "w")}

# Output arrays that return a small struct: (function, C name) -> (type name, field names).
FIELDS: dict[tuple[str, str], tuple[str, list[str]]] = {
    ("linear_eval", "out"): ("Eval2", ["value", "derivative"]),
    ("cubic_eval", "out"): ("Eval3", ["value", "derivative", "secondDerivative"]),
    ("bilinear", "out"): ("Surface", ["value", "dx", "dy"]),
    ("bicubic", "out"): ("Surface", ["value", "dx", "dy"]),
    ("tricubic", "out"): ("Surface3", ["value", "dx", "dy", "dw"]),
    ("linear3", "out"): ("Surface3", ["value", "dx", "dy", "dw"]),
    ("derivative_at_u", "out"): ("UncertainValue", ["value", "uncertainty"]),
}
for _name in ("linear_u", "linear_u_cov", "linear_u_xq", "cubic_u", "cubic_u_cov", "cubic_u_xq"):
    FIELDS[(_name, "out")] = ("UncertainValue", ["value", "uncertainty"])
for _name in ("pchip_u", "pchip_u_xq", "akima_u", "akima_u_xq"):
    FIELDS[(_name, "out")] = ("UncertainValue", ["value", "uncertainty"])
for _name in ("smoothing_spline_lambda", "smoothing_spline_sse", "smoothing_spline_gcv"):
    FIELDS[(_name, "info")] = ("SmoothingInfo", ["lambda", "edf", "sse"])

# Names of returned values in a struct of several results.
RENAME = {"out": "value", "out_u": "uncertainties", "d": "slopes", "w": "weights", "c": "coef"}
RENAME_ARRAY = {"out": "values"}

# Expected length of an array, when it is not the size of its group: (function, C name).
EXPECT: dict[tuple[str, str], str] = {
    ("rbf_fit", "pts"): "n &* dim",
    ("idw_value", "pts"): "n &* dim",
    ("rbf_value", "pts"): "n &* dim",
    ("rbf_value", "p"): "dim",
    ("idw_value", "p"): "dim",
    ("linear3", "p"): "3",
    ("tricubic", "p"): "3",
    ("bicubic", "slopes"): "3 &* nx &* ny",
    ("linear_nd", "axes"): "axisLen.reduce(0, &+)",
    ("linear_nd_grad", "axes"): "axisLen.reduce(0, &+)",
    ("nearest_nd", "axes"): "axisLen.reduce(0, &+)",
}
SIZE_EXPR: dict[tuple[str, str], str] = {
    ("rbf_value", "n"): "dim > 0 ? pts.count / dim : 0",
    ("rbf_fit", "n"): "y.count",
    ("idw_value", "n"): "y.count",
    ("linear_nd", "ndim"): "axisLen.count",
    ("linear_nd_grad", "ndim"): "axisLen.count",
    ("nearest_nd", "ndim"): "axisLen.count",
}

# Swift types of integer arguments that are choices.
ENUMS = {
    "extrapolate": "Extrapolate",
    "outside": "Outside",
    "kernel": "RbfKernel",
    "kind": "StencilKind",
}
ENUM_DEFAULT = {"extrapolate": ".error", "outside": ".error"}

# Units of the inputs, by C name.
UNITS = {
    "x": "knots, unit of x",
    "y": "values, unit of y",
    "t": "point, unit of x",
    "d": "slopes, unit of y per unit of x",
    "u_y": "standard uncertainties, unit of y",
    "u_xq": "standard uncertainty of the point, unit of x",
    "cov": "covariance matrix, unit of y squared",
    "xq": "point, unit of x",
    "xq1": "first point, unit of x",
    "xq2": "second point, unit of x",
    "x0": "point, unit of x",
    "nodes": "nodes, unit of x",
    "a": "start, unit of x",
    "b": "end, unit of x",
    "z": "values, unit of z",
    "w": "weights, no unit",
    "weights": "weights, no unit",
    "px": "x of the point, unit of x",
    "py": "y of the point, unit of y",
    "p": "point, unit of the axes",
    "pts": "points, unit of the axes",
    "axes": "knots of each axis, unit of the axis",
    "axis_len": "length of each axis, whole number",
    "coef": "coefficients, unit of y",
    "c": "coefficients, unit of y",
    "k": "degree, whole number",
    "fit": "fit from the fit call, no unit",
    "lambda": "smoothing, no unit",
    "target": "squared error, unit of y squared",
    "tolerance": "relative tolerance, no unit",
    "shape": "shape, unit of the axes",
    "smoothing": "smoothing, no unit",
    "slopes": "slopes, unit of y per unit of x",
    "v": "values, no unit given",
    "ignored": "not used, give 0",
    "n_nodes": "whole number",
}
