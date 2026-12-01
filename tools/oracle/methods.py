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

from fractions import Fraction

import mpmath
import numpy as np

# ---------------------------------------------------------------------------------------------
# Interval search and the local cubic (shared by every route; generic in the number type)
# ---------------------------------------------------------------------------------------------


def find_interval(x, t):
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


def secants(x, y):
    return [(y[i + 1] - y[i]) / (x[i + 1] - x[i]) for i in range(len(x) - 1)]


def hermite_local(x, y, d, i, t, T):
    """Value, first and second derivative of the local cubic of piece i at t (float mirror and
    exact form): u = t - x_i, delta = (y_(i+1) - y_i)/h, c2 = (3 delta - 2 d_i - d_(i+1))/h,
    c3 = (d_i + d_(i+1) - 2 delta)/(h h); Horner in u.
    """
    h = x[i + 1] - x[i]
    u = t - x[i]
    delta = (y[i + 1] - y[i]) / h
    c2 = (T(3) * delta - T(2) * d[i] - d[i + 1]) / h
    c3 = (d[i] + d[i + 1] - T(2) * delta) / (h * h)
    value = y[i] + u * (d[i] + u * (c2 + u * c3))
    d1 = d[i] + u * (T(2) * c2 + T(3) * c3 * u)
    d2 = T(2) * c2 + T(6) * c3 * u
    return value, d1, d2


def hermite_antiderivative(x, y, d, i, u, T):
    """Integral of the local cubic of piece i from x_i to x_i + u (Horner in u)."""
    h = x[i + 1] - x[i]
    delta = (y[i + 1] - y[i]) / h
    c2 = (T(3) * delta - T(2) * d[i] - d[i + 1]) / h
    c3 = (d[i] + d[i + 1] - T(2) * delta) / (h * h)
    return u * (y[i] + u * (d[i] / T(2) + u * (c2 / T(3) + u * c3 / T(4))))


def hermite_full(x, y, d, i, T):
    """Integral over the whole piece i: h (y_i + y_(i+1))/2 + h h (d_i - d_(i+1))/12."""
    h = x[i + 1] - x[i]
    return h * (y[i] + y[i + 1]) / T(2) + h * h * (d[i] - d[i + 1]) / T(12)


def hermite_integral(x, y, d, a, b, T):
    """Integral from a to b (b < a gives the negative): the part of the piece of a from a to its
    right end, the whole pieces between, and the part of the piece of b up to b.
    """
    if b < a:
        return -hermite_integral(x, y, d, b, a, T)
    ia = find_interval(x, a)
    ib = find_interval(x, b)
    if ia == ib:
        return (hermite_antiderivative(x, y, d, ia, b - x[ia], T)
                - hermite_antiderivative(x, y, d, ia, a - x[ia], T))
    total = hermite_full(x, y, d, ia, T) - hermite_antiderivative(x, y, d, ia, a - x[ia], T)
    for i in range(ia + 1, ib):
        total = total + hermite_full(x, y, d, i, T)
    return total + hermite_antiderivative(x, y, d, ib, b - x[ib], T)


def linear_local(x, y, i, t, T):
    """Linear: value = y_i + s (y_(i+1) - y_i) with s = (t - x_i)/h; derivative (y_(i+1) - y_i)/h."""
    h = x[i + 1] - x[i]
    dy = y[i + 1] - y[i]
    s = (t - x[i]) / h
    return y[i] + s * dy, dy / h


def linear_antiderivative(x, y, i, u, T):
    h = x[i + 1] - x[i]
    return u * (y[i] + (u / h) * (y[i + 1] - y[i]) / T(2))


def linear_integral(x, y, a, b, T):
    if b < a:
        return -linear_integral(x, y, b, a, T)
    ia = find_interval(x, a)
    ib = find_interval(x, b)
    if ia == ib:
        return linear_antiderivative(x, y, ia, b - x[ia], T) - linear_antiderivative(x, y, ia, a - x[ia], T)
    full = lambda i: (x[i + 1] - x[i]) * (y[i] + y[i + 1]) / T(2)  # noqa: E731
    total = full(ia) - linear_antiderivative(x, y, ia, a - x[ia], T)
    for i in range(ia + 1, ib):
        total = total + full(i)
    return total + linear_antiderivative(x, y, ib, b - x[ib], T)


# ---------------------------------------------------------------------------------------------
# Slopes: PCHIP, Akima, makima (one formula; generic in the number type)
# ---------------------------------------------------------------------------------------------


def _sign(v, T):
    return int(bool(v > T(0))) - int(bool(v < T(0)))


def pchip(x, y, T):
    """PCHIP slopes (Fritsch-Carlson monotone rule with the weighted harmonic mean of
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


def _pchip_end(h0, h1, m0, m1, T):
    e = ((T(2) * h0 + h1) * m0 - h0 * m1) / (h0 + h1)
    if _sign(e, T) != _sign(m0, T):
        return T(0)
    if _sign(m0, T) != _sign(m1, T) and abs(e) > T(3) * abs(m0):
        return T(3) * m0
    return e


def akima(x, y, T, modified=False):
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


def spline_rows(x, y, end, T):
    """The tridiagonal system of the slopes (sub a, diagonal b, super c, right side r) for the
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
        r[n - 1] = (h[n - 2] + T(2) * he) * (h[n - 3] / he) * s[n - 2] + h[n - 2] * (h[n - 2] / he) * s[n - 3]
    else:
        raise ValueError(kind)
    return a, b, c, r


def thomas(a, b, c, r):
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


def spline_float(x, y, end, T):
    """Float mirror of cubic_spline_slopes. not-a-knot: n = 2 the line, n = 3 the parabola."""
    n = len(x)
    if end[0] == "not_a_knot" and n <= 3:
        return nak_small(x, y, T)
    a, b, c, r = spline_rows(x, y, end, T)
    return thomas(a, b, c, r)


def nak_small(x, y, T):
    """not-a-knot with 2 points: the line; with 3 points: the parabola through the points,
    p(t) = y_0 + s_0 (t - x_0) + q (t - x_0)(t - x_1) with q = (s_1 - s_0)/(h_0 + h_1).
    """
    s = secants(x, y)
    if len(x) == 2:
        return [s[0], s[0]]
    h0, h1 = x[1] - x[0], x[2] - x[1]
    q = (s[1] - s[0]) / (h0 + h1)
    return [s[0] - q * h0, s[0] + q * h0, s[0] + q * (h0 + T(2) * h1)]


def periodic_float(x, y, T):
    """Float mirror of periodic_spline_slopes: the cyclic system of the m = n - 1 slopes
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
    aa = [T
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 14537 bytes)
