"""Reference values for the smoothing splines: python3 tools/oracle/gen_smoothing.py.

Writes tests/smoothing_data/smoothing.tsv. Shares no code with the crate. Route S: mpmath at 60
digits. The smoothing spline is the minimiser of the weighted squared error plus lambda times the
integral of the squared second derivative. The generator builds the natural cubic spline of each
unit vector from a dense system for the 4 (n - 1) coefficients of the pieces (value, C0, C1, C2
and natural end conditions), gets the penalty matrix K by quadrature of the products of the
second derivatives, and solves the dense normal equations (W + lambda K) g = W y. The effective
degrees of freedom are the trace of (W + lambda K)^-1 W. The squared-error rows use the lambda
that made the target. The cross-validation rows scan log10(lambda) finely, then refine the best
point by golden-section search at 60 digits.
Every input is a dyadic rational, so the binary inputs of the crate are exact. Needs mpmath. The
gate does not run it.
"""

import math
import pathlib
from fractions import Fraction
from typing import Any

import mpmath as mp

Val = Any  # a Fraction, an mpmath number, an int, or a list of them

DIGITS = 60
mp.mp.dps = DIGITS
OUT = (
    pathlib.Path(__file__).resolve().parent.parent.parent
    / "tests"
    / "smoothing_data"
    / "smoothing.tsv"
)


def lst(v: Val) -> Val:
    """Return numbers as text joined by semicolons."""
    return ";".join(
        str(
            mp.nstr(
                mp.mpf(q.numerator) / q.denominator if isinstance(q, Fraction) else mp.mpf(q),
                40,
                strip_zeros=False,
            )
        )
        for q in v
    )


def second_product(ca: Val, cb: Val, i: Val) -> Val:
    """Product of the second derivatives of two pieces, bound to its own coefficients."""

    def f(u: Val) -> Val:
        return (2 * ca[4 * i + 2] + 6 * ca[4 * i + 3] * u) * (
            2 * cb[4 * i + 2] + 6 * cb[4 * i + 3] * u
        )

    return f


def make(n: Val) -> Val:
    """Return the points, the values and the weights of the case of size n."""
    x = [Fraction(4 * i + (i * 7) % 3, 1 << (4 * n).bit_length()) for i in range(n)]
    y = [
        Fraction(round(64 * (math.sin(3 * float(xx)) + ((i * 37) % 11 - 5) / 20)), 64)
        for i, xx in enumerate(x)
    ]
    w = [Fraction(1 + (i * 5) % 4, 4) for i in range(n)]
    return x, y, w


def spline_second_derivs_penalty(x: Val) -> Val:
    """Return penalty matrix K: K[a][b] = integral of s_a'' s_b'' (natural spline s_a, e_a)."""
    n = len(x)
    xs = [mp.mpf(v.numerator) / v.denominator for v in x]
    nu = 4 * (n - 1)
    A = mp.zeros(nu, nu)
    r = 0
    # piece i has the unknowns a, b, c, d at 4 i .. 4 i + 3, in u = t - x_i
    rhs_rows = []
    for i in range(n - 1):
        h = xs[i + 1] - xs[i]
        A[r, 4 * i] = 1
        rhs_rows.append(("g", i))
        r += 1
        for p in range(4):
            A[r, 4 * i + p] = h**p
        rhs_rows.append(("g", i + 1))
        r += 1
    for i in range(n - 2):
        h = xs[i + 1] - xs[i]
        for p in range(1, 4):
            A[r, 4 * i + p] = p * h ** (p - 1)
        A[r, 4 * (i + 1) + 1] = -1
        rhs_rows.append(("z", 0))
        r += 1
        for p in range(2, 4):
            A[r, 4 * i + p] = p * (p - 1) * h ** (p - 2)
        A[r, 4 * (i + 1) + 2] = -2
        rhs_rows.append(("z", 0))
        r += 1
    A[r, 2] = 2
    rhs_rows.append(("z", 0))
    r += 1
    h = xs[n - 1] - xs[n - 2]
    A[r, 4 * (n - 2) + 2] = 2
    A[r, 4 * (n - 2) + 3] = 6 * h
    rhs_rows.append(("z", 0))
    cols = []
    for a in range(n):
        b = mp.matrix([1 if (k == "g" and idx == a) else 0 for k, idx in rhs_rows])
        cols.append(mp.lu_solve(A, b))
    K = mp.zeros(n, n)
    for a in range(n):
        for bb in range(n):
            tot = mp.mpf(0)
            for i in range(n - 1):
                h = xs[i + 1] - xs[i]
                tot += mp.quad(second_product(cols[a], cols[bb], i), [0, h])
            K[a, bb] = tot
    return K


def fit(K: Val, y: Val, w: Val, lam: Val) -> Val:
    """Return the fit, the effective degrees of freedom and the squared error."""
    n = len(y)
    W = mp.diag([mp.mpf(q.numerator) / q.denominator for q in w])
    Y = mp.matrix([mp.mpf(q.numerator) / q.denominator for q in y])
    M = W + lam * K
    g = mp.lu_solve(M, W * Y)
    Ainv = M**-1 * W
    edf = sum(Ainv[i, i] for i in range(n))
    res = Y - g
    sse = (res.T * W * res)[0]
    return g, edf, sse


def gcv(K: Val, y: Val, w: Val, lam: Val) -> Val:
    """Return the generalized cross-validation score."""
    n = len(y)
    _, edf, sse = fit(K, y, w, lam)
    return n * sse / (n - edf) ** 2


def refine(K: Val, y: Val, w: Val, lo: Val, hi: Val) -> Val:
    """Golden-section search of log(lambda) for the minimum of the cross-validation score."""
    phi = (mp.sqrt(5) - 1) / 2
    a, b = mp.log(lo), mp.log(hi)
    c, d = b - phi * (b - a), a + phi * (b - a)
    fc, fd = gcv(K, y, w, mp.exp(c)), gcv(K, y, w, mp.exp(d))
    for _ in range(90):
        if fc < fd:
            b, d, fd = d, c, fc
            c = b - phi * (b - a)
            fc = gcv(K, y, w, mp.exp(c))
        else:
            a, c, fc = c, d, fd
            d = a + phi * (b - a)
            fd = gcv(K, y, w, mp.exp(d))
    return mp.exp((a + b) / 2)


rows = []
LAMS = [
    Fraction(0),
    Fraction(1, 1024),
    Fraction(1, 64),
    Fraction(1, 4),
    Fraction(1),
    Fraction(16),
    Fraction(1 << 20),
]
for n in (3, 4, 6, 9, 12):
    x, y, w = make(n)
    K = spline_second_derivs_penalty(x)
    for unit in (False, True):
        ww = [Fraction(1)] * n if unit else w
        for lam in LAMS:
            g, edf, sse = fit(K, y, ww, mp.mpf(lam.numerator) / lam.denominator)
            rows.append(
                (
                    "lam",
                    n,
                    lst(x),
                    lst(y),
                    "" if unit else lst(ww),
                    lam.numerator / lam.denominator,
                    lst(g),
                    mp.nstr(edf, 40),
                    mp.nstr(sse, 40),
                )
            )
        # the squared error of lambda = 1/64 and 1 is the target; the row lambda is the answer
        for lam in (Fraction(1, 64), Fraction(1)):
            g, edf, sse = fit(K, y, ww, mp.mpf(lam.numerator) / lam.denominator)
            rows.append(
                (
                    "sse",
                    n,
                    lst(x),
                    lst(y),
                    "" if unit else lst(ww),
                    mp.nstr(sse, 40),
                    lam.numerator / lam.denominator,
                    lst(g),
                    mp.nstr(edf, 40),
                )
            )
    # the weighted least-squares line
    sw = sum(w)
    mx = sum(a * b for a, b in zip(w, x, strict=False)) / sw
    my = sum(a * b for a, b in zip(w, y, strict=False)) / sw
    sxx = sum(a * (b - mx) ** 2 for a, b in zip(w, x, strict=False))
    sxy = sum(a * (b - mx) * (c - my) for a, b, c in zip(w, x, y, strict=False))
    slope = sxy / sxx
    rows.append(
        (
            "line",
            n,
            lst(x),
            lst(y),
            lst(w),
            "",
            lst([my + slope * (b - mx) for b in x]),
            "",
            "",
        )
    )

for n in (6, 9, 12, 20):
    x, y, w = make(n)
    K = spline_second_derivs_penalty(x)
    for unit in (False, True):
        ww = [Fraction(1)] * n if unit else w
        scan = [mp.mpf(10) ** (mp.mpf(k) / 20) for k in range(-160, 81)]
        vals = [gcv(K, y, ww, lam) for lam in scan]
        kbest = min(range(len(vals)), key=vals.__getitem__)
        minima = sum(
            1 for k in range(1, len(vals) - 1) if vals[k] < vals[k - 1] and vals[k] < vals[k + 1]
        )
        lo = scan[max(kbest - 1, 0)]
        hi = scan[min(kbest + 1, len(scan) - 1)]
        lam = refine(K, y, ww, lo, hi)
        g, edf, sse = fit(K, y, ww, lam)
        print(
            "gcv n",
            n,
            "unit",
            unit,
            "kbest",
            kbest,
            "local minima",
            minima,
            "lambda",
            mp.nstr(lam, 8),
        )
        rows.append(
            (
                "gcv",
                n,
                lst(x),
                lst(y),
                "" if unit else lst(ww),
                mp.nstr(lam, 40),
                lst(g),
                mp.nstr(edf, 40),
                mp.nstr(sse, 40),
                mp.nstr(gcv(K, y, ww, lam), 40),
                minima,
            )
        )

OUT.parent.mkdir(exist_ok=True)
with OUT.open("w", encoding="utf-8") as fh:
    fh.write(
        "# generator: tools/oracle/gen_smoothing.py "
        f"(mpmath {mp.__version__}, 60 digits; dense solve)\n"
    )
    for r in rows:
        fh.write("\t".join(str(v) for v in r) + "\n")
print(len(rows), "rows ->", OUT)
