"""Fixture generator of ricemath-interp.

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/{slopes,points,integrals,grid2d}.tsv (f64), the four _f32 files (every
input rounded to binary32 first; route O then uses the rounded inputs) and MANIFEST.

Routes (see tools/oracle/methods.py):
  O  exact rational arithmetic (fractions.Fraction) of the defining equations of each method,
     for the inputs as the exact binary values of the file type; the value is rounded to the
     nearest binary64 value.
  S  a second calculation in mpmath at 60 digits (the moment form of the splines, the Hermite
     basis, mpmath.quad, nested 1-D splines for bicubic). The generator fails when O and S
     differ by more than 1e-40 times the scale of the row.
  X  scipy 1.16 in double (CubicSpline, CubicHermiteSpline, PchipInterpolator,
     Akima1DInterpolator with and without method='makima', RegularGridInterpolator, numpy
     interp), a coarse check (1e-9 times the scale) inside this generator; differences of a
     known scipy rule are counted and printed, not failed (see KNOWN_X).
  P  properties, checked by the Rust tests (tests/common/mod.rs and the test file of each row).

Tolerance factor k of a row: a power of two, at least 64 and at least 8 times the largest error
of the float mirror (methods.py, numpy float64 or float32, the order of operations of the
stub docs) in units of eps * scale. A row checks |y - o| <= k eps scale.
"""

import argparse
import hashlib
import math
import pathlib
import sys
from fractions import Fraction

import mpmath
import numpy as np
import scipy
from scipy import interpolate

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import methods as M  # noqa: E402

ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
mpmath.mp.dps = 60

TYPES = {
    "f64": dict(np=np.float64, eps=2.0**-52, max=float(np.finfo(np.float64).max), suffix=""),
    "f32": dict(np=np.float32, eps=2.0**-23, max=float(np.finfo(np.float32).max), suffix="_f32"),
}
K_MIN = 64
SPLINES = {
    "spline_not_a_knot": "not_a_knot",
    "spline_natural": "natural",
    "spline_clamped": "clamped",
    "spline_second": "second",
}
ITEMS_1D = ["linear", "hermite", *SPLINES, "spline_periodic", "pchip", "akima", "makima"]
SLOPE_ITEMS = [*SPLINES, "spline_periodic", "pchip", "akima", "makima"]
ITEMS_2D = ["bilinear", "bicubic"]
NAN, INF = float("nan"), float("inf")

# ---------------------------------------------------------------------------------------------
# Cases
# ---------------------------------------------------------------------------------------------


def poly(t):
    return 1.0 - t + 0.5 * t * t + 0.25 * t * t * t


def dpoly(t):
    return -1.0 + t + 0.75 * t * t


def ddpoly(t):
    return 1.0 + 1.5 * t


def base_cases():
    """(case, x, y, given slopes for hermite, clamped ends, second-derivative ends)."""
    out = []

    def add(name, x, y, d=None, clamp=(0.5, -1.25), second=(2.0, -3.0)):
        out.append(dict(case=name, x=list(x), y=list(y), d=d, clamp=clamp, second=second))

    add("01-two-points", [0.0, 1.0], [1.0, 3.0], d=[0.5, -1.0])
    add("02-three-points", [0.0, 0.5, 2.0], [1.0, -1.0, 2.0], d=[0.0, 1.5, -2.0])
    xs = [0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0]
    add("03-smooth", xs, [1.0 / (1.0 + t * t) for t in xs], d=[-2.0 * t / (1.0 + t * t) ** 2 for t in xs])
    add("04-uneven", [0.0, 1e-3, 1e-3 + 2.0**-10, 0.75, 100.0, 100.5, 1000.0],
        [0.3, -0.2, 1.5, 2.0, -7.0, 0.0, 3.0], d=[1.0, -2.0, 0.5, 0.0, 3.0, -1.0, 0.25])
    add("05-flat-and-sign-changes", [float(i) for i in range(9)], [0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, 2.0, 2.0],
        d=[0.0, 0.5, 0.0, -0.5, -1.0, 0.0, 0.0, 1.5, 0.0])
    add("06-monotone-steep", [0.0, 1.0, 2.0, 3.0, 3.5, 4.0, 6.0, 8.0], [0.0, 0.01, 0.02, 0.5, 5.0, 5.01, 5.02, 9.0],
        d=[0.01, 0.01, 0.1, 4.0, 4.0, 0.01, 0.5, 2.0])
    add("07-large", [1e9, 2e9, 3.5e9, 4e9, 6e9], [1e30, -2e30, 5e29, 3e30, 1e30],
        d=[1e21, -1e21, 2e21, 0.0, -3e20], clamp=(1e21, -2e21), second=(1e12, -1e12))
    add("08-tiny", [0.0, 1e-5, 3e-5, 4e-5, 7e-5], [1e-25, 3e-25, -2e-25, 0.0, 5e-26],
        d=[2e-20, 0.0, -1e-20, 1e-20, 0.0], clamp=(1e-20, -1e-20), second=(1e-15, 2e-15))
    far = [1e6 + v for v in (0.0, 0.125, 0.25, 0.5, 0.625, 1.0)]
    add("09-far-from-origin", far, [2.0, 2.5, 1.0, 0.0, -1.0, 0.5], d=[1.0, 0.0, -4.0, -2.0, 0.0, 3.0])
    px = [-1.0, -0.5, 0.0, 0.25, 1.0, 2.0]
    add("10-cubic-polynomial", px, [poly(t) for t in px], d=[dpoly(t) for t in px],
        clamp=(dpoly(px[0]), dpoly(px[-1])), second=(ddpoly(px[0]), ddpoly(px[-1])))
    add("11-overflow-f32", [0.0, 1e-5, 2e-5, 3e-5], [0.0, 1e36, -1e36, 0.0])
    return out


def periodic_cases():
    out = []

    def add(name, x, y):
        out.append(dict(case=name, x=list(x), y=list(y), d=None, clamp=None, second=None))

    add("01-three-points", [0.0, 1.0, 3.0], [1.0, -1.0, 1.0])
    xs = [0.0, 0.5, 1.25, 2.0, 3.0, 4.0, 5.0, 6.25]
    ys = [math.sin(t) for t in xs]
    ys[-1] = ys[0]
    add("02-sine", xs, ys)
    add("03-uneven", [0.0, 1e-3, 0.5, 0.75, 4.0], [0.5, 0.25, -1.0, 2.0, 0.5])
    add("04-far-from-origin", [1e6 + v for v in (0.0, 0.125, 0.5, 0.75, 1.0)], [1.0, 2.0, -1.0, 0.0, 1.0])
    add("05-large", [1e9, 2e9, 3.5e9, 4e9, 6e9], [1e30, -2e30, 5e29, 3e30, 1e30])
    add("06-tiny", [0.0, 1e-5, 3e-5, 4e-5, 7e-5], [1e-25, 3e-25, -2e-25, 0.0, 1e-25])
    add("07-constant", [0.0, 1.0, 2.0, 4.0], [3.0, 3.0, 3.0, 3.0])
    return out


def error_cases(item):
    out = []

    def add(name, x, y, d=None, clamp=(0.5, 1.0), second=(0.5, 1.0)):
        out.append(dict(case=name, x=list(x), y=list(y), d=d, clamp=clamp, second=second))

    if item == "spline_periodic":
        add("e01-too-few-points", [0.0, 1.0], [1.0, 1.0])
        add("e07-periodic-ends-differ", [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 0.0, 1.5])
    else:
        add("e01-too-few-points", [0.0], [1.0], d=[0.0])
    add("e02-equal-x", [0.0, 1.0, 1.0, 2.0], [1.0, 2.0, 3.0, 1.0], d=[0.0] * 4)
    add("e03-decreasing-x", [0.0, 2.0, 1.0, 3.0], [1.0, 2.0, 3.0, 1.0], d=[0.0] * 4)
    add("e04-nan-x", [0.0, NAN, 2.0, 3.0], [1.0, 2.0, 3.0, 1.0], d=[0.0] * 4)
    add("e05-infinite-y", [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, INF, 1.0], d=[0.0] * 4)
    add("e06-short-y", [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 3.0], d=[0.0] * 4)
    if item in ("spline_clamped", "spline_second"):
        add("e08-nan-end", [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 3.0, 1.0], clamp=(NAN, 1.0), second=(0.0, INF))
    if item == "hermite":
        add("e09-nan-slope", [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 3.0, 1.0], d=[0.0, NAN, 0.0, 0.0])
    return out


def grid_cases():
    out = []

    def add(name, x, y, f):
        z = [f(a, b) for a in x for b in y]
        out.append(dict(case=name, x=list(x), y=list(y), z=z))

    add("01-two-by-two", [0.0, 1.0], [0.0, 2.0], lambda a, b: [1.0, 2.0, 3.0, 5.0][int(a) * 2 + int(b / 2)])
    add("02-three-by-four", [0.0, 0.5, 2.0], [-1.0, 0.0, 1.0, 3.0], lambda a, b: 1.0 + a - 2.0 * b + a * b + 0.5 * a * a * b)
    add("03-uneven", [0.0, 0.1, 0.35, 1.0, 1.5], [0.0, 0.25, 0.5, 2.0, 2.25, 4.0],
        lambda a, b: math.sin(a + 0.5 * b) * math.exp(-0.25 * b))
    add("04-far-from-origin", [1e6 + v for v in (0.0, 0.25, 0.5, 1.0)], [-2e5 + v for v in (0.0, 0.125, 0.5, 0.75, 1.0)],
        lambda a, b: (a - 1e6) * 2.0 - (b + 2e5) ** 2)
    add("05-large", [1e9, 2e9, 4e9, 5e9], [0.0, 1.0, 3.0, 4.0], lambda a, b: 1e30 * ((a / 1e9) - 0.5 * b + 0.25 * (a / 1e9) * b))
    add("06-cubic-tensor", [-1.0, -0.5, 0.0, 0.5, 1.5], [0.0, 0.25, 1.0, 2.0], lambda a, b: poly(a) * (1.0 + b * b * b - b))
    return out


def grid_error_cases():
    return [
        dict(case="e01-too-few-x", x=[0.0], y=[0.0, 1.0], z=[1.0, 2.0]),
        dict(case="e02-y-not-increasing", x=[0.0, 1.0], y=[0.0, 0.0, 1.0], z=[1.0] * 6),
        dict(case="e03-short-z", x=[0.0, 1.0], y=[0.0, 1.0], z=[1.0, 2.0, 3.0]),
        dict(case="e04-nan-z", x=[0.0, 1.0], y=[0.0, 1.0], z=[1.0, 2.0, 3.0, NAN]),
    ]


# ---------------------------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------------------------


def rnd(v, tname):
    if tname == "f32":
        with np.errstate(over="ignore"):
            return float(np.float32(v))
    return float(v)


def fr(v):
    return Fraction(v)


def mpf_of(q):
    if isinstance(q, Fraction):
        return mpmath.mpf(q.numerator) / q.denominator
    return mpmath.mpf(q)


def fmt(v):
    if v is None:
        return "-"
    v = float(v)
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def fmt_list(vs):
    return ",".join(fmt(v) for v in vs)


def k_of(ratio):
    if not ratio < 2.0**40:
        raise SystemExit(f"float mirror error ratio {ratio}: the float form fails on a row")
    k = K_MIN
    while k < 8 * ratio:
        k *= 2
    return k


def ratio_of(fval, exact, scale, eps):
    """|fval - exact| / (eps * scale), with fval a numpy scalar of the type (or a float)."""
    f = float(fval)
    if not math.isfinite(f):
        return math.inf
    err = abs(Fraction(f) - exact)
    if scale == 0:
        return 0.0 if err == 0 else math.inf
    return float(err / (Fraction(eps) * scale))


def check_s(o, s, scale, what):
    diff = abs(mpf_of(o) - s)
    bound = mpmath.mpf(10) ** -40 * max(mpf_of(scale), mpmath.mpf(10) ** -300)
    if diff > bound:
        raise SystemExit(f"route S differs from route O: {what}: O={float(o)!r} S={float(s)!r}")


def grid_error(name, x, min_points):
    if len(x) < min_points:
        return f"TooFewPoints:{name}"
    for i, v in enumerate(x):
        if not math.isfinite(v):
            return f"NotFinite:{name}:{i}"
        if i > 0 and not v > x[i - 1]:
            return f"NotIncreasing:{name}:{i}"
    return None


def values_error(name, v, n):
    if len(v) != n:
        return f"LengthMismatch:{name}"
    for i, w in enumerate(v):
        if not math.isfinite(w):
            return f"NotFinite:{name}:{i}"
    return None


def input_error(item, c):
    """The error of the checks of the stub docs, in their order; None when the inputs are valid."""
    x, y = c["x"], c["y"]
    e = grid_error("x", x, 3 if item == "spline_periodic" else 2)
    e = e or values_error("y", y, len(x))
    if e:
        return e
    if item == "hermite":
        e = values_error("d", c["d"], len(x))
        if e:
            return e
    if item in ("spline_clamped", "spline_second"):
        ends = c["clamp"] if item == "spline_clamped" else c["second"]
        if not all(math.isfinite(v) for v in ends):
            return "InvalidInput:end"
    if item == "spline_periodic" and y[0] != y[-1]:
        return "InvalidInput:y"
    return None


def end_of(item, c):
    if item == "spline_clamped":
        return c["clamp"]
    if item == "spline_second":
        return c["second"]
    if item == "hermite":
        return c["d"]
    return None


def slopes_exact(item, x, y, extra):
    X, Y = [fr(v) for v in x], [fr(v) for v in y]
    if item == "hermite":
        return [fr(v) for v in extra]
    if item in SPLINES:
        kind = SPLINES[item]
        end = (kind,) if extra is None else (kind, fr(extra[0]), fr(extra[1]))
        return M.spline_exact(X, Y, end)
    if item == "spline_periodic":
        return M.periodic_exact(X, Y)
    if item == "pchip":
        return M.pchip(X, Y, Fraction)
    if item == "akima":
        return M.akima(X, Y, Fraction)
    if item == "makima":
        return M.akima(X, Y, Fraction, modified=True)
    raise ValueError(item)


def slopes_mp(item, x, y, extra):
    X, Y = [mpmath.mpf(v) for v in x], [mpmath.mpf(v) for v in y]
    if item == "hermite":
        return [mpmath.mpf(v) for v in extra]
    if item in SPLINES:
        kind = SPLINES[item]
        end = (kind,) if extra is None else (kind, extra[0], extra[1])
        return M.spline_mp(x, y, end)
    if item == "spline_periodic":
        return M.periodic_mp(x, y)
    if it
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 26981 bytes)
