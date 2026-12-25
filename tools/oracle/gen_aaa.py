"""Reference values for the AAA functions: python3 tools/oracle/gen_aaa.py.

Writes tests/aaa_data/aaa.tsv. Shares no code with the crate. Route S: the exact test function is
evaluated in mpmath at 60 digits at each sample (rounded to binary64, these are the data) and at
each query point (the expected value). The data of a case are binary64 numbers; the sample points
are the binary64 numbers nearest to a fixed rational grid.

Rows (tab separated): case, tolerance, max_degree, samples z (';'), values f (';'), query
points (';'), expected values at the query points (';').
"""

import pathlib
from collections.abc import Callable, Sequence
from typing import Any

import mpmath

Num = Any  # mpmath number; mpmath ships no usable type

OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "aaa_data" / "aaa.tsv"


def rational33(x: Num) -> Num:
    """Return a rational function of type (3, 3) with its poles outside [-1, 1]."""
    return (1 + x + 2 * x**2 - x**3) / ((x - mpmath.mpf(5) / 2) * (x + 3) * (x - 5))


def tan_half_pi(x: Num) -> Num:
    """Return tan(pi x / 2), with a pole at x = 1."""
    return mpmath.tan(mpmath.pi * x / 2)


def grid(lo: float, hi: float, n: int) -> list[float]:
    """Return n binary64 points nearest to an equispaced rational grid on [lo, hi]."""
    return [
        float(mpmath.mpf(lo) + (mpmath.mpf(hi) - mpmath.mpf(lo)) * i / (n - 1)) for i in range(n)
    ]


def row(
    head: tuple[str, float, int],
    func: Callable[[Num], Num],
    z: Sequence[float],
    queries: Sequence[float],
) -> str:
    """Return one tab separated row; head is (case, tolerance, max_degree)."""

    def fmt(vals: Sequence[float]) -> str:
        return ";".join(repr(v) for v in vals)

    f = [float(func(mpmath.mpf(x))) for x in z]
    expect = [float(func(mpmath.mpf(q))) for q in queries]
    case, tol, deg = head
    return "\t".join([case, repr(tol), str(deg), fmt(z), fmt(f), fmt(queries), fmt(expect)])


def main() -> None:
    """Write the data file."""
    with mpmath.workdps(60):
        rows = build_rows()
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text(
        "# generator: tools/oracle/gen_aaa.py (mpmath "
        + mpmath.__version__
        + ", 60 digits)\n"
        + "\n".join(rows)
        + "\n",
        encoding="utf-8",
    )


def build_rows() -> list[str]:
    """Return the data rows."""
    return [
        row(("rational33", 1e-13, 10), rational33, grid(-1, 1, 41), [-0.9, -0.3, 0.1, 0.55, 0.95]),
        row(("exp", 1e-13, 20), mpmath.exp, grid(-1, 1, 1000), [-0.97, -0.5, 0.0, 0.3, 0.77, 0.99]),
        row(
            ("tan_half_pi", 1e-10, 30),
            tan_half_pi,
            grid(-0.98, 0.98, 400),
            [-0.9, -0.5, 0.2, 0.7, 0.9, 0.95],
        ),
    ]


main()
