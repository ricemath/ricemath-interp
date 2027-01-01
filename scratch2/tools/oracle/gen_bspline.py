"""Reference values for the B-spline functions: python3 tools/oracle/gen_bspline.py.

Writes tests/bspline_data/bspline.tsv. Shares no code with the crate. Route O: exact
rational arithmetic (fractions.Fraction) of the Cox-de Boor definition for the basis, its
derivatives (the degree-lowering formula) and the spline value. Route S: mpmath at 50
digits (dense linear solve for interpolation, normal equations at 50 digits, quad for integrals).
Every input is a dyadic rational, so the binary inputs of the crate are exact.
Needs mpmath. The gate does not run it.
"""

import pathlib
from fractions import Fraction
from itertools import pairwise
from typing import Any

import mpmath as mp

Val = Any  # a Fraction, an mpmath number, an int, or a list of them

mp.mp.dps = 50
PREC = mp.mp.dps // 2
OUT = (
    pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "bspline_data" / "bspline.tsv"
)


def basis(t: Val, j: Val, p: Val, x: Val, n: Val) -> Val:
    """B_(j,p)(x) from the definition; the last interval of the domain is closed."""
    if p == 0:
        if t[j] <= x < t[j + 1]:
            return Fraction(1)
        return (
            Fraction(1)
            if (x == t[n] and t[j] < t[j + 1] == t[n] and j + 1 <= len(t) - 1 and x == t[j + 1])
            else Fraction(0)
        )
    r = Fraction(0)
    if t[j + p] != t[j]:
        r += (x - t[j]) / (t[j + p] - t[j]) * basis(t, j, p - 1, x, n)
    if t[j + p + 1] != t[j + 1]:
        r += (t[j + p + 1] - x) / (t[j + p + 1] - t[j + 1]) * basis(t, j + 1, p - 1, x, n)
    return r


def dbasis(t: Val, j: Val, p: Val, xn: Val, r: Val) -> Val:
    """Return the derivative of order r of B_(j,p) by B' = p (B_(j,p-1)/(..) - B_(j+1,p-1)/(..))."""
    x, n = xn
    if r == 0:
        return basis(t, j, p, x, n)
    a = Fraction(0)
    if t[j + p] != t[j]:
        a = dbasis(t, j, p - 1, xn, r - 1) / (t[j + p] - t[j])
    b = Fraction(0)
    if t[j + p + 1] != t[j + 1]:
        b = dbasis(t, j + 1, p - 1, xn, r - 1) / (t[j + p + 1] - t[j + 1])
    return p * (a - b)


def knots(k: Val) -> Val:
    """Return the knot vector of the degree k."""
    inner = (
        [Fraction(1, 4), Fraction(3, 8), Fraction(3, 8), Fraction(5, 8)]
        if k >= 2
        else [Fraction(1, 4), Fraction(3, 8), Fraction(5, 8)]
    )
    return [Fraction(0)] * (k + 1) + inner + [Fraction(1)] * (k + 1)


def fl(v: Val) -> Val:
    """Return a number as text."""
    return str(mp.nstr(mp.mpf(v.numerator) / v.denominator if isinstance(v, Fraction) else v, PREC))


def lst(v: Val) -> Val:
    """Return numbers as text joined by semicolons."""
    return ";".join(fl(a) for a in v)


PTS = [Fraction(1, 16) + Fraction(j, 8) for j in range(8)]  # inside every interval class
rows = []
for k in range(8):
    t = knots(k)
    n = len(t) - k - 1
    c = [Fraction((j * 7 + 3) % 11 - 5, 4) for j in range(n)]
    for x in (*PTS, Fraction(0), Fraction(1), Fraction(3, 8)):
        vals = [basis(t, j, k, x, n) for j in range(n)]
        assert sum(vals, Fraction(0)) == 1, (k, x)
        rows.append(("basis", k, lst(t), lst(c), fl(x), 0, lst(vals)))
        for r in range(min(k, 3) + 1):
            if x == Fraction(3, 8) and r > 0:
                continue  # a knot: one-sided derivative, left out
            if x == Fraction(1) and r > 0:
                continue
            d = sum((c[j] * dbasis(t, j, k, (x, n), r) for j in range(n)), Fraction(0))
            rows.append(("value", k, lst(t), lst(c), fl(x), r, fl(d)))
    # integral: exact identity for the full domain (a part: route S below)
    full = sum((c[j] * (t[j + k + 1] - t[j]) / (k + 1) for j in range(n)), Fraction(0))
    rows.append(("integral", k, lst(t), lst(c), "0;1", 0, fl(full)))


def mpb(t: Val, j: Val, p: Val, x: Val, n: Val) -> Val:
    """Basis in mpmath floats (route S), closed at the right end of the domain."""
    if p == 0:
        if t[j] <= x < t[j + 1] or (x == t[n] and t[j] < t[j + 1] == t[n]):
            return mp.mpf(1)
        return mp.mpf(0)
    r = mp.mpf(0)
    if t[j + p] != t[j]:
        r += (x - t[j]) / (t[j + p] - t[j]) * mpb(t, j, p - 1, x, n)
    if t[j + p + 1] != t[j + 1]:
        r += (t[j + p + 1] - x) / (t[j + p + 1] - t[j + 1]) * mpb(t, j + 1, p - 1, x, n)
    return r


def mpknots(k: Val) -> Val:
    """Return the knot vector of the degree k in mpmath numbers."""
    return [mp.mpf(v.numerator) / v.denominator for v in knots(k)]


# partial integral with mp.quad on each knot interval (route S)
for k in range(8):
    t = mpknots(k)
    n = len(t) - k - 1
    c = [mp.mpf((j * 7 + 3) % 11 - 5) / 4 for j in range(n)]
    a, b = mp.mpf(1) / 8, mp.mpf(7) / 8
    br = sorted(set([a, b] + [u for u in t if a < u < b]))
    q = mp.mpf(0)
    for lo, hi in pairwise(br):
        q += mp.quad(
            lambda z, t=t, c=c, k=k, n=n: sum(c[j] * mpb(t, j, k, z, n) for j in range(n)), [lo, hi]
        )
    rows.append(("integral", k, lst(t), lst(c), "0.125;0.875", 0, mp.nstr(q, 25)))

# interpolation (route S: dense mp.lu_solve of the defining equations)
XS = [mp.mpf(v) / 16 for v in (0, 2, 3, 6, 7, 9, 12, 13, 16)]
YS = [mp.mpf(v) / 8 for v in (3, -1, 4, 1, -5, 9, 2, -6, 5)]
QS = [mp.mpf(v) / 32 for v in (1, 5, 9, 13, 21, 27, 31)]


def nak_knots(x: Val, k: Val) -> Val:
    """Return the not-a-knot knot vector for the points x."""
    n = len(x)
    t = [x[0]] * (k + 1)
    if k % 2:
        t += [x[(k + 1) // 2 + q] for q in range(n - k - 1)]
    else:
        t += [(x[k // 2 + q] + x[k // 2 + q + 1]) / 2 for q in range(n - k - 1)]
    return t + [x[-1]] * (k + 1)


def dense_interp(x: Val, y: Val, k: Val, kind: Val, ends: Val = ((), ())) -> Val:
    """Return the knots, the size and the coefficients of the dense interpolation solve."""
    left, right = ends
    n = len(x)
    t = nak_knots(x, k) if kind == "nak" else [x[0]] * (k + 1) + list(x[1:-1]) + [x[-1]] * (k + 1)
    m = len(t) - k - 1
    h = (m - n) // 2
    A = mp.zeros(m, m)
    b = mp.zeros(m, 1)

    def dB(j: Val, xx: Val, r: Val) -> Val:
        # derivative of order r of B_(j,k) at xx, one-sided to the inside of the domain
        eps = mp.mpf(10) ** -30
        xe = xx + eps if xx < t[m] and xx == t[k] else (xx - eps if xx == t[m] else xx)
        return mp.diff(lambda z: mpb(t, j, k, z, m), xe, r) if r else mpb(t, j, k, xx, m)

    row = 0
    for q in range(h):
        order = (k + 1) // 2 + q if kind == "natural" else q + 1
        for j in range(m):
            A[row, j] = dB(j, t[k], order)
        b[row] = 0 if kind == "natural" else left[q]
        row += 1
    for xj, yj in zip(x, y, strict=False):
        for j in range(m):
            A[row, j] = mpb(t, j, k, xj, m)
        b[row] = yj
        row += 1
    for q in range(h):
        order = (k + 1) // 2 + q if kind == "natural" else q + 1
        for j in range(m):
            A[row, j] = dB(j, t[m], order)
        b[row] = 0 if kind == "natural" else right[q]
        row += 1
    c = mp.lu_solve(A, b)
    return t, m, [c[j] for j in range(m)]


def clamp_vals(k: Val) -> Val:
    """Return the clamped end derivatives for the degree k."""
    h = (k - 1) // 2
    return [mp.mpf(3 - 2 * q) / 4 for q in range(h)], [mp.mpf(1 + 3 * q) / 8 for q in range(h)]


for k in range(8):
    for kind in ("nak", "natural", "clamped"):
        if kind != "nak" and k % 2 == 0:
            continue
        x, y = XS, YS
        left, right = clamp_vals(k)
        t, m, c = dense_interp(x, y, k, kind, (left, right))
        vals = [sum((c[j] * mpb(t, j, k, q, m) for j in range(m)), mp.mpf(0)) for q in QS]
        rows.append(
            (
                "interp",
                k,
                kind,
                lst(x),
                lst(y),
                lst(left) + "|" + lst(right),
                lst(QS) + "|" + lst(vals),
            )
        )

# least squares (route S: normal equations at 50 digits of the design matrix)
for k in range(8):
    t = mpknots(k)
    n = len(t) - k - 1
    xs = [mp.mpf(v) / 64 + mp.mpf(1) / 128 for v in range(63)]
    ys = [mp.sin(5 * xx) + xx * xx for xx in xs]
    A = mp.zeros(len(xs), n)
    for i, xx in enumerate(xs):
        for j in range(n):
            A[i, j] = mpb(t, j, k, xx, n)
    cc = mp.lu_solve(A.T * A, A.T * mp.matrix(ys))
    vals = [sum((cc[j] * mpb(t, j, k, q, n) for j in range(n)), mp.mpf(0)) for q in QS]
    rows.append(("lsq", k, lst(t), lst(xs), lst(ys), "", lst(QS) + "|" + lst(vals)))

with OUT.open("w", encoding="utf-8") as fh:
    fh.write(
        "# generator: tools/oracle/gen_bspline.py "
        f"(mpmath {mp.__version__}, 50 digits; exact Fractions)\n"
    )
    for r in rows:
        fh.write("\t".join(str(v) for v in r) + "\n")
print(len(rows), "rows ->", OUT)
