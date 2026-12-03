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

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import sys
from fractions import Fraction
from itertools import pairwise
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence
    from typing import TypedDict

    type Scalar = float | Fraction | np.float32 | np.float64 | mpmath.mpf
    type Rows = list[list[str]]

    class Case(TypedDict):
        """Describe one-dimensional inputs and boundary data."""

        case: str
        x: list[float]
        y: list[float]
        d: Sequence[float] | None
        clamp: tuple[float, float] | None
        second: tuple[float, float] | None

    class GridCase(TypedDict):
        """Describe a rectilinear grid and its sampled surface."""

        case: str
        x: list[float]
        y: list[float]
        z: list[float]


def refresh_source_hashes() -> None:
    """Refresh source provenance after edits, verifying all fixture bytes first."""
    root = pathlib.Path(__file__).resolve().parents[2]
    manifest = root / "tests" / "fixtures" / "MANIFEST"
    lines = manifest.read_text(encoding="utf-8").splitlines()
    updated = []
    sources = {"tools/oracle/methods.py", "tools/oracle/gen_fixtures.py"}
    for line in lines:
        if not line or line.startswith("#"):
            updated.append(line)
            continue
        digest, count, name = line.split()
        actual = hashlib.sha256((root / name).read_bytes()).hexdigest()
        if name in sources:
            updated.append(f"{actual}  {count}  {name}")
        elif actual != digest:
            msg = f"fixture changed: {name}; regenerate rather than refresh"
            raise SystemExit(msg)
        else:
            updated.append(line)
    manifest.write_text("\n".join(updated) + "\n", encoding="utf-8")


# This provenance-only command needs no numerical oracle dependencies.
if __name__ == "__main__" and sys.argv[1:] == ["--refresh-source-hashes"]:
    refresh_source_hashes()
    raise SystemExit(0)


# Load optional oracle dependencies only after the provenance-only exit above.
mpmath = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
interpolate = importlib.import_module("scipy.interpolate")

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
methods = importlib.import_module("methods")

ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
mpmath.mp.dps = 60

TYPES = {
    "f64": {
        "np": np.float64,
        "eps": 2.0**-52,
        "max": float(np.finfo(np.float64).max),
        "suffix": "",
    },
    "f32": {
        "np": np.float32,
        "eps": 2.0**-23,
        "max": float(np.finfo(np.float32).max),
        "suffix": "_f32",
    },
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


def poly(t: float) -> float:
    """Evaluate the cubic polynomial used by the smooth cases."""
    return 1.0 - t + 0.5 * t * t + 0.25 * t * t * t


def dpoly(t: float) -> float:
    """Evaluate the first derivative of the case polynomial."""
    return -1.0 + t + 0.75 * t * t


def ddpoly(t: float) -> float:
    """Evaluate the second derivative of the case polynomial."""
    return 1.0 + 1.5 * t


def base_cases() -> list[Case]:
    """(case, x, y, given slopes for hermite, clamped ends, second-derivative ends)."""
    out = []

    def add(
        name: str,
        x: Sequence[float],
        y: Sequence[float],
        d: Sequence[float] | None = None,
        *,
        clamp: tuple[float, float] = (0.5, -1.25),
        **ends: tuple[float, float],
    ) -> None:
        out.append(
            {
                "case": name,
                "x": list(x),
                "y": list(y),
                "d": d,
                "clamp": clamp,
                "second": ends.get("second", (2.0, -3.0)),
            }
        )

    add("01-two-points", [0.0, 1.0], [1.0, 3.0], d=[0.5, -1.0])
    add("02-three-points", [0.0, 0.5, 2.0], [1.0, -1.0, 2.0], d=[0.0, 1.5, -2.0])
    xs = [0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0]
    add(
        "03-smooth",
        xs,
        [1.0 / (1.0 + t * t) for t in xs],
        d=[-2.0 * t / (1.0 + t * t) ** 2 for t in xs],
    )
    add(
        "04-uneven",
        [0.0, 1e-3, 1e-3 + 2.0**-10, 0.75, 100.0, 100.5, 1000.0],
        [0.3, -0.2, 1.5, 2.0, -7.0, 0.0, 3.0],
        d=[1.0, -2.0, 0.5, 0.0, 3.0, -1.0, 0.25],
    )
    add(
        "05-flat-and-sign-changes",
        [float(i) for i in range(9)],
        [0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, 2.0, 2.0],
        d=[0.0, 0.5, 0.0, -0.5, -1.0, 0.0, 0.0, 1.5, 0.0],
    )
    add(
        "06-monotone-steep",
        [0.0, 1.0, 2.0, 3.0, 3.5, 4.0, 6.0, 8.0],
        [0.0, 0.01, 0.02, 0.5, 5.0, 5.01, 5.02, 9.0],
        d=[0.01, 0.01, 0.1, 4.0, 4.0, 0.01, 0.5, 2.0],
    )
    add(
        "07-large",
        [1e9, 2e9, 3.5e9, 4e9, 6e9],
        [1e30, -2e30, 5e29, 3e30, 1e30],
        d=[1e21, -1e21, 2e21, 0.0, -3e20],
        clamp=(1e21, -2e21),
        second=(1e12, -1e12),
    )
    add(
        "08-tiny",
        [0.0, 1e-5, 3e-5, 4e-5, 7e-5],
        [1e-25, 3e-25, -2e-25, 0.0, 5e-26],
        d=[2e-20, 0.0, -1e-20, 1e-20, 0.0],
        clamp=(1e-20, -1e-20),
        second=(1e-15, 2e-15),
    )
    far = [1e6 + v for v in (0.0, 0.125, 0.25, 0.5, 0.625, 1.0)]
    add(
        "09-far-from-origin",
        far,
        [2.0, 2.5, 1.0, 0.0, -1.0, 0.5],
        d=[1.0, 0.0, -4.0, -2.0, 0.0, 3.0],
    )
    px = [-1.0, -0.5, 0.0, 0.25, 1.0, 2.0]
    add(
        "10-cubic-polynomial",
        px,
        [poly(t) for t in px],
        d=[dpoly(t) for t in px],
        clamp=(dpoly(px[0]), dpoly(px[-1])),
        second=(ddpoly(px[0]), ddpoly(px[-1])),
    )
    add("11-overflow-f32", [0.0, 1e-5, 2e-5, 3e-5], [0.0, 1e36, -1e36, 0.0])
    return out


def periodic_cases() -> list[Case]:
    """Build valid periodic grids with matching end values."""
    out = []

    def add(name: str, x: Sequence[float], y: Sequence[float]) -> None:
        out.append(
            {"case": name, "x": list(x), "y": list(y), "d": None, "clamp": None, "second": None}
        )

    add("01-three-points", [0.0, 1.0, 3.0], [1.0, -1.0, 1.0])
    xs = [0.0, 0.5, 1.25, 2.0, 3.0, 4.0, 5.0, 6.25]
    ys = [math.sin(t) for t in xs]
    ys[-1] = ys[0]
    add("02-sine", xs, ys)
    add("03-uneven", [0.0, 1e-3, 0.5, 0.75, 4.0], [0.5, 0.25, -1.0, 2.0, 0.5])
    add(
        "04-far-from-origin",
        [1e6 + v for v in (0.0, 0.125, 0.5, 0.75, 1.0)],
        [1.0, 2.0, -1.0, 0.0, 1.0],
    )
    add("05-large", [1e9, 2e9, 3.5e9, 4e9, 6e9], [1e30, -2e30, 5e29, 3e30, 1e30])
    add("06-tiny", [0.0, 1e-5, 3e-5, 4e-5, 7e-5], [1e-25, 3e-25, -2e-25, 0.0, 1e-25])
    add("07-constant", [0.0, 1.0, 2.0, 4.0], [3.0, 3.0, 3.0, 3.0])
    return out


def error_cases(item: str) -> list[Case]:
    """Build invalid inputs for the selected one-dimensional method."""
    out = []

    def add(
        name: str,
        x: Sequence[float],
        y: Sequence[float],
        d: Sequence[float] | None = None,
        *,
        clamp: tuple[float, float] = (0.5, 1.0),
        **ends: tuple[float, float],
    ) -> None:
        out.append(
            {
                "case": name,
                "x": list(x),
                "y": list(y),
                "d": d,
                "clamp": clamp,
                "second": ends.get("second", (0.5, 1.0)),
            }
        )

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
        add(
            "e08-nan-end",
            [0.0, 1.0, 2.0, 3.0],
            [1.0, 2.0, 3.0, 1.0],
            clamp=(NAN, 1.0),
            second=(0.0, INF),
        )
    if item == "hermite":
        add("e09-nan-slope", [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 3.0, 1.0], d=[0.0, NAN, 0.0, 0.0])
    return out


def grid_cases() -> list[GridCase]:
    """Build valid rectilinear grids and sampled surfaces."""
    out = []

    def add(
        name: str, x: Sequence[float], y: Sequence[float], f: Callable[[float, float], float]
    ) -> None:
        z = [f(a, b) for a in x for b in y]
        out.append({"case": name, "x": list(x), "y": list(y), "z": z})

    add(
        "01-two-by-two",
        [0.0, 1.0],
        [0.0, 2.0],
        lambda a, b: [1.0, 2.0, 3.0, 5.0][int(a) * 2 + int(b / 2)],
    )
    add(
        "02-three-by-four",
        [0.0, 0.5, 2.0],
        [-1.0, 0.0, 1.0, 3.0],
        lambda a, b: 1.0 + a - 2.0 * b + a * b + 0.5 * a * a * b,
    )
    add(
        "03-uneven",
        [0.0, 0.1, 0.35, 1.0, 1.5],
        [0.0, 0.25, 0.5, 2.0, 2.25, 4.0],
        lambda a, b: math.sin(a + 0.5 * b) * math.exp(-0.25 * b),
    )
    add(
        "04-far-from-origin",
        [1e6 + v for v in (0.0, 0.25, 0.5, 1.0)],
        [-2e5 + v for v in (0.0, 0.125, 0.5, 0.75, 1.0)],
        lambda a, b: (a - 1e6) * 2.0 - (b + 2e5) ** 2,
    )
    add(
        "05-large",
        [1e9, 2e9, 4e9, 5e9],
        [0.0, 1.0, 3.0, 4.0],
        lambda a, b: 1e30 * ((a / 1e9) - 0.5 * b + 0.25 * (a / 1e9) * b),
    )
    add(
        "06-cubic-tensor",
        [-1.0, -0.5, 0.0, 0.5, 1.5],
        [0.0, 0.25, 1.0, 2.0],
        lambda a, b: poly(a) * (1.0 + b * b * b - b),
    )
    return out


def grid_error_cases() -> list[GridCase]:
    """Build invalid rectilinear grids and value buffers."""
    return [
        {"case": "e01-too-few-x", "x": [0.0], "y": [0.0, 1.0], "z": [1.0, 2.0]},
        {"case": "e02-y-not-increasing", "x": [0.0, 1.0], "y": [0.0, 0.0, 1.0], "z": [1.0] * 6},
        {"case": "e03-short-z", "x": [0.0, 1.0], "y": [0.0, 1.0], "z": [1.0, 2.0, 3.0]},
        {"case": "e04-nan-z", "x": [0.0, 1.0], "y": [0.0, 1.0], "z": [1.0, 2.0, 3.0, NAN]},
    ]


# ---------------------------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------------------------


def rnd(v: Scalar, tname: str) -> float:
    """Round an input to the fixture type before exact evaluation."""
    if tname == "f32":
        with np.errstate(over="ignore"):
            return float(np.float32(v))
    return float(v)


def fr(v: Scalar) -> Fraction:
    """Convert a binary value to its exact rational representation."""
    return Fraction(v)


def mpf_of(q: Scalar) -> mpmath.mpf:
    """Convert a rational or binary value to the route S precision."""
    if isinstance(q, Fraction):
        return mpmath.mpf(q.numerator) / q.denominator
    return mpmath.mpf(q)


def fmt(v: Scalar | None) -> str:
    """Format a fixture field, including absent and nonfinite values."""
    if v is None:
        return "-"
    v = float(v)
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def fmt_list(vs: Iterable[Scalar | None]) -> str:
    """Format a comma-separated sequence of fixture values."""
    return ",".join(fmt(v) for v in vs)


def k_of(ratio: float) -> int:
    """Choose a power-of-two tolerance covering the float mirror error."""
    if not ratio < 2.0**40:
        msg = f"float mirror error ratio {ratio}: the float form fails on a row"
        raise SystemExit(msg)
    k = K_MIN
    while k < 8 * ratio:
        k *= 2
    return k


def ratio_of(fval: Scalar, exact: Fraction, scale: Scalar, eps: float) -> float:
    """|fval - exact| / (eps * scale), with fval a numpy scalar of the type (or a float)."""
    f = float(fval)
    if not math.isfinite(f):
        return math.inf
    err = abs(Fraction(f) - exact)
    if scale == 0:
        return 0.0 if err == 0 else math.inf
    return float(err / (Fraction(eps) * scale))


def check_s(o: Scalar, s: mpmath.mpf, scale: Scalar, what: str) -> None:
    """Check the independent high-precision result against route O."""
    diff = abs(mpf_of(o) - s)
    bound = mpmath.mpf(10) ** -40 * max(mpf_of(scale), mpmath.mpf(10) ** -300)
    if diff > bound:
        msg = f"route S differs from route O: {what}: O={float(o)!r} S={float(s)!r}"
        raise SystemExit(msg)


def grid_error(name: str, x: Sequence[float], min_points: int) -> str | None:
    """Return the first grid error, or None for a valid grid."""
    if len(x) < min_points:
        return f"TooFewPoints:{name}"
    for i, v in enumerate(x):
        if not math.isfinite(v):
            return f"NotFinite:{name}:{i}"
        if i > 0 and not v > x[i - 1]:
            return f"NotIncreasing:{name}:{i}"
    return None


def values_error(name: str, v: Sequence[float], n: int) -> str | None:
    """Return a length or finiteness error, or None for valid values."""
    if len(v) != n:
        return f"LengthMismatch:{name}"
    for i, w in enumerate(v):
        if not math.isfinite(w):
            return f"NotFinite:{name}:{i}"
    return None


def input_error(item: str, c: Case) -> str | None:
    """Return the first input error in the order of the stub checks, or None."""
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


def end_of(item: str, c: Case) -> Sequence[float] | None:
    """Select the given slopes or boundary values of a case."""
    if item == "spline_clamped":
        return c["clamp"]
    if item == "spline_second":
        return c["second"]
    if item == "hermite":
        return c["d"]
    return None


def slopes_exact(
    item: str, x: Sequence[float], y: Sequence[float], extra: Sequence[float] | None
) -> list[Fraction]:
    """Compute slopes with route O using exact rational arithmetic."""
    X, Y = [fr(v) for v in x], [fr(v) for v in y]
    if item == "hermite":
        return [fr(v) for v in extra]
    if item in SPLINES:
        kind = SPLINES[item]
        end = (kind,) if extra is None else (kind, fr(extra[0]), fr(extra[1]))
        return methods.spline_exact(X, Y, end)
    if item == "spline_periodic":
        return methods.periodic_exact(X, Y)
    if item == "pchip":
        return methods.pchip(X, Y, Fraction)
    if item == "akima":
        return methods.akima(X, Y, Fraction)
    if item == "makima":
        return methods.akima(X, Y, Fraction, modified=True)
    raise ValueError(item)


def slopes_mp(
    item: str, x: Sequence[float], y: Sequence[float], extra: Sequence[float] | None
) -> list[mpmath.mpf]:
    """Compute slopes with the independent high-precision route S."""
    X, Y = [mpmath.mpf(v) for v in x], [mpmath.mpf(v) for v in y]
    if item == "hermite":
        return [mpmath.mpf(v) for v in extra]
    if item in SPLINES:
        kind = SPLINES[item]
        end = (kind,) if extra is None else (kind, extra[0], extra[1])
        return methods.spline_mp(x, y, end)
    if item == "spline_periodic":
        return methods.periodic_mp(x, y)
    if item == "pchip":
        return methods.pchip(X, Y, mpmath.mpf)
    if item == "akima":
        return methods.akima(X, Y, mpmath.mpf)
    if item == "makima":
        return methods.akima(X, Y, mpmath.mpf, modified=True)
    raise ValueError(item)


def slopes_float(
    item: str,
    x: Sequence[float],
    y: Sequence[float],
    extra: Sequence[float] | None,
    T: Callable[[Scalar], Scalar],
) -> list[Scalar]:
    """Compute slopes with the fixture type and specified operation order."""
    with np.errstate(all="ignore"):
        X, Y = [T(v) for v in x], [T(v) for v in y]
        if item == "hermite":
            return [T(v) for v in extra]
        if item in SPLINES:
            kind = SPLINES[item]
            end = (kind,) if extra is None else (kind, T(extra[0]), T(extra[1]))
            return methods.spline_float(X, Y, end, T)
        if item == "spline_periodic":
            return methods.periodic_float(X, Y, T)
        if item == "pchip":
            return methods.pchip(X, Y, T)
        if item == "akima":
            return methods.akima(X, Y, T)
        if item == "makima":
            return methods.akima(X, Y, T, modified=True)
    raise ValueError(item)


def scipy_1d(
    item: str, x: Sequence[float], y: Sequence[float], extra: Sequence[float] | None
) -> interpolate.PPoly | None:
    """Construct the independent scipy interpolator for route X."""
    xa, ya = np.array(x), np.array(y)
    if item == "hermite":
        return interpolate.CubicHermiteSpline(xa, ya, np.array(extra), extrapolate=True)
    if item in SPLINES:
        kind = SPLINES[item]
        bc = {"not_a_knot": "not-a-knot", "natural": "natural"}.get(kind)
        if kind == "clamped":
            bc = ((1, extra[0]), (1, extra[1]))
        if kind == "second":
            bc = ((2, extra[0]), (2, extra[1]))
        return interpolate.CubicSpline(xa, ya, bc_type=bc, extrapolate=True)
    if item == "spline_periodic":
        # scipy continues a periodic spline periodically outside; the crate uses the end piece
        return interpolate.CubicSpline(xa, ya, bc_type="periodic", extrapolate=True)
    if item == "pchip":
        return interpolate.PchipInterpolator(xa, ya, extrapolate=True)
    if item in ("akima", "makima"):
        # scipy's default for Akima is no extrapolation; the crate's EndPiece is extrapolate=True
        return interpolate.Akima1DInterpolator(xa, ya, method=item, extrapolate=True)
    return None


class Stats:
    """Track route agreement, tolerances and excluded numerical cases."""

    def __init__(self) -> None:
        """Initialize route counts and numerical diagnostics."""
        self.x_checked = {}
        self.x_differ = {}
        self.x_skipped = {}
        self.max_k = {}
        self.naive_fail = 0
        self.left_out = 0

    def x(self, item: str, ok: object) -> None:
        """Record a route X agreement or difference for a method."""
        key = "x_checked" if ok else "x_differ"
        getattr(self, key)[item] = getattr(self, key).get(item, 0) + 1

    def skip(self, item: str) -> None:
        """Record a case without an applicable route X calculation."""
        self.x_skipped[item] = self.x_skipped.get(item, 0) + 1

    def k(self, item: str, tname: str, k: int) -> None:
        """Record the largest tolerance factor for a method and type."""
        key = (item, tname)
        self.max_k[key] = max(self.max_k.get(key, 0), k)


def x_close(xv: Scalar, o: Scalar, scale: Scalar) -> bool:
    """Check route X within its coarse scale-relative tolerance."""
    return abs(float(xv) - float(o)) <= 1e-9 * float(scale) + 1e-300


# ---------------------------------------------------------------------------------------------
# 1-D rows
# ---------------------------------------------------------------------------------------------


def densify(points: Sequence[tuple[Fraction, ...]], density: int) -> list[tuple[Fraction, ...]]:
    """Keep samples and insert density - 1 exact samples along each adjacent segment."""
    out = list(points)
    for left, right in pairwise(points):
        out.extend(
            tuple(a + (b - a) * Fraction(j, density) for a, b in zip(left, right, strict=True))
            for j in range(1, density)
        )
    return out


def integral_samples(
    pairs: Sequence[tuple[Fraction, Fraction]], density: int
) -> list[tuple[Fraction, Fraction]]:
    """Keep each interval and sample shorter intervals with the same starting point."""
    return list(pairs) + [
        (a, a + (b - a) * Fraction(j, density))
        for a, b in pairs
        for j in range(1, density)
    ]


def slope_cases(c: Case, density: int) -> list[Case]:
    """Sample intermediate input stencils without increasing the size of each solve.

    Stencils share the original knots and add intermediate knots and sampled values.
    Their union subdivides every original piece density ways.
    Invalid inputs are retained once, rather than interpolating their error data.
    """
    if grid_error("x", c["x"], 2) or values_error("y", c["y"], len(c["x"])):
        return [c]
    out = [c]
    for j in range(1, density):
        weight = Fraction(j, density)

        def sample(values: Sequence[float], weight: Fraction = weight) -> list[float]:
            return [v for a, b in pairwise(values)
                    for v in (a, float(fr(a) + (fr(b) - fr(a)) * weight))] + [values[-1]]

        values = stencil_values(c, weight)
        out.append({**c, "case": f"{c['case']}-density-{j}", "x": sample(c["x"]),
                    "y": values, "d": None if c["d"] is None else sample(c["d"])})
    return out


def stencil_values(c: Case, weight: Fraction) -> list[float]:
    """Sample Hermite data, or curved segments when no derivatives were supplied."""
    x, y = [fr(v) for v in c["x"]], [fr(v) for v in c["y"]]
    d = None if c["d"] is None else [fr(v) for v in c["d"]]
    values = []
    for i, (a, b) in enumerate(pairwise(y)):
        if d is None:
            value = a + (b - a) * weight * (1 + (1 - weight) / 4)
        else:
            point = x[i] + (x[i + 1] - x[i]) * weight
            value = methods.hermite_local((x, y, d), i, point, T=Fraction)[0]
        values.extend((float(a), float(value)))
    return values + [float(y[-1])]


def queries(x: Sequence[float], density: int = 1) -> tuple[list[Fraction], list[Fraction]]:
    """Return knots, piece midpoints, quarter points and outside queries.

    Outside queries lie half a piece and two spans beyond each side.
    """
    n = len(x)
    X = [fr(v) for v in x]
    ts = list(X)
    ts += [(X[i] + X[i + 1]) / 2 for i in range(n - 1)]
    ts += [X[0] + (X[1] - X[0]) / 4, X[n - 1] - (X[n - 1] - X[n - 2]) / 4]
    span = X[n - 1] - X[0]
    ts_out = [X[0]-(X[1]-X[0])/2, X[n-1]+(X[n-1]-X[n-2])/2, X[0]-2*span, X[n-1]+2*span]
    if density > 1:
        ts += [p[0] for p in densify([(q,) for q in sorted(set(ts))], density)
               if p[0] not in ts]
        ts_out += [p[0] for p in densify([(q,) for q in sorted(ts_out)], density)
                   if p[0] not in ts_out]
    return ts, ts_out


class _OneDCase:
    """Evaluate one case with shared inputs and independent row stages."""

    def __init__(self, tname: str, stats: Stats, item: str, c: Case, density: int = 1) -> None:
        """Bind the case inputs and diagnostics."""
        self.tname = tname
        self.stats = stats
        self.item = item
        self.c = c
        self.density = density

    def _append_integral(self, ext: str, a: Fraction, b: Fraction) -> None:
        av, bv = rnd(float(a), self.tname), rnd(float(b), self.tname)
        A, B = fr(av), fr(bv)
        if ext == "error":
            self.integral_rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.es, ext, fmt(av),
                    fmt(bv), "OutsideGrid", "-", "-", "-",
                ]
            )
            return
        if self.item == "linear":
            val = methods.linear_integral(self.X, self.Y, A, B, Fraction)
            sval = methods.integral_quad_mp(self.x, self.y, None, (av, bv), linear=True)
            va = methods.linear_local(
                self.X, self.Y, methods.find_interval(self.X, A), A, Fraction
            )[0]
            vb = methods.linear_local(
                self.X, self.Y, methods.find_interval(self.X, B), B, Fraction
            )[0]
        else:
            val = methods.hermite_integral((self.X, self.Y, self.d_exact), A, B, T=Fraction)
            sval = methods.integral_quad_mp(
                self.x, self.y, [mpf_of(q) for q in self.d_exact], (av, bv)
            )
            va = methods.hermite_local(
                (self.X, self.Y, self.d_exact), methods.find_interval(self.X, A), A, T=Fraction
            )[0]
            vb = methods.hermite_local(
                (self.X, self.Y, self.d_exact), methods.find_interval(self.X, B), B, T=Fraction
            )[0]
        scale = max(abs(val), abs(B - A) * max(self.ymax, abs(va), abs(vb)))
        check_s(val, sval, scale, f"{self.item} {self.c['case']} integral {av} {bv}")
        if self.tmax / 100 < scale and abs(val) < self.tmax * 100:
            self.stats.left_out += 1
            return
        if abs(val) > self.tmax:
            self.integral_rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.es, ext, fmt(av),
                    fmt(bv), "OutOfRange:value", "-", "-", "-",
                ]
            )
            return
        with np.errstate(all="ignore"):
            Xt, Yt = [self.T(q) for q in self.x], [self.T(q) for q in self.y]
            if self.item == "linear":
                fval = methods.linear_integral(Xt, Yt, self.T(av), self.T(bv), self.T)
            else:
                fval = methods.hermite_integral(
                    (Xt, Yt, self.d_f), self.T(av), self.T(bv), T=self.T
                )
        k = k_of(ratio_of(fval, val, scale, self.eps))
        self.stats.k(self.item, self.tname, k)
        if self.sp is not None:
            self.stats.x(self.item, x_close(self.sp.integrate(av, bv), val, scale))
        self.integral_rows.append(
            [
                self.item, self.c["case"], self.xs, self.ys, self.es, ext, fmt(av), fmt(bv),
                "-", fmt(float(val)), fmt(float(scale)), str(k),
            ]
        )

    def _append_point(self, ext: str, tq: Fraction) -> None:
        tv = rnd(float(tq), self.tname)
        tf = fr(tv)
        if self.over:  # the slope method fails before the point is looked at
            self.point_rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.es, ext, fmt(tv),
                    "OutOfRange:d",
                ]
                + ["-"] * 7
            )
            return
        if ext == "error" and (tf < self.X[0] or tf > self.X[-1]):
            self.point_rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.es, ext, fmt(tv),
                    "OutsideGrid",
                ]
                + ["-"] * 7
            )
            return
        i = methods.find_interval(self.X, tf)
        h = self.X[i + 1] - self.X[i]
        if self.item == "linear":
            v, v1 = methods.linear_local(self.X, self.Y, i, tf, Fraction)
            v2 = None
            tm = mpmath.mpf(tv)
            sv = (tm - mpf_of(self.X[i])) / mpf_of(h)
            check_s(
                v,
                (1 - sv) * mpf_of(self.Y[i]) + sv * mpf_of(self.Y[i + 1]),
                max(abs(v), self.ymax),
                "linear value",
            )
        else:
            v, v1, v2 = methods.hermite_local((self.X, self.Y, self.d_exact), i, tf, T=Fraction)
            sv, s1, s2 = methods.hermite_basis_mp(
                self.x, self.y, [mpf_of(q) for q in self.d_exact], tv
            )
            check_s(
                v,
                sv,
                max(abs(v), self.ymax),
                f"{self.item} {self.c['case']} value at {tv}",
            )
            check_s(v1, s1, max(abs(v1), self.smax), f"{self.item} {self.c['case']} d1 at {tv}")
            check_s(v2, s2, max(abs(v2), self.smax / h), f"{self.item} {self.c['case']} d2 at {tv}")
        big = max(abs(q) for q in (v, v1, v2) if q is not None)
        if self.tmax / 100 < big < self.tmax * 100:
            self.stats.left_out += 1
            return
        if big > self.tmax:
            self.point_rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.es, ext, fmt(tv),
                    "OutOfRange:value",
                ]
                + ["-"] * 7
            )
            return
        if self.item == "linear":
            dterm = abs(self.sec[i])
        else:
            dterm = max(abs(self.d_exact[i]), abs(self.d_exact[i + 1]))
        s0 = max(abs(v), self.ymax, max(h, abs(tf - self.X[i])) * dterm)
        s1v = max(abs(v1), self.smax)
        s2v = None if v2 is None else max(abs(v2), s1v / h)
        with np.errstate(all="ignore"):
            Xt, Yt = [self.T(q) for q in self.x], [self.T(q) for q in self.y]
            if self.item == "linear":
                fv, f1 = methods.linear_local(Xt, Yt, i, self.T(tv), self.T)
                ratios = [ratio_of(fv, v, s0, self.eps), ratio_of(f1, v1, s1v, self.eps)]
            else:
                fv, f1, f2 = methods.hermite_local((Xt, Yt, self.d_f), i, self.T(tv), T=self.T)
                ratios = [
                    ratio_of(fv, v, s0, self.eps), ratio_of(f1, v1, s1v, self.eps),
                    ratio_of(f2, v2, s2v, self.eps),
                ]
        if not max(ratios) < 2.0**40:
            print(
                f"FAIL {self.tname} {self.item} {self.c['case']} t={tv} "
                f"ratios={ratios} exact={float(v)},{float(v1)},{v2 and float(v2)}",
                file=sys.stderr,
            )
        k = k_of(max(ratios))
        self.stats.k(self.item, self.tname, k)
        self._check_point(i, tv, (v, v1, v2), (s0, s1v, s2v, k, tf))
        self.point_rows.append(
            [
                self.item, self.c["case"], self.xs, self.ys, self.es, ext, fmt(tv), "-",
                fmt(float(v)), fmt(float(v1)), fmt(None if v2 is None else float(v2)),
                fmt(float(s0)), fmt(float(s1v)), fmt(None if s2v is None else float(s2v)),
                str(k),
            ]
        )

    def _prepare_slopes(self) -> None:
        self.n = len(self.x)
        self.X = [fr(v) for v in self.x]
        self.Y = [fr(v) for v in self.y]
        self.sec = methods.secants(self.X, self.Y)
        if self.item == "linear":
            self.d_exact = None
        else:
            self.d_exact = slopes_exact(self.item, self.x, self.y, self.extra)
            d_mp = slopes_mp(self.item, self.x, self.y, self.extra)
            self.dscale = max([abs(v) for v in self.sec] + [abs(v) for v in self.d_exact])
            for j in range(self.n):
                check_s(
                    self.d_exact[j], d_mp[j], self.dscale, f"{self.item} {self.c['case']} d[{j}]"
                )
        self.over = any(abs(v) > self.tmax for v in self.sec) or (
            self.d_exact is not None and any(abs(v) > self.tmax for v in self.d_exact)
        )
        self._append_slopes()

    def _append_slopes(self) -> None:
        if self.item in SLOPE_ITEMS:
            if self.over:
                self.slopes_rows.append(
                    [
                        self.item, self.c["case"], self.xs, self.ys, self.es, "OutOfRange:d",
                        "-", "-", "-",
                    ]
                )
            else:
                self.d_f = slopes_float(self.item, self.x, self.y, self.extra, self.T)
                ratio = max(
                    ratio_of(self.d_f[j], self.d_exact[j], self.dscale, self.eps)
                    for j in range(self.n)
                )
                if not ratio < 2.0**40:
                    print(
                        f"FAIL slopes {self.tname} {self.item} {self.c['case']} "
                        f"{[float(q) for q in self.d_f]}",
                        file=sys.stderr,
                    )
                k = k_of(ratio)
                self.stats.k(self.item, self.tname, k)
                self.slopes_rows.append(
                    [
                        self.item, self.c["case"], self.xs, self.ys, self.es, "-",
                        fmt_list(float(v)for v in self.d_exact), fmt(float(self.dscale)),
                        str(k),
                    ]
                )

    def _check_point(self, i: int, tv: float, values: tuple, scales: tuple) -> None:
        v, v1, v2 = values
        s0, s1v, s2v, k, tf = scales
        # The naive form: the cubic in powers of t (coefficients about 0).
        if (
            self.item == "hermite"
            and self.tname == "f64"
            and naive_value(self.x, self.y, self.extra, i, tv) > k * self.eps * float(s0)
        ):
            self.naive_misses += 1
        if self.sp is not None:
            ok = x_close(self.sp(tv), v, s0) and x_close(self.sp(tv, 1), v1, s1v)
            if v2 is not None:
                ok = ok and x_close(self.sp(tv, 2), v2, s2v)
            self.stats.x(self.item, ok)
        elif self.item == "linear" and self.tname == "f64" and self.X[0] <= tf <= self.X[-1]:
            self.stats.x(self.item, x_close(np.interp(tv, self.x, self.y), v, s0))

    def _prepare_inputs(self) -> str | None:
        t = TYPES[self.tname]
        self.T, self.eps, self.tmax = t["np"], t["eps"], t["max"]
        self.slopes_rows, self.point_rows, self.integral_rows = [], [], []
        self.naive_misses = 0
        self.x = [rnd(v, self.tname) for v in self.c["x"]]
        self.y = [rnd(v, self.tname) for v in self.c["y"]]
        self.extra = end_of(self.item, self.c)
        if self.extra is not None:
            self.extra = [rnd(v, self.tname) for v in self.extra]
        cc = dict(
            self.c,
            x=self.x,
            y=self.y,
            d=self.extra if self.item == "hermite" else self.c["d"],
            clamp=self.extra if self.item == "spline_clamped" else self.c["clamp"],
            second=self.extra if self.item == "spline_second" else self.c["second"],
        )
        err = input_error(self.item, cc)
        self.xs, self.ys = fmt_list(self.x), fmt_list(self.y)
        self.es = (
            "-"
            if self.extra is None or self.item not in ("hermite", "spline_clamped", "spline_second")
            else fmt_list(self.extra)
        )
        return err

    def _append_input_error(self, err: str) -> None:
        if self.item in SLOPE_ITEMS:
            self.slopes_rows.append(
                [self.item, self.c["case"], self.xs, self.ys, self.es, err, "-", "-", "-"]
            )
        else:
            self.point_rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.es, "end",
                    fmt(self.x[0]if self.x else 0.0), err,
                ]
                + ["-"] * 7
            )

    def run_slopes(self) -> Rows:
        """Check a refined slope stencil through the O, S, float and X routes."""
        error = self._prepare_inputs()
        if error:
            self._append_input_error(error)
            return self.slopes_rows
        self._prepare_slopes()
        if self.tname == "f64" and not self.over:
            try:
                sp = scipy_1d(self.item, self.x, self.y, self.extra)
            except ValueError:
                self.stats.skip(self.item)
            else:
                if sp is not None:
                    for x, exact in zip(self.x, self.d_exact, strict=True):
                        self.stats.x(self.item, x_close(sp(x, 1), exact, self.dscale))
        return self.slopes_rows

    def run(self) -> tuple[Rows, Rows, Rows, int]:
        """Collect the rows of this case in their original order."""
        err = self._prepare_inputs()
        if err:
            self._append_input_error(err)
            return (self.slopes_rows, self.point_rows, self.integral_rows, self.naive_misses)
        self._prepare_slopes()
        ts, ts_out = queries(self.x, self.density)
        self.sp = None
        if self.tname == "f64" and not self.over:
            try:
                self.sp = scipy_1d(self.item, self.x, self.y, self.extra)
            except ValueError:
                self.stats.skip(self.item)
        self.d_f = (
            None
            if (self.item == "linear" or self.over)
            else slopes_float(self.item, self.x, self.y, self.extra, self.T)
        )
        self.ymax = max(abs(v) for v in self.Y)
        self.smax = max(
            [abs(v) for v in self.sec] + ([abs(v) for v in self.d_exact] if self.d_exact else [])
        )
        for ext, tlist in (("end", ts + ts_out), ("error", ts_out[:2])):
            for tq in tlist:
                self._append_point(ext, tq)
            if ext == "end" and self.c["case"].startswith("01"):
                self.point_rows.append(
                    [
                        self.item, self.c["case"], self.xs, self.ys, self.es, ext, "nan",
                        "InvalidInput:t",
                    ]
                    + ["-"] * 7
                )
        if self.over:
            self.integral_rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.es, "end",
                    fmt(self.x[0]), fmt(self.x[-1]), "OutOfRange:d", "-", "-", "-",
                ]
            )
            return (self.slopes_rows, self.point_rows, self.integral_rows, self.naive_misses)
        pairs = [
            (self.X[0], self.X[-1]), ((self.X[0]+self.X[1])/2, (self.X[-2]+self.X[-1])/2),
            (self.X[0]+(self.X[1]-self.X[0])/4, (self.X[0]+self.X[1])/2),
            (self.X[-1], self.X[0]),
            (self.X[0]-(self.X[1]-self.X[0]), self.X[-1]+(self.X[-1]-self.X[-2])),
        ]
        outside_pairs = integral_samples(pairs[4:], self.density)
        pairs = integral_samples(pairs, self.density)
        for ext, plist in (("end", pairs), ("error", outside_pairs)):
            for a, b in plist:
                self._append_integral(ext, a, b)
        return (self.slopes_rows, self.point_rows, self.integral_rows, self.naive_misses)


def _one_d_case(tname: str, stats: Stats, item: str, c: Case) -> tuple[Rows, Rows, Rows, int]:
    return _OneDCase(tname, stats, item, c).run()


def one_d(tname: str, stats: Stats, density: int = 1) -> tuple[Rows, Rows, Rows]:
    """Collect slope, point and integral rows for one fixture type."""
    slopes_rows, point_rows, integral_rows = [], [], []
    naive_misses = 0
    for item in ITEMS_1D:
        print(f"{tname} {item}", file=sys.stderr, flush=True)
        cases = periodic_cases() if item == "spline_periodic" else base_cases()
        if item in ("linear", "hermite"):
            cases = [c for c in cases if c["case"] != "11-overflow-f32"]
        cases = cases + error_cases(item)
        for c in cases:
            slopes, points, integrals, misses = _OneDCase(tname, stats, item, c, density).run()
            slopes_rows.extend(slopes)
            point_rows.extend(points)
            integral_rows.extend(integrals)
            naive_misses += misses
            if item in SLOPE_ITEMS and input_error(item, c) is None:
                for extra in slope_cases(c, density)[1:]:
                    slopes_rows.extend(_OneDCase(tname, stats, item, extra).run_slopes())
    if tname == "f64":
        stats.naive_fail = naive_misses
    return slopes_rows, point_rows, integral_rows


def naive_value(
    x: Sequence[float], y: Sequence[float], d: Sequence[float] | None, i: int, t: float
) -> float:
    """Return the error of the naive power basis against the exact value.

    Expand the local cubic in powers of t about zero in float64.
    """
    X, Y, D = [fr(v) for v in x], [fr(v) for v in y], [fr(v) for v in d]
    exact = methods.hermite_local((X, Y, D), i, fr(t), T=Fraction)[0]
    h = x[i + 1] - x[i]
    s = (y[i + 1] - y[i]) / h
    c2 = (3 * s - 2 * d[i] - d[i + 1]) / h
    c3 = (d[i] + d[i + 1] - 2 * s) / (h * h)
    a = x[i]
    # p(t) = y_i + d_i (t - a) + c2 (t - a)^2 + c3 (t - a)^3 expanded about 0
    k0 = y[i] - d[i] * a + c2 * a * a - c3 * a * a * a
    k1 = d[i] - 2 * c2 * a + 3 * c3 * a * a
    k2 = c2 - 3 * c3 * a
    k3 = c3
    v = k0 + t * (k1 + t * (k2 + t * k3))
    return float(abs(Fraction(v) - exact)) if math.isfinite(v) else math.inf


# ---------------------------------------------------------------------------------------------
# 2-D rows
# ---------------------------------------------------------------------------------------------


def grid_input_error(c: GridCase) -> str | None:
    """Return the first rectilinear grid or values error."""
    e = grid_error("x", c["x"], 2) or grid_error("y", c["y"], 2)
    return e or values_error("z", c["z"], len(c["x"]) * len(c["y"]))


class _TwoDCase:
    """Evaluate one case with shared inputs and independent row stages."""

    def __init__(self, tname: str, stats: Stats, item: str, c: GridCase, density: int = 1) -> None:
        """Bind the case inputs and diagnostics."""
        self.tname = tname
        self.stats = stats
        self.item = item
        self.c = c
        self.density = density

    def _append_point(self, ext: str, a: Fraction, b: Fraction) -> None:
        pa, pb = rnd(float(a), self.tname), rnd(float(b), self.tname)
        A, B = fr(pa), fr(pb)
        if ext == "error":
            self.rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.zs, ext, fmt(pa),
                    fmt(pb), "OutsideGrid",
                ]
                + ["-"] * 7
            )
            return
        if self.item == "bilinear":
            v, vx, vy = methods.bilinear(self.X, self.Y, self.Z, A, B)
            sv = methods.bilinear_mp(self.x, self.y, self.z, pa, pb)
        else:
            v, vx, vy = methods.bicubic_eval(
                (self.X, self.Y), self.Z, (self.zx, self.zy, self.zxy), (A, B), T=Fraction
            )
            sv = methods.bicubic_nested_mp(self.x, self.y, self.z, pa, pb)
        s0, sx, sy = max(abs(v), self.zmax), max(abs(vx), self.sxm), max(abs(vy), self.sym)
        check_s(v, sv[0], s0, f"{self.item} {self.c['case']} value")
        check_s(vx, sv[1], sx, f"{self.item} {self.c['case']} dx")
        check_s(vy, sv[2], sy, f"{self.item} {self.c['case']} dy")
        if self.tmax / 100 < max(s0, sx, sy) < self.tmax * 100:
            self.stats.left_out += 1
            return
        if max(s0, sx, sy) > self.tmax:
            self.rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.zs, ext, fmt(pa),
                    fmt(pb), "OutOfRange:value",
                ]
                + ["-"] * 7
            )
            return
        with np.errstate(all="ignore"):
            self.Xt, self.Yt, self.Zt = (
                [self.T(q) for q in self.x],
                [self.T(q) for q in self.y],
                [self.T(q) for q in self.z],
            )
            if self.item == "bilinear":
                f = methods.bilinear(self.Xt, self.Yt, self.Zt, self.T(pa), self.T(pb))
            else:
                f = methods.bicubic_eval(
                    (self.Xt, self.Yt),
                    self.Zt,
                    (self.fzx, self.fzy, self.fzxy),
                    (self.T(pa), self.T(pb)),
                    T=self.T,
                )
        k = k_of(
            max(
                ratio_of(f[0], v, s0, self.eps),
                ratio_of(f[1], vx, sx, self.eps),
                ratio_of(f[2], vy, sy, self.eps),
            )
        )
        self.stats.k(self.item, self.tname, k)
        if self.sp is not None and (
            self.item == "bilinear"
            or (self.X[0] <= A <= self.X[-1] and self.Y[0] <= B <= self.Y[-1])
        ):
            self.stats.x(self.item, x_close(self.sp(pa, pb), v, s0))
        self.rows.append(
            [
                self.item, self.c["case"], self.xs, self.ys, self.zs, ext, fmt(pa), fmt(pb),
                "-", fmt(float(v)), fmt(float(vx)), fmt(float(vy)), fmt(float(s0)),
                fmt(float(sx)), fmt(float(sy)), str(k),
            ]
        )

    def _prepare_scipy(self) -> None:
        nx, ny = len(self.x), len(self.y)
        self.sp = None
        if self.tname == "f64":
            # Compare against scipy linear grids or interpolating tensor splines.
            # Use cubic degrees and zero smoothing (the interpolating not-a-knot
            # knots). RegularGridInterpolator(method='cubic') of scipy 1.16 was measured to
            # differ from the not-a-knot tensor spline (case 06), so it is not used.
            zz = np.array(self.z).reshape(nx, ny)
            if self.item == "bilinear":
                rgi = interpolate.RegularGridInterpolator(
                    (np.array(self.x), np.array(self.y)),
                    zz,
                    method="linear",
                    bounds_error=False,
                    fill_value=None,
                )

                def sp(
                    a: Fraction, b: Fraction, rgi: interpolate.RegularGridInterpolator = rgi
                ) -> Scalar:
                    return rgi([[a, b]])[0]

                self.sp = sp
            elif nx >= 4 and ny >= 4:
                rbs = interpolate.RectBivariateSpline(
                    np.array(self.x), np.array(self.y), zz, kx=3, ky=3, s=0
                )

                def sp(
                    a: Fraction, b: Fraction, rbs: interpolate.RectBivariateSpline = rbs
                ) -> Scalar:
                    return rbs(a, b)[0][0]

                self.sp = sp
            else:
                self.stats.skip(self.item)

    def run(self) -> Rows:
        """Collect the rows of this case in their original order."""
        t = TYPES[self.tname]
        self.T, self.eps, self.tmax = t["np"], t["eps"], t["max"]
        self.rows = []
        self.x = [rnd(v, self.tname) for v in self.c["x"]]
        self.y = [rnd(v, self.tname) for v in self.c["y"]]
        self.z = [rnd(v, self.tname) for v in self.c["z"]]
        self.xs, self.ys, self.zs = fmt_list(self.x), fmt_list(self.y), fmt_list(self.z)
        err = grid_input_error({"x": self.x, "y": self.y, "z": self.z})
        if err:
            self.rows.append(
                [self.item, self.c["case"], self.xs, self.ys, self.zs, "end", "0.0", "0.0", err]
                + ["-"] * 7
            )
            return self.rows
        self.X, self.Y, self.Z = (
            [fr(v) for v in self.x],
            [fr(v) for v in self.y],
            [fr(v) for v in self.z],
        )
        nx, ny = len(self.x), len(self.y)
        self.zmax = max(abs(v) for v in self.Z)
        secx = [
            abs((self.Z[(i + 1) * ny + j] - self.Z[i * ny + j]) / (self.X[i + 1] - self.X[i]))
            for i in range(nx - 1)
            for j in range(ny)
        ]
        secy = [
            abs((self.Z[i * ny + j + 1] - self.Z[i * ny + j]) / (self.Y[j + 1] - self.Y[j]))
            for i in range(nx)
            for j in range(ny - 1)
        ]
        if self.item == "bicubic":

            def nak_exact(xx: Sequence[Scalar], vv: Sequence[Scalar]) -> list[Fraction]:
                return methods.spline_exact(xx, vv, ("not_a_knot",))

            self.zx, self.zy, self.zxy = methods.bicubic_slopes(
                self.X, self.Y, self.Z, nak_exact, Fraction
            )
            secx += [abs(v) for v in self.zx]
            secy += [abs(v) for v in self.zy]
            with np.errstate(all="ignore"):
                self.Xt, self.Yt, self.Zt = (
                    [self.T(q) for q in self.x],
                    [self.T(q) for q in self.y],
                    [self.T(q) for q in self.z],
                )

                def nak_f(xx: Sequence[Scalar], vv: Sequence[Scalar]) -> list[Scalar]:
                    return methods.spline_float(xx, vv, ("not_a_knot",), self.T)

                self.fzx, self.fzy, self.fzxy = methods.bicubic_slopes(
                    self.Xt, self.Yt, self.Zt, nak_f, self.T
                )
        self.sxm, self.sym = max(secx), max(secy)
        self._prepare_scipy()
        pts = []
        for i in range(nx):
            pts.extend((self.X[i], self.Y[j]) for j in range(ny) if (i + j) % 2 == 0)
        for i in range(nx - 1):
            pts.extend(
                (
                    (self.X[i] + self.X[i + 1]) / 2,
                    (self.Y[j] + self.Y[j + 1]) / 3 + 2 * self.Y[j] / 3,
                )
                for j in range(ny - 1)
            )
        pts.append((self.X[0] - (self.X[1] - self.X[0]) / 2, (self.Y[0] + self.Y[1]) / 2))
        pts.append((self.X[-1], self.Y[-1] + (self.Y[-1] - self.Y[-2]) / 4))
        outside = pts[-2:]
        pts, outside = self._sample_points(pts, outside)
        for ext, plist in (("end", pts), ("error", outside)):
            for a, b in plist:
                self._append_point(ext, a, b)
        if self.c["case"].startswith("01"):
            self.rows.append(
                [
                    self.item, self.c["case"], self.xs, self.ys, self.zs, "end", "nan", "0.0",
                    "InvalidInput:p",
                ]
                + ["-"] * 7
            )
        return self.rows

    def _sample_points(self, pts: list, outside: list) -> tuple[list, list]:
        """Refine queries while keeping error queries outside the grid."""
        if self.density == 1:
            return pts, outside
        return densify(pts, self.density), [
            (a + (a - self.X[0]) * Fraction(j, self.density),
             b + (b - self.Y[0]) * Fraction(j, self.density))
            for a, b in outside for j in range(self.density)
        ]


def _two_d_case(tname: str, stats: Stats, item: str, c: GridCase) -> Rows:
    return _TwoDCase(tname, stats, item, c).run()


def two_d(tname: str, stats: Stats, density: int = 1) -> Rows:
    """Collect rectilinear interpolation rows for one fixture type."""
    rows = []
    for item in ITEMS_2D:
        for c in grid_cases() + grid_error_cases():
            rows.extend(_TwoDCase(tname, stats, item, c, density).run())
    return rows


# ---------------------------------------------------------------------------------------------
# Output
# ---------------------------------------------------------------------------------------------

COLUMNS = {
    "slopes": ["item", "case", "x", "y", "extra", "error", "slopes", "scale", "k"],
    "points": [
        "item", "case", "x", "y", "extra", "ext", "t", "error", "value", "d1", "d2", "s0",
        "s1", "s2", "k",
    ],
    "integrals": [
        "item", "case", "x", "y", "extra", "ext", "a", "b", "error", "integral", "scale", "k",
    ],
    "grid2d": [
        "item", "case", "x", "y", "z", "ext", "px", "py", "error", "value", "dx", "dy", "s0",
        "sx", "sy", "k",
    ],
}

ABOUT = {
    "slopes": [
        (
            "the slopes d_0..d_(n-1) of each slope method (route O) for the knots x "
            "and values y; extra: the end values (clamped: left,right slopes; "
            "second: left,right second derivatives)"
        ),
        (
            "check (y computed, o fixture, eps = 2^-52 or 2^-23): every slope |d_j - "
            "o_j| <= k eps scale; scale = the largest |secant slope| or |exact "
            "slope| of the case"
        ),
    ],
    "points": [
        (
            "one row per method, case and point t; the method gives the slopes "
            "(hermite: extra holds the given slopes), the evaluation is the "
            "piecewise cubic (linear: the broken line, d2 '-')"
        ),
        (
            "ext: 'end' = Extrapolate::EndPiece (the end piece continues outside the "
            "knots), 'error' = Extrapolate::Error"
        ),
        (
            "check: |value - o| <= k eps s0; |d1 - o| <= k eps s1; |d2 - o| <= k eps "
            "s2; s0 = max(|o|, max|y|, max(h, |t - x_i|) max(|d_i|, |d_(i+1)|)) "
            "(linear: the secant of the piece for d); s1 = max(|o|, the largest "
            "|secant| or |exact slope|); s2 = max(|o|, s1 / h), h the width of the "
            "piece of t"
        ),
    ],
    "integrals": [
        (
            "one row per method, case and (a, b): the integral of the interpolant "
            "from a to b (b < a gives the negative)"
        ),
        (
            "check: |I - o| <= k eps scale; scale = max(|o|, |b - a| max(max|y|, "
            "|value at a|, |value at b|))"
        ),
    ],
    "grid2d": [
        (
            "z in row-major order, z[i * ny + j] = f(x_i, y_j); px, py the point; "
            "value, dx = dz/dx, dy = dz/dy"
        ),
        (
            "bicubic: the tensor product of the not-a-knot cubic spline (zx, zy, zxy "
            "at the knots from 1-D splines)"
        ),
        (
            "check: |value - o| <= k eps s0; |dx - o| <= k eps sx; |dy - o| <= k eps "
            "sy; s0 = max(|o|, max|z|); sx, sy = max(|o|, the largest |secant| (and "
            "bicubic: |exact node slope|) along that axis)"
        ),
    ],
}


SCALE_COLUMNS = {"slopes": [7], "points": [11, 12, 13], "integrals": [10], "grid2d": [12, 13, 14]}


def write(
    name: str, tname: str, rows: Rows, date: str, *, output: tuple[pathlib.Path, int] = (FIX, 1)
) -> tuple[pathlib.Path, int]:
    """Write one fixture table with provenance and tolerance headers."""
    out, density = output
    path = out / f"{name}{TYPES[tname]['suffix']}.tsv"
    tiny = float(np.finfo(TYPES[tname]["np"]).tiny) * 1024
    for r in rows:
        for c in SCALE_COLUMNS[name]:
            if r[c] != "-" and 0 < float(r[c]) < tiny:
                msg = f"{name} {tname}: a scale near the subnormal range: {r[:2]} {r[c]}"
                raise SystemExit(msg)
    head = (
        [
            (
                f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
                f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
                f"numpy {np.__version__}; scipy {scipy.__version__}; "
                f"date {date}; precision 60 digits"
            ),
            (
                f"# file: {tname} {name}; {len(rows)} rows; inputs are the nearest "
                f"{('binary64' if tname == 'f64' else 'binary32')} values; "
                "route O (exact rational arithmetic) rounded to the nearest binary64 value"
            ),
            (
                "# error: '-' (the call gives a value) or the error the call must return "
                "(Kind[:name[:index]])"
            ),
        ]
        + [f"# {line}" for line in ABOUT[name]]
        + [
            (
                f"# k: tolerance factor, a power of two, at least {K_MIN} "
                "and at least 8 times the largest error of the float "
                "evaluation of tools/oracle/methods.py in the type (units eps * scale)"
            ),
        ]
    )
    if density > 1:
        head.append(f"# density: {density}")
    body = ["\t".join(COLUMNS[name])] + ["\t".join(r) for r in rows]
    path.write_text("\n".join(head + body) + "\n", encoding="utf-8")
    return path, len(rows)


def output_directory(
    parser: argparse.ArgumentParser, density: int, out: pathlib.Path | None
) -> pathlib.Path:
    """Validate the density and keep dense output outside the canonical fixtures."""
    if density < 1:
        parser.error("--density must be a positive integer")
    if density > 1 and out is None:
        parser.error("--out is required when --density is greater than 1")
    target = FIX if out is None else out.resolve()
    if density > 1 and (target == FIX or FIX in target.parents or target in FIX.parents):
        parser.error("dense output must be separate from tests/fixtures")
    return target


def display_path(path: pathlib.Path) -> str:
    """Use repository-relative paths when available, including in default manifests."""
    return str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)


def main() -> None:
    """Generate fixture tables and the source and fixture manifest."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out", type=pathlib.Path)
    args = ap.parse_args()
    out = output_directory(ap, args.density, args.out)
    date = args.date
    out.mkdir(parents=True, exist_ok=True)
    stats = Stats()
    written = []
    for tname in ("f64", "f32"):
        s, p, i = one_d(tname, stats, args.density)
        g = two_d(tname, stats, args.density)
        for name, rows in (("slopes", s), ("points", p), ("integrals", i), ("grid2d", g)):
            written.append(write(name, tname, rows, date, output=(out, args.density)))
    if stats.x_differ:
        msg = f"route X differs: {stats.x_differ}"
        raise SystemExit(msg)
    if stats.naive_fail == 0:
        msg = "the naive power-basis form reached the tolerance of every hermite row"
        raise SystemExit(msg)
    lines = [
        (
            "# sha256 of each fixture file and of the generator sources; "
            "rows = data rows (0 for a source file). "
            "Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."
        )
    ]
    for path, n in sorted(written):
        lines.append(
            f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {n}  {display_path(path)}"
        )
    for src in ("methods.py", "gen_fixtures.py"):
        p = HERE / src
        lines.append(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  0  {p.relative_to(ROOT)}")
    (out / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    for path, n in sorted(written):
        print(f"{display_path(path)}: {n} rows")
    print("route X agree:", dict(sorted(stats.x_checked.items())))
    print("route X differ:", dict(sorted(stats.x_differ.items())))
    print(
        "route X not run (bicubic grid with fewer than 4 points on an axis):",
        dict(sorted(stats.x_skipped.items())),
    )
    print("largest k:", {f"{a}/{b}": v for (a, b), v in sorted(stats.max_k.items())})
    print("rows left out (within a factor 100 of the range limit of the type):", stats.left_out)
    print("naive power-basis hermite rows that miss the tolerance (f64):", stats.naive_fail)


if __name__ == "__main__":
    main()
