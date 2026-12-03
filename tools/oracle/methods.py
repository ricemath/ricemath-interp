"""The interpolation methods of the crate, written three times for the fixture generator.

Route O (exact): `fractions.Fraction` arithmetic. Each method is computed from its defining
equations: the cubic splines by a dense Gaussian elimination of the conditions on the slopes
(C2 continuity, the end conditions as written in the specs); PCHIP, Akima and makima from their
slope formulas; the evaluation and the integral from the local polynomial of each piece.

Route S (mpmath, 60 digits): a second calculation. The cubic splines solve the system of the
second derivatives (the moment form, a different set of equations) with `mpmath.lu_solve` and
take the slopes from the moments; the bicubic value is a nested 1-D spline (along x at the
point, then along y); the evaluation uses the Hermite basis functions; the integral uses
`mpmath.quad` piece by piece. PCHIP, Akima and makima use their formulas at 60 digits.

Float mirror: the stable forms of the stub docs, in the order of operations that a row
writes, run with numpy float64 or float32 scalars. Its error against route O gives the
tolerance factor k of each fixture row.

No code of another interpolation library was read for this file; scipy is only called as
route X by gen_fixtures.py.
"""

from __future__ import annotations

from fractions import Fraction
from itertools import pairwise
from typing import TYPE_CHECKING

import mpmath
import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

    type Scalar = float | Fraction | np.float32 | np.float64 | mpmath.mpf
    type Constructor = Callable[[int], Scalar]
    type End = tuple[str] | tuple[str, Scalar, Scalar]


# ---------------------------------------------------------------------------------------------
# Interval search and the local cubic (shared by every route; generic in the number type)
# ---------------------------------------------------------------------------------------------


def find_interval(x: Sequence[Scalar], t: Scalar) -> int:
    """Index i of the piece of t: x[i] <= t < x[i+1]; t >= x[n-1] gives n-2; t < x[0] gives 0.

    Binary search with the rule of `src/grid.rs`: an interior knot belongs to the piece on its
    right; the last knot belongs to the last piece.
    """
    n = len(x)
    lo, hi = 0, n - 1
    if t >= x[n - 1]:
        return n - 2
    if t < x[0]:
        return 0
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if x[mid] <= t:
            lo = mid
        else:
            hi = mid
    return lo


def secants(x: Sequence[Scalar], y: Sequence[Scalar]) -> list[Scalar]:
    """Return the slope of each interval."""
    return [(y[i + 1] - y[i]) / (x[i + 1] - x[i]) for i in range(len(x) - 1)]


def hermite_local(
    curve: tuple[Sequence[Scalar], Sequence[Scalar], Sequence[Scalar]],
    i: int,
    t: Scalar,
    *,
    T: Constructor,
) -> tuple[Scalar, Scalar, Scalar]:
    """Evaluate the local cubic and its first two derivatives.

    Value, first and second derivative of the local cubic of piece i at t (float mirror and
    exact form): u = t - x_i, delta = (y_(i+1) - y_i)/h, c2 = (3 delta - 2 d_i - d_(i+1))/h,
    c3 = (d_i + d_(i+1) - 2 delta)/(h h); Horner in u.
    """
    x, y, d = curve
    h = x[i + 1] - x[i]
    u = t - x[i]
    delta = (y[i + 1] - y[i]) / h
    c2 = (T(3) * delta - T(2) * d[i] - d[i + 1]) / h
    c3 = (d[i] + d[i + 1] - T(2) * delta) / (h * h)
    value = y[i] + u * (d[i] + u * (c2 + u * c3))
    d1 = d[i] + u * (T(2) * c2 + T(3) * c3 * u)
    d2 = T(2) * c2 + T(6) * c3 * u
    return value, d1, d2


def hermite_antiderivative(
    curve: tuple[Sequence[Scalar], Sequence[Scalar], Sequence[Scalar]],
    i: int,
    u: Scalar,
    *,
    T: Constructor,
) -> Scalar:
    """Integral of the local cubic of piece i from x_i to x_i + u (Horner in u)."""
    x, y, d = curve
    h = x[i + 1] - x[i]
    delta = (y[i + 1] - y[i]) / h
    c2 = (T(3) * delta - T(2) * d[i] - d[i + 1]) / h
    c3 = (d[i] + d[i + 1] - T(2) * delta) / (h * h)
    return u * (y[i] + u * (d[i] / T(2) + u * (c2 / T(3) + u * c3 / T(4))))


def hermite_full(
    x: Sequence[Scalar], y: Sequence[Scalar], d: Sequence[Scalar], i: int, T: Constructor
) -> Scalar:
    """Integral over the whole piece i: h (y_i + y_(i+1))/2 + h h (d_i - d_(i+1))/12."""
    h = x[i + 1] - x[i]
    return h * (y[i] + y[i + 1]) / T(2) + h * h * (d[i] - d[i + 1]) / T(12)


def hermite_integral(
    curve: tuple[Sequence[Scalar], Sequence[Scalar], Sequence[Scalar]],
    a: Scalar,
    b: Scalar,
    *,
    T: Constructor,
) -> Scalar:
    """Integrate the piecewise cubic from a to b.

    Integral from a to b (b < a gives the negative): the part of the piece of a from a to its
    right end, the whole pieces between, and the part of the piece of b up to b.
    """
    x, y, d = curve
    if b < a:
        return -hermite_integral((x, y, d), b, a, T=T)
    ia = find_interval(x, a)
    ib = find_interval(x, b)
    if ia == ib:
        return hermite_antiderivative((x, y, d), ia, b - x[ia], T=T) - hermite_antiderivative(
            (x, y, d), ia, a - x[ia], T=T
        )
    total = hermite_full(x, y, d, ia, T) - hermite_antiderivative((x, y, d), ia, a - x[ia], T=T)
    for i in range(ia + 1, ib):
        total = total + hermite_full(x, y, d, i, T)
    return total + hermite_antiderivative((x, y, d), ib, b - x[ib], T=T)


def linear_local(
    x: Sequence[Scalar], y: Sequence[Scalar], i: int, t: Scalar, T: Constructor
) -> tuple[Scalar, Scalar]:
    """Linear: value = y_i + s (y_(i+1) - y_i) with s = (t - x_i)/h; derivative (y_(i+1) - y_i)/h."""
    del T  # This formula needs no typed constants.
    h = x[i + 1] - x[i]
    dy = y[i + 1] - y[i]
    s = (t - x[i]) / h
    return y[i] + s * dy, dy / h


def linear_antiderivative(
    x: Sequence[Scalar], y: Sequence[Scalar], i: int, u: Scalar, T: Constructor
) -> Scalar:
    """Integrate the linear piece from its left knot to offset u."""
    h = x[i + 1] - x[i]
    return u * (y[i] + (u / h) * (y[i + 1] - y[i]) / T(2))


def linear_integral(
    x: Sequence[Scalar], y: Sequence[Scalar], a: Scalar, b: Scalar, T: Constructor
) -> Scalar:
    """Integrate the piecewise linear interpolant from a to b."""
    if b < a:
        return -linear_integral(x, y, b, a, T)
    ia = find_interval(x, a)
    ib = find_interval(x, b)
    if ia == ib:
        return linear_antiderivative(x, y, ia, b - x[ia], T) - linear_antiderivative(
            x, y, ia, a - x[ia], T
        )

    def full(i: int) -> Scalar:
        return (x[i + 1] - x[i]) * (y[i] + y[i + 1]) / T(2)

    total = full(ia) - linear_antiderivative(x, y, ia, a - x[ia], T)
    for i in range(ia + 1, ib):
        total = total + full(i)
    return total + linear_antiderivative(x, y, ib, b - x[ib], T)


# ---------------------------------------------------------------------------------------------
# Slopes: PCHIP, Akima, makima (one formula; generic in the number type)
# ---------------------------------------------------------------------------------------------


def _sign(v: Scalar, T: Constructor) -> int:
    return int(bool(v > T(0))) - int(bool(v < T(0)))


def pchip(x: Sequence[Scalar], y: Sequence[Scalar], T: Constructor) -> list[Scalar]:
    """Compute PCHIP slopes with limited three-point end slopes.

    PCHIP slopes (Fritsch-Carlson monotone rule with the weighted harmonic mean of
    Fritsch-Butland; the three-point end rule with the two limits). n = 2 gives the line.
    """
    n = len(x)
    h = [x[i + 1] - x[i] for i in range(n - 1)]
    m = [(y[i + 1] - y[i]) / h[i] for i in range(n - 1)]
    if n == 2:
        return [m[0], m[0]]
    d = [T(0)] * n
    for k in range(1, n - 1):
        if _sign(m[k - 1], T) * _sign(m[k], T) <= 0:
            d[k] = T(0)
        else:
            w1 = T(2) * h[k] + h[k - 1]
            w2 = h[k] + T(2) * h[k - 1]
            d[k] = (w1 + w2) / (w1 / m[k - 1] + w2 / m[k])
    d[0] = _pchip_end(h[0], h[1], m[0], m[1], T)
    d[n - 1] = _pchip_end(h[n - 2], h[n - 3], m[n - 2], m[n - 3], T)
    return d


def _pchip_end(h0: Scalar, h1: Scalar, m0: Scalar, m1: Scalar, T: Constructor) -> Scalar:
    e = ((T(2) * h0 + h1) * m0 - h0 * m1) / (h0 + h1)
    if _sign(e, T) != _sign(m0, T):
        return T(0)
    if _sign(m0, T) != _sign(m1, T) and abs(e) > T(3) * abs(m0):
        return T(3) * m0
    return e


def akima(
    x: Sequence[Scalar], y: Sequence[Scalar], T: Constructor, *, modified: bool = False
) -> list[Scalar]:
    """Akima 1970 slopes (modified=False) or the modified form makima (modified=True).

    m_j = delta_j for j = 0..n-2, extended by m_(-1) = 2 m_0 - m_1, m_(-2) = 2 m_(-1) - m_0 and
    m_(n-1) = 2 m_(n-2) - m_(n-3), m_n = 2 m_(n-1) - m_(n-2). Akima: w1 = |m_(i+1) - m_i|,
    w2 = |m_(i-1) - m_(i-2)|; makima adds |m_(i+1) + m_i|/2 and |m_(i-1) + m_(i-2)|/2.
    d_i = (w1 m_(i-1) + w2 m_i)/(w1 + w2), computed as m_(i-1) + (w2/(w1 + w2)) (m_i - m_(i-1));
    when w1 + w2 = 0 exactly: (m_(i-1) + m_i)/2.
    n = 2 gives the line.
    """
    n = len(x)
    s = secants(x, y)
    if n == 2:
        return [s[0], s[0]]
    lo1 = T(2) * s[0] - s[1]
    lo2 = T(2) * lo1 - s[0]
    hi1 = T(2) * s[n - 2] - s[n - 3]
    hi2 = T(2) * hi1 - s[n - 2]
    m = [lo2, lo1] + list(s) + [hi1, hi2]  # m[j + 2] = m_j
    d = []
    for i in range(n):
        mm2, mm1, m0, mp1 = m[i], m[i + 1], m[i + 2], m[i + 3]
        w1 = abs(mp1 - m0)
        w2 = abs(mm1 - mm2)
        if modified:
            w1 = w1 + abs(mp1 + m0) / T(2)
            w2 = w2 + abs(mm1 + mm2) / T(2)
        if w1 + w2 == T(0):
            d.append((mm1 + m0) / T(2))
        else:
            # (w1 m_(i-1) + w2 m_i)/(w1 + w2) as a step from m_(i-1) by the fraction
            # w2/(w1 + w2) in [0, 1]: no product of a weight and a slope, so no overflow
            d.append(mm1 + (w2 / (w1 + w2)) * (m0 - mm1))
    return d


# ---------------------------------------------------------------------------------------------
# Cubic splines: float mirror (Thomas algorithm, Sherman-Morrison for the periodic spline)
# ---------------------------------------------------------------------------------------------


def spline_rows(
    x: Sequence[Scalar], y: Sequence[Scalar], end: End, T: Constructor
) -> tuple[list[Scalar], list[Scalar], list[Scalar], list[Scalar]]:
    """Build the tridiagonal slope system for the chosen end conditions.

    Build the tridiagonal system of the slopes (sub a, diagonal b, super c, right side r) for the
    end conditions natural, clamped, second and not-a-knot (n >= 4). See spec/cubic_spline_slopes.yaml.
    """
    n = len(x)
    h = [x[i + 1] - x[i] for i in range(n - 1)]
    s = [(y[i + 1] - y[i]) / h[i] for i in range(n - 1)]
    a, b, c, r = [T(0)] * n, [T(0)] * n, [T(0)] * n, [T(0)] * n
    for i in range(1, n - 1):
        a[i] = h[i]
        b[i] = T(2) * (h[i - 1] + h[i])
        c[i] = h[i - 1]
        r[i] = T(3) * (h[i] * s[i - 1] + h[i - 1] * s[i])
    kind = end[0]
    if kind == "natural":
        b[0], c[0], r[0] = T(2), T(1), T(3) * s[0]
        a[n - 1], b[n - 1], r[n - 1] = T(1), T(2), T(3) * s[n - 2]
    elif kind == "second":
        b[0], c[0], r[0] = T(2), T(1), T(3) * s[0] - end[1] * h[0] / T(2)
        a[n - 1], b[n - 1], r[n - 1] = T(1), T(2), T(3) * s[n - 2] + end[2] * h[n - 2] / T(2)
    elif kind == "clamped":
        b[0], c[0], r[0] = T(1), T(0), end[1]
        a[n - 1], b[n - 1], r[n - 1] = T(0), T(1), end[2]
    elif kind == "not_a_knot":
        hs = h[0] + h[1]
        b[0], c[0] = h[1], hs
        r[0] = (h[0] + T(2) * hs) * (h[1] / hs) * s[0] + h[0] * (h[0] / hs) * s[1]
        he = h[n - 3] + h[n - 2]
        a[n - 1], b[n - 1] = he, h[n - 3]
        r[n - 1] = (h[n - 2] + T(2) * he) * (h[n - 3] / he) * s[n - 2] + h[n - 2] * (
            h[n - 2] / he
        ) * s[n - 3]
    else:
        raise ValueError(kind)
    return a, b, c, r


def thomas(
    a: Sequence[Scalar], b: Sequence[Scalar], c: Sequence[Scalar], r: Sequence[Scalar]
) -> list[Scalar]:
    """Thomas algorithm without pivots: forward sweep c' = c/(b - a c'), r' likewise; back."""
    n = len(b)
    cp, rp = [None] * n, [None] * n
    cp[0] = c[0] / b[0]
    rp[0] = r[0] / b[0]
    for i in range(1, n):
        den = b[i] - a[i] * cp[i - 1]
        cp[i] = c[i] / den
        rp[i] = (r[i] - a[i] * rp[i - 1]) / den
    out = [None] * n
    out[n - 1] = rp[n - 1]
    for i in range(n - 2, -1, -1):
        out[i] = rp[i] - cp[i] * out[i + 1]
    return out


def spline_float(
    x: Sequence[Scalar], y: Sequence[Scalar], end: End, T: Constructor
) -> list[Scalar]:
    """Float mirror of cubic_spline_slopes. not-a-knot: n = 2 the line, n = 3 the parabola."""
    n = len(x)
    if end[0] == "not_a_knot" and n <= 3:
        return nak_small(x, y, T)
    a, b, c, r = spline_rows(x, y, end, T)
    return thomas(a, b, c, r)


def nak_small(x: Sequence[Scalar], y: Sequence[Scalar], T: Constructor) -> list[Scalar]:
    """Compute not-a-knot slopes for a line or parabola.

    not-a-knot with 2 points: the line; with 3 points: the parabola through the points,
    p(t) = y_0 + s_0 (t - x_0) + q (t - x_0)(t - x_1) with q = (s_1 - s_0)/(h_0 + h_1).
    """
    s = secants(x, y)
    if len(x) == 2:
        return [s[0], s[0]]
    h0, h1 = x[1] - x[0], x[2] - x[1]
    q = (s[1] - s[0]) / (h0 + h1)
    return [s[0] - q * h0, s[0] + q * h0, s[0] + q * (h0 + T(2) * h1)]


def periodic_float(x: Sequence[Scalar], y: Sequence[Scalar], T: Constructor) -> list[Scalar]:
    """Compute periodic slopes with the float mirror.

    Float mirror of periodic_spline_slopes: the cyclic system of the m = n - 1 slopes
    d_0..d_(n-2) (d_(n-1) = d_0). m = 2: Cramer's rule. m >= 3: Sherman-Morrison with
    gamma = -b_0 and two Thomas solves.
    """
    n = len(x)
    m = n - 1
    h = [x[i + 1] - x[i] for i in range(n - 1)]
    s = [(y[i + 1] - y[i]) / h[i] for i in range(n - 1)]
    a, b, c, r = [T(0)] * m, [T(0)] * m, [T(0)] * m, [T(0)] * m
    for i in range(m):
        hl = h[i - 1] if i > 0 else h[n - 2]
        sl = s[i - 1] if i > 0 else s[n - 2]
        a[i] = h[i]  # coefficient of d_(i-1) (row 0: d_(m-1), the corner)
        b[i] = T(2) * (hl + h[i])
        c[i] = hl  # coefficient of d_(i+1) (row m-1: d_0, the corner)
        r[i] = T(3) * (h[i] * sl + hl * s[i])
    if m == 2:
        p = c[0] + a[0]
        q = a[1] + c[1]
        det = b[0] * b[1] - p * q
        d0 = (r[0] * b[1] - p * r[1]) / det
        d1 = (b[0] * r[1] - q * r[0]) / det
        return [d0, d1, d0]
    gamma = -b[0]
    corner_top, corner_bottom = a[0], c[m - 1]
    bb = list(b)
    bb[0] = b[0] - gamma
    bb[m - 1] = b[m - 1] - corner_top * corner_bottom / gamma
    aa = [T(0), *a[1:]]
    cc = [*c[: m - 1], T(0)]
    yv = thomas(aa, bb, cc, r)
    u = [T(0)] * m
    u[0] = gamma
    u[m - 1] = corner_bottom
    z = thomas(aa, bb, cc, u)
    fact = (yv[0] + corner_top * yv[m - 1] / gamma) / (T(1) + z[0] + corner_top * z[m - 1] / gamma)
    out = [yv[i] - fact * z[i] for i in range(m)]
    return [*out, out[0]]


# ---------------------------------------------------------------------------------------------
# Cubic splines: route O (exact, dense elimination of the defining conditions)
# ---------------------------------------------------------------------------------------------


def solve_exact(rows: Sequence[Sequence[Fraction]], rhs: Sequence[Fraction]) -> list[Fraction]:
    """Gaussian elimination in Fraction (exact; pivot = first nonzero)."""
    n = len(rows)
    a = [[*list(r), v] for r, v in zip(rows, rhs, strict=False)]
    for col in range(n):
        piv = next(i for i in range(col, n) if a[i][col] != 0)
        a[col], a[piv] = a[piv], a[col]
        for i in range(n):
            if i != col and a[i][col] != 0:
                f = a[i][col] / a[col][col]
                a[i] = [vi - f * vc for vi, vc in zip(a[i], a[col], strict=False)]
    return [a[i][n] / a[i][i] for i in range(n)]


def third(i: int, h: Sequence[Scalar], s: Sequence[Scalar]) -> tuple[int, Fraction, Fraction]:
    """Third derivative of piece i, as a row on d plus a constant: 6 (d_i + d_(i+1) - 2 s_i)/h^2."""
    return i, Fraction(6) / (h[i] * h[i]), Fraction(-12) * s[i] / (h[i] * h[i])


def spline_exact(x: Sequence[Scalar], y: Sequence[Scalar], end: End) -> list[Fraction]:
    """Solve the defining cubic spline conditions in exact arithmetic.

    Route O of cubic_spline_slopes: the slopes from the conditions (C2 at each interior
    knot; end conditions on the second derivative, the slope or the third derivative).
    """
    n = len(x)
    h = [x[i + 1] - x[i] for i in range(n - 1)]
    s = [(y[i + 1] - y[i]) / h[i] for i in range(n - 1)]
    kind = end[0]
    if kind == "not_a_knot" and n <= 3:
        return nak_small(x, y, Fraction)
    rows, rhs = [], []

    def second_left(
        i: int,
    ) -> tuple[list[Fraction], Fraction]:  # p_i''(x_i) = (6 s_i - 4 d_i - 2 d_(i+1))/h_i
        row = [Fraction(0)] * n
        row[i] -= Fraction(4) / h[i]
        row[i + 1] -= Fraction(2) / h[i]
        return row, Fraction(6) * s[i] / h[i]

    def second_right(
        i: int,
    ) -> tuple[list[Fraction], Fraction]:  # p_i''(x_(i+1)) = (2 d_i + 4 d_(i+1) - 6 s_i)/h_i
        row = [Fraction(0)] * n
        row[i] += Fraction(2) / h[i]
        row[i + 1] += Fraction(4) / h[i]
        return row, Fraction(-6) * s[i] / h[i]

    for k in range(1, n - 1):  # p_(k-1)''(x_k) = p_k''(x_k)
        r1, c1 = second_right(k - 1)
        r2, c2 = second_left(k)
        rows.append([u - v for u, v in zip(r1, r2, strict=False)])
        rhs.append(c2 - c1)
    if kind in {"natural", "second"}:
        m0 = Fraction(0) if kind == "natural" else end[1]
        mn = Fraction(0) if kind == "natural" else end[2]
        r1, c1 = second_left(0)
        rows.insert(0, r1)
        rhs.insert(0, m0 - c1)
        r2, c2 = second_right(n - 2)
        rows.append(r2)
        rhs.append(mn - c2)
    elif kind == "clamped":
        r1 = [Fraction(0)] * n
        r1[0] = Fraction(1)
        r2 = [Fraction(0)] * n
        r2[n - 1] = Fraction(1)
        rows = [r1, *rows, r2]
        rhs = [end[1], *rhs, end[2]]
    elif kind == "not_a_knot":
        for k in (1, n - 2):  # p_(k-1)''' = p_k'''
            row = [Fraction(0)] * n
            i0, f0, g0 = third(k - 1, h, s)
            i1, f1, g1 = third(k, h, s)
            row[i0] += f0
            row[i0 + 1] += f0
            row[i1] -= f1
            row[i1 + 1] -= f1
            if k == 1:
                rows.insert(0, row)
                rhs.insert(0, g1 - g0)
            else:
                rows.append(row)
                rhs.append(g1 - g0)
    return solve_exact(rows, rhs)


def periodic_exact(x: Sequence[Scalar], y: Sequence[Scalar]) -> list[Fraction]:
    """Solve the periodic continuity conditions in exact arithmetic.

    Route O of periodic_spline_slopes: unknowns d_0..d_(n-2), d_(n-1) = d_0; C2 at each
    interior knot and across the wrap (p_0''(x_0) = p_(n-2)''(x_(n-1))).
    """
    n = len(x)
    m = n - 1
    h = [x[i + 1] - x[i] for i in range(n - 1)]
    s = [(y[i + 1] - y[i]) / h[i] for i in range(n - 1)]

    def idx(j: int) -> int:
        return j % m

    rows, rhs = [], []
    for k in range(1, n):  # knot k (k = n-1 is the wrap at x_(n-1) = x_0)
        left, right = k - 1, k % m if k < n - 1 else 0
        row = [Fraction(0)] * m
        # p_left''(right end) - p_right''(left end) = 0
        row[idx(left)] += Fraction(2) / h[left]
        row[idx(left + 1)] += Fraction(4) / h[left]
        row[idx(right)] += Fraction(4) / h[right]
        row[idx(right + 1)] += Fraction(2) / h[right]
        rows.append(row)
        rhs.append(Fraction(6) * s[left] / h[left] + Fraction(6) * s[right] / h[right])
    d = solve_exact(rows, rhs)
    return [*d, d[0]]


# ---------------------------------------------------------------------------------------------
# Cubic splines: route S (mpmath, the moment form)
# ---------------------------------------------------------------------------------------------


def _mp_slopes_from_moments(
    h: Sequence[Scalar], s: Sequence[Scalar], M: Sequence[Scalar]
) -> list[mpmath.mpf]:
    """Recover slopes from moments.

    d_i = s_i - h_i (2 M_i + M_(i+1))/6 for i < n-1;
    d_(n-1) = s_(n-2) + h (M_(n-2) + 2 M_(n-1))/6.
    """
    n = len(M)
    d = [s[i] - h[i] * (2 * M[i] + M[i + 1]) / 6 for i in range(n - 1)]
    d.append(s[n - 2] + h[n - 2] * (M[n - 2] + 2 * M[n - 1]) / 6)
    return d


def spline_mp(x: Sequence[Scalar], y: Sequence[Scalar], end: End) -> list[mpmath.mpf]:
    """Solve the cubic spline moment equations at high precision.

    Route S of cubic_spline_slopes: the moments M_i (second derivatives) from
    h_(i-1) M_(i-1) + 2 (h_(i-1) + h_i) M_i + h_i M_(i+1) = 6 (s_i - s_(i-1)) and the end rows.
    """
    n = len(x)
    xm = [mpmath.mpf(v) for v in x]
    ym = [mpmath.mpf(v) for v in y]
    h = [xm[i + 1] - xm[i] for i in range(n - 1)]
    s = [(ym[i + 1] - ym[i]) / h[i] for i in range(n - 1)]
    kind = end[0]
    if kind == "not_a_knot" and n == 2:
        return [s[0], s[0]]
    if kind == "not_a_knot" and n == 3:
        # the parabola: one constant second derivative M = 2 (s_1 - s_0)/(h_0 + h_1)
        q = 2 * (s[1] - s[0]) / (h[0] + h[1])
        return _mp_slopes_from_moments(h, s, [q, q, q])
    A = mpmath.zeros(n, n)
    r = mpmath.zeros(n, 1)
    for i in range(1, n - 1):
        A[i, i - 1] = h[i - 1]
        A[i, i] = 2 * (h[i - 1] + h[i])
        A[i, i + 1] = h[i]
        r[i] = 6 * (s[i] - s[i - 1])
    if kind in ("natural", "second"):
        A[0, 0] = 1
        A[n - 1, n - 1] = 1
        r[0] = 0 if kind == "natural" else mpmath.mpf(end[1])
        r[n - 1] = 0 if kind == "natural" else mpmath.mpf(end[2])
    elif kind == "clamped":
        # p_0'(x_0) = s_0 - h_0 (2 M_0 + M_1)/6 = left
        A[0, 0] = 2 * h[0]
        A[0, 1] = h[0]
        r[0] = 6 * (s[0] - mpmath.mpf(end[1]))
        A[n - 1, n - 2] = h[n - 2]
        A[n - 1, n - 1] = 2 * h[n - 2]
        r[n - 1] = 6 * (mpmath.mpf(end[2]) - s[n - 2])
    elif kind == "not_a_knot":
        # third derivative (M_(i+1) - M_i)/h_i equal on both sides of x_1 and x_(n-2)
        A[0, 0] = -1 / h[0]
        A[0, 1] = 1 / h[0] + 1 / h[1]
        A[0, 2] = -1 / h[1]
        A[n - 1, n - 3] = -1 / h[n - 3]
        A[n - 1, n - 2] = 1 / h[n - 3] + 1 / h[n - 2]
        A[n - 1, n - 1] = -1 / h[n - 2]
    M = mpmath.lu_solve(A, r)
    return _mp_slopes_from_moments(h, s, [M[i] for i in range(n)])


def periodic_mp(x: Sequence[Scalar], y: Sequence[Scalar]) -> list[mpmath.mpf]:
    """Route S of periodic_spline_slopes: the cyclic moment system (M_(n-1) = M_0)."""
    n = len(x)
    m = n - 1
    xm = [mpmath.mpf(v) for v in x]
    ym = [mpmath.mpf(v) for v in y]
    h = [xm[i + 1] - xm[i] for i in range(n - 1)]
    s = [(ym[i + 1] - ym[i]) / h[i] for i in range(n - 1)]
    A = mpmath.zeros(m, m)
    r = mpmath.zeros(m, 1)
    for i in range(m):
        il = (i - 1) % m
        A[i, il] += h[il]
        A[i, i] += 2 * (h[il] + h[i])
        A[i, (i + 1) % m] += h[i]
        r[i] = 6 * (s[i] - s[il])
    M = mpmath.lu_solve(A, r)
    Ms = [M[i] for i in range(m)] + [M[0]]
    return _mp_slopes_from_moments(h, s, Ms)


# ---------------------------------------------------------------------------------------------
# Route S of the evaluation and the integral (Hermite basis, mpmath.quad)
# ---------------------------------------------------------------------------------------------


def hermite_basis_mp(
    x: Sequence[Scalar], y: Sequence[Scalar], d: Sequence[Scalar], t: Scalar
) -> tuple[mpmath.mpf, mpmath.mpf, mpmath.mpf]:
    """Value, first and second derivative by the Hermite basis in s = (t - x_i)/h."""
    xm = [mpmath.mpf(v) for v in x]
    i = find_interval(xm, mpmath.mpf(t))
    h = xm[i + 1] - xm[i]
    sv = (mpmath.mpf(t) - xm[i]) / h
    y0, y1, d0, d1 = mpmath.mpf(y[i]), mpmath.mpf(y[i + 1]), mpmath.mpf(d[i]), mpmath.mpf(d[i + 1])
    h00 = 2 * sv**3 - 3 * sv**2 + 1
    h10 = sv**3 - 2 * sv**2 + sv
    h01 = -2 * sv**3 + 3 * sv**2
    h11 = sv**3 - sv**2
    v = h00 * y0 + h10 * h * d0 + h01 * y1 + h11 * h * d1
    dh00, dh10, dh01, dh11 = (
        6 * sv**2 - 6 * sv,
        3 * sv**2 - 4 * sv + 1,
        -6 * sv**2 + 6 * sv,
        3 * sv**2 - 2 * sv,
    )
    v1 = (dh00 * y0 + dh01 * y1) / h + dh10 * d0 + dh11 * d1
    ddh00, ddh10, ddh01, ddh11 = 12 * sv - 6, 6 * sv - 4, -12 * sv + 6, 6 * sv - 2
    v2 = (ddh00 * y0 + ddh01 * y1) / (h * h) + (ddh10 * d0 + ddh11 * d1) / h
    return v, v1, v2


def integral_quad_mp(
    x: Sequence[Scalar],
    y: Sequence[Scalar],
    d: Sequence[Scalar] | None,
    bounds: tuple[Scalar, Scalar],
    *,
    linear: bool = False,
) -> mpmath.mpf:
    """Integrate each piece with three-point Gauss-Legendre quadrature.

    Route S of the integral: the 3-point Gauss-Legendre rule (nodes 0 and +-sqrt(3/5) at 60
    digits; exact for a polynomial of degree 5) on each part between a, the knots and b.
    """
    a, b = bounds
    am, bm = mpmath.mpf(a), mpmath.mpf(b)
    sign = 1
    if bm < am:
        am, bm, sign = bm, am, -1
    xm = [mpmath.mpf(v) for v in x]
    pts = [am] + [v for v in xm if am < v < bm] + [bm]
    r = mpmath.sqrt(mpmath.mpf(3) / 5)
    rule = [(-r, mpmath.mpf(5) / 9), (mpmath.mpf(0), mpmath.mpf(8) / 9), (r, mpmath.mpf(5) / 9)]
    total = mpmath.mpf(0)
    for lo, hi in pairwise(pts):
        i = find_interval(xm, (lo + hi) / 2)
        half = (hi - lo) / 2
        for node, w in rule:
            t = lo + half * (node + 1)
            if linear:
                f = (mpmath.mpf(y[i]) * (xm[i + 1] - t) + mpmath.mpf(y[i + 1]) * (t - xm[i])) / (
                    xm[i + 1] - xm[i]
                )
            else:
                f = _hermite_piece_mp(x, y, d, i, t)
            total += half * w * f
    return sign * total


def _hermite_piece_mp(
    x: Sequence[Scalar], y: Sequence[Scalar], d: Sequence[Scalar], i: int, t: Scalar
) -> mpmath.mpf:
    h = mpmath.mpf(x[i + 1]) - mpmath.mpf(x[i])
    sv = (t - mpmath.mpf(x[i])) / h
    return (
        (2 * sv**3 - 3 * sv**2 + 1) * mpmath.mpf(y[i])
        + (sv**3 - 2 * sv**2 + sv) * h * mpmath.mpf(d[i])
        + (-2 * sv**3 + 3 * sv**2) * mpmath.mpf(y[i + 1])
        + (sv**3 - sv**2) * h * mpmath.mpf(d[i + 1])
    )


# ---------------------------------------------------------------------------------------------
# 2-D on a rectilinear grid (z[i * ny + j] = f(x_i, y_j))
# ---------------------------------------------------------------------------------------------


def bilinear(
    x: Sequence[Scalar], y: Sequence[Scalar], z: Sequence[Scalar], px: Scalar, py: Scalar
) -> tuple[Scalar, Scalar, Scalar]:
    """Evaluate the bilinear value and its two partial derivatives.

    Value, d/dx, d/dy: a = z00 + sx (z10 - z00), b = z01 + sx (z11 - z01) with
    sx = (px - x_i)/hx; value = a + sy (b - a) with sy = (py - y_j)/hy.
    """
    ny = len(y)
    i = find_interval(x, px)
    j = find_interval(y, py)
    hx = x[i + 1] - x[i]
    hy = y[j + 1] - y[j]
    z00, z01 = z[i * ny + j], z[i * ny + j + 1]
    z10, z11 = z[(i + 1) * ny + j], z[(i + 1) * ny + j + 1]
    sx = (px - x[i]) / hx
    sy = (py - y[j]) / hy
    a = z00 + sx * (z10 - z00)
    b = z01 + sx * (z11 - z01)
    value = a + sy * (b - a)
    gx_lo = (z10 - z00) / hx
    gx_hi = (z11 - z01) / hx
    dx = gx_lo + sy * (gx_hi - gx_lo)
    dy = (b - a) / hy
    return value, dx, dy


def bicubic_slopes(
    x: Sequence[Scalar],
    y: Sequence[Scalar],
    z: Sequence[Scalar],
    slopes_1d: Callable[[Sequence[Scalar], Sequence[Scalar]], Sequence[Scalar]],
    T: Constructor,
) -> tuple[list[Scalar], list[Scalar], list[Scalar]]:
    """Compute the tensor spline slopes at every grid node.

    zx, zy, zxy at the nodes: not-a-knot spline slopes along x for each j, along y for each
    i, and along y of zx for each i. slopes_1d(line_x, line_values) gives the slopes.
    """
    del T  # This formula needs no typed constants.
    nx, ny = len(x), len(y)
    zx = [None] * (nx * ny)
    zy = [None] * (nx * ny)
    zxy = [None] * (nx * ny)
    for j in range(ny):
        d = slopes_1d(x, [z[i * ny + j] for i in range(nx)])
        for i in range(nx):
            zx[i * ny + j] = d[i]
    for i in range(nx):
        d = slopes_1d(y, [z[i * ny + j] for j in range(ny)])
        e = slopes_1d(y, [zx[i * ny + j] for j in range(ny)])
        for j in range(ny):
            zy[i * ny + j] = d[j]
            zxy[i * ny + j] = e[j]
    return zx, zy, zxy


def bicubic_eval(
    grid: tuple[Sequence[Scalar], Sequence[Scalar]],
    z: Sequence[Scalar],
    zx: Sequence[Scalar],
    zy: Sequence[Scalar],
    *,
    zxy: Sequence[Scalar],
    point: tuple[Scalar, Scalar],
    T: Constructor,
) -> tuple[Scalar, Scalar, Scalar]:
    """Evaluate a bicubic Hermite patch and its partial derivatives.

    Value, d/dx, d/dy of the bicubic Hermite patch: along x on the two edges j and j+1
    (values from z, zx; y-slopes from zy, zxy), then along y between the edges.
    """
    x, y = grid
    zx, zy, zxy = slopes
    px, py = point
    ny = len(y)
    i = find_interval(x, px)
    j = find_interval(y, py)
    xs = [x[i], x[i + 1]]
    edge = []
    for jj in (j, j + 1):
        k0, k1 = i * ny + jj, (i + 1) * ny + jj
        f, fx, _ = hermite_local((xs, [z[k0], z[k1]], [zx[k0], zx[k1]]), 0, px, T=T)
        g, gx, _ = hermite_local((xs, [zy[k0], zy[k1]], [zxy[k0], zxy[k1]]), 0, px, T=T)
        edge.append((f, fx, g, gx))
    ys = [y[j], y[j + 1]]
    v, vy, _ = hermite_local((ys, [edge[0][0], edge[1][0]], [edge[0][2], edge[1][2]]), 0, py, T=T)
    vx, _, _ = hermite_local((ys, [edge[0][1], edge[1][1]], [edge[0][3], edge[1][3]]), 0, py, T=T)
    return v, vx, vy


def bicubic_nested_mp(
    x: Sequence[Scalar], y: Sequence[Scalar], z: Sequence[Scalar], px: Scalar, py: Scalar
) -> tuple[mpmath.mpf, mpmath.mpf, mpmath.mpf]:
    """Evaluate the tensor spline through nested moment-form solves.

    Route S of bicubic: for each j the 1-D not-a-knot spline along x (moment form) at px,
    with its x-derivative; then the 1-D spline along y of those values at py.
    """
    nx, ny = len(x), len(y)
    vals, dvals = [], []
    for j in range(ny):
        line = [z[i * ny + j] for i in range(nx)]
        d = spline_mp(x, line, ("not_a_knot",))
        v, v1, _ = hermite_basis_mp(x, line, d, px)
        vals.append(v)
        dvals.append(v1)
    d = spline_mp(y, vals, ("not_a_knot",))
    v, vy, _ = hermite_basis_mp(y, vals, d, py)
    e = spline_mp(y, dvals, ("not_a_knot",))
    vx, _, _ = hermite_basis_mp(y, dvals, e, py)
    return v, vx, vy


def bilinear_mp(
    x: Sequence[Scalar], y: Sequence[Scalar], z: Sequence[Scalar], px: Scalar, py: Scalar
) -> tuple[mpmath.mpf, mpmath.mpf, mpmath.mpf]:
    """Route S of bilinear: the four-corner weights (1-s)(1-t) z00 + s(1-t) z10 + ..."""
    ny = len(y)
    xm = [mpmath.mpf(v) for v in x]
    ymm = [mpmath.mpf(v) for v in y]
    i = find_interval(xm, mpmath.mpf(px))
    j = find_interval(ymm, mpmath.mpf(py))
    hx, hy = xm[i + 1] - xm[i], ymm[j + 1] - ymm[j]
    s = (mpmath.mpf(px) - xm[i]) / hx
    t = (mpmath.mpf(py) - ymm[j]) / hy
    z00, z01 = mpmath.mpf(z[i * ny + j]), mpmath.mpf(z[i * ny + j + 1])
    z10, z11 = mpmath.mpf(z[(i + 1) * ny + j]), mpmath.mpf(z[(i + 1) * ny + j + 1])
    v = (1 - s) * (1 - t) * z00 + s * (1 - t) * z10 + (1 - s) * t * z01 + s * t * z11
    vx = ((1 - t) * (z10 - z00) + t * (z11 - z01)) / hx
    vy = ((1 - s) * (z01 - z00) + s * (z11 - z10)) / hy
    return v, vx, vy


def as_numpy(T: str) -> type[np.float64 | np.float32]:
    """Return a constructor for the float mirror: numpy float64 or float32 scalars."""
    return np.float64 if T == "f64" else np.float32
