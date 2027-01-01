"""Reference values for the N-dimensional grid functions: python3 tools/oracle/gen_ndgrid.py.

Writes tests/ndgrid_data/ndgrid.tsv. Shares no code with the crate. Route O: exact rational
arithmetic (fractions.Fraction); every input is a dyadic rational, so the binary inputs of the
crate are exact, and each result is rounded once to binary64 with float(Fraction).

Rows:
  linear  - multilinear interpolation: the sum over the 2^N corners of the product of the weights
            (a different algorithm from the folding of the crate); the gradient is the sum with the
            weight of one axis replaced by +-1/h.
  nearest - the value at the knot of least distance on each axis; a tie takes the lower knot.
  cubic3  - z = f(x) g(y) h(w) with f, g, h cubics with dyadic coefficients on grids of 4 to 6
            knots; the exact value and gradient of the product (a cubic in each variable).
Columns: kind, axes (knots with ';' and axes with '|'), z (';'), point (';'), expected (';').
"""

import pathlib
from fractions import Fraction

F = Fraction

OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "ndgrid_data" / "ndgrid.tsv"


def num(q: Fraction) -> str:
    """Return the binary64 nearest to q as text."""
    return repr(float(q))


def axis(n: int, seed: int) -> list[Fraction]:
    """Make an uneven increasing axis of dyadic knots."""
    x, acc = [], F(seed, 4)
    for i in range(n):
        x.append(acc)
        acc += F(1 + (i * 3 + seed) % 5, 8)
    return x


def cell(x: list[Fraction], t: Fraction) -> int:
    """Return the index of the cell of t (the cell on the right of a knot)."""
    i = 0
    while i < len(x) - 2 and t >= x[i + 1]:
        i += 1
    return i


def strides(axes: list[list[Fraction]]) -> list[int]:
    """Return the row-major strides of the axes."""
    st, acc = [], 1
    for a in reversed(axes):
        st.append(acc)
        acc *= len(a)
    return list(reversed(st))


def linear(
    axes: list[list[Fraction]], z: list[Fraction], p: list[Fraction]
) -> tuple[Fraction, list[Fraction]]:
    """Return the multilinear value and gradient as exact sums over the corners."""
    st, n = strides(axes), len(axes)
    info = []
    for a, t in zip(axes, p, strict=True):
        i = cell(a, t)
        h = a[i + 1] - a[i]
        s = (t - a[i]) / h
        info.append((i, h, s))
    value, grad = F(0), [F(0)] * n
    for c in range(1 << n):
        idx, w, dw = 0, [], []
        for k in range(n):
            up = (c >> k) & 1
            i, h, s = info[k]
            idx += (i + up) * st[k]
            w.append(s if up else 1 - s)
            dw.append((1 if up else -1) / h)
        prod = F(1)
        for q in w:
            prod *= q
        value += prod * z[idx]
        for k in range(n):
            pk = dw[k]
            for m in range(n):
                if m != k:
                    pk *= w[m]
            grad[k] += pk * z[idx]
    return value, grad


def nearest(axes: list[list[Fraction]], z: list[Fraction], p: list[Fraction]) -> Fraction:
    """Return the value at the nearest knot, the lower knot at a tie."""
    st, off = strides(axes), 0
    for k, (a, t) in enumerate(zip(axes, p, strict=True)):
        i = cell(a, t)
        j = i if t - a[i] <= a[i + 1] - t else i + 1
        off += j * st[k]
    return z[off]


def poly(c: list[Fraction], t: Fraction) -> tuple[Fraction, Fraction]:
    """Return a polynomial and its derivative at t."""
    zero = F(0)
    return sum((ck * t**k for k, ck in enumerate(c)), zero), sum(
        (k * ck * t ** (k - 1) for k, ck in enumerate(c) if k), zero
    )


def row(
    kind: str,
    axes: list[list[Fraction]],
    z: list[Fraction],
    p: list[Fraction],
    expect: list[Fraction],
) -> str:
    """Return one line of the file."""
    return "\t".join(
        [
            kind,
            "|".join(";".join(num(q) for q in a) for a in axes),
            ";".join(num(q) for q in z),
            ";".join(num(q) for q in p),
            ";".join(num(q) for q in expect),
        ]
    )


def main() -> None:
    """Write the file."""
    rows = []
    for n in range(1, 6):
        for case in range(3):
            axes = [axis(2 + (k + case) % 3, k + case + n) for k in range(n)]
            size = 1
            for a in axes:
                size *= len(a)
            z = [F((i * 37 + case * 11 + n) % 23 - 11, 4) for i in range(size)]
            p = [
                a[0] + (a[-1] - a[0]) * F((3 * k + 5 * case + 2) % 7 + 1, 9)
                for k, a in enumerate(axes)
            ]
            v, g = linear(axes, z, p)
            rows.extend(
                (
                    row("linear", axes, z, p, [v, *g]),
                    row("nearest", axes, z, p, [nearest(axes, z, p)]),
                )
            )
    for case in range(4):
        axes = [axis(4 + (k + case) % 3, 2 * k + case + 1) for k in range(3)]
        cs = [[F((k * 5 + case * 3 + d) % 7 - 3, 4) for d in range(4)] for k in range(3)]
        z = [
            poly(cs[0], a)[0] * poly(cs[1], b)[0] * poly(cs[2], c)[0]
            for a in axes[0]
            for b in axes[1]
            for c in axes[2]
        ]
        p = [a[0] + (a[-1] - a[0]) * F((2 * k + case) % 5 + 1, 7) for k, a in enumerate(axes)]
        (fa, da), (fb, db), (fc, dc) = (poly(cs[k], p[k]) for k in range(3))
        rows.append(
            row("cubic3", axes, z, p, [fa * fb * fc, da * fb * fc, fa * db * fc, fa * fb * dc])
        )
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text(
        "# generator: tools/oracle/gen_ndgrid.py\n" + "\n".join(rows) + "\n", encoding="utf-8"
    )
    print(f"wrote {len(rows)} rows to {OUT}")


if __name__ == "__main__":
    main()
