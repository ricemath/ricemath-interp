"""Reference values for the scattered-point functions: python3 tools/oracle/gen_scattered.py.

Writes tests/scattered_data/scattered.tsv. Shares no code with the crate. Route S: a dense solve
of the full saddle-point system in mpmath at 60 digits (mpmath.lu_solve), and the sums of the
definitions for the evaluation; every input is a dyadic rational (an exact binary64 number).

Rows (tab separated): kind, kernel, dim, shape, smoothing, points (';' coordinates, '|' points),
values (';'), query point (';'), expected value.
kind is "rbf" (the kernel is thin_plate, cubic, gaussian or multiquadric) or "idw" (the power
goes in the smoothing column).
"""

import math
import pathlib
from typing import Any

import mpmath

Val = Any  # a Fraction, an mpmath number, an int, or a list of them

mpmath.mp.dps = 60

OUT = (
    pathlib.Path(__file__).resolve().parent.parent.parent
    / "tests"
    / "scattered_data"
    / "scattered.tsv"
)


def phi(kernel: str, r: mpmath.mpf, shape: mpmath.mpf) -> mpmath.mpf:
    """Return the kernel of the definition at the distance r."""
    if kernel == "thin_plate":
        return r * r * mpmath.log(r) if r > 0 else mpmath.mpf(0)
    if kernel == "cubic":
        return r**3
    if kernel == "gaussian":
        return mpmath.exp(-((shape * r) ** 2))
    return mpmath.sqrt(1 + (shape * r) ** 2)


def tail_terms(kernel: str, dim: int) -> int:
    """Return the number of tail terms."""
    return {"thin_plate": dim + 1, "cubic": dim + 1, "multiquadric": 1, "gaussian": 0}[kernel]


def dist(a: list, b: list) -> mpmath.mpf:
    """Return the Euclidean distance."""
    return mpmath.sqrt(sum((u - v) ** 2 for u, v in zip(a, b, strict=False)))


def solve(kernel: Val, pts: Val, y: Val, shape: Val, smooth: Val) -> Val:
    """Return the weights and the tail from a dense solve of the full system."""
    n, dim = len(pts), len(pts[0])
    m = tail_terms(kernel, dim)
    big = mpmath.zeros(n + m, n + m)
    for i in range(n):
        for j in range(n):
            big[i, j] = phi(kernel, dist(pts[i], pts[j]), shape)
        big[i, i] += smooth
        for k in range(m):
            term = mpmath.mpf(1) if k == 0 else pts[i][k - 1]
            big[i, n + k] = term
            big[n + k, i] = term
    rhs = mpmath.matrix(list(y) + [0] * m)
    sol = mpmath.lu_solve(big, rhs)
    return list(sol)[:n], list(sol)[n:]


def evaluate(model: Val, w: Val, tail: Val, q: Val) -> Val:
    """Return the model value at q; model is (kernel, pts, shape)."""
    kernel, pts, shape = model
    s = sum(w[i] * phi(kernel, dist(q, pts[i]), shape) for i in range(len(pts)))
    for k, b in enumerate(tail):
        s += b * (1 if k == 0 else q[k - 1])
    return s


def idw(pts: Val, y: Val, power: Val, q: Val) -> Val:
    """Return the inverse-distance weighted value."""
    ws = [1 / dist(q, p) ** power for p in pts]
    return sum(w * v for w, v in zip(ws, y, strict=False)) / sum(ws)


def sample(n: int, dim: int, seed: int) -> list:
    """Return n distinct dyadic points (multiples of 1/16 in [0, 2)), from a fixed recurrence."""
    pts, state = [], 12345 + 977 * seed
    while len(pts) < n:
        p = []
        for _ in range(dim):
            state = (state * 1103515245 + 12345) % 2**31
            p.append(mpmath.mpf((state >> 8) % 32) / 16)
        if p not in pts:
            pts.append(p)
    return pts


def field(p: list) -> mpmath.mpf:
    """Return a smooth test function, rounded to binary64 so that the input is exact."""
    v = mpmath.sin(1 + sum((k + 1) * u for k, u in enumerate(p))) + mpmath.mpf(1) / 4 * p[0] ** 2
    return mpmath.mpf(float(v))


def text(vals: Val) -> str:
    """Return numbers as binary64 text."""
    return ";".join(repr(float(v)) for v in vals)


def main() -> None:
    """Write the data file."""
    rows = [
        "# generator: tools/oracle/gen_scattered.py (mpmath " + mpmath.__version__ + ", 60 digits)"
    ]
    seed = 0
    cases = [
        ("thin_plate", 1.0, 0.0),
        ("thin_plate", 1.0, 0.125),
        ("cubic", 1.0, 0.0),
        ("cubic", 1.0, 0.25),
        ("gaussian", 0.75, 0.0),
        ("gaussian", 1.0, 0.0625),
        ("multiquadric", 1.0, 0.0),
        ("multiquadric", 0.5, 0.125),
    ]
    for kernel, shape, smooth in cases:
        for dim in (1, 2, 3):
            seed += 1
            n = 6 + 3 * dim
            pts = sample(n, dim, seed)
            y = [field(p) for p in pts]
            w, tail = solve(kernel, pts, y, mpmath.mpf(shape), mpmath.mpf(smooth))
            for q0 in sample(3, dim, seed + 100):
                q = [x + mpmath.mpf(1) / 32 for x in q0]
                v = evaluate((kernel, pts, mpmath.mpf(shape)), w, tail, q)
                rows.append(
                    "\t".join(
                        [
                            "rbf",
                            kernel,
                            str(dim),
                            repr(shape),
                            repr(smooth),
                            "|".join(text(p) for p in pts),
                            text(y),
                            text(q),
                            repr(float(v)),
                        ]
                    )
                )
    for dim in (1, 2, 3):
        for power in (1, 2, 3):
            seed += 1
            pts = sample(7, dim, seed)
            y = [field(p) for p in pts]
            for q0 in sample(3, dim, seed + 100):
                q = [x + mpmath.mpf(1) / 32 for x in q0]
                rows.append(
                    "\t".join(
                        [
                            "idw",
                            "-",
                            str(dim),
                            "1.0",
                            str(power),
                            "|".join(text(p) for p in pts),
                            text(y),
                            text(q),
                            repr(float(idw(pts, y, power, q))),
                        ]
                    )
                )
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text("\n".join(rows) + "\n", encoding="utf-8")
    print(f"wrote {len(rows) - 1} rows to {OUT}; math version {math.pi > 3}")


if __name__ == "__main__":
    main()
