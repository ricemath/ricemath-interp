"""Reference influence weights for the uncertainty functions: python3 tools/oracle/gen_interp_u.py.

Writes tests/uncertain_data/weights.tsv. Shares no code with the crate. The weight L_i(xq) of table
point i is the result of the Python reference of methods.py (route S: the moment form of the
spline at 40 digits and the Hermite basis) for the table (x, e_i), the unit vector, minus the
result for the table (x, 0). The crate computes the weights in another way (one spline solve for
each unit vector with the slope solver of the crate). Every input is a dyadic rational.

Rows (tab separated): method (linear, not_a_knot, natural, clamped, second), end values (';', or
'-'), x (';'), xq, weights (';', binary64 text of the 60 digit values).
"""

import pathlib
from typing import Any

import methods
import mpmath

OUT = (
    pathlib.Path(__file__).resolve().parent.parent.parent
    / "tests"
    / "uncertain_data"
    / "weights.tsv"
)
ENDS = {
    "not_a_knot": [],
    "natural": [],
    "clamped": [0.5, -0.25],
    "second": [0.25, -0.5],
}


def grid(n: int, seed: int) -> list[float]:
    """Return an uneven increasing grid of dyadic numbers."""
    state = seed * 2654435761 % 2**32
    x = [-1.0]
    for _ in range(n - 1):
        state = (state * 1103515245 + 12345) % 2**31
        x.append(x[-1] + (1 + state % 32) / 16)
    return x


def weights(method: str, x: list[float], vals: list[float], xq: float) -> list[Any]:
    """Return the influence weights at xq."""
    n = len(x)
    out = []
    end: methods.End = (method, vals[0], vals[1]) if vals else (method,)
    base = 0
    if method != "linear":
        base = methods.hermite_basis_mp(x, [0.0] * n, methods.spline_mp(x, [0.0] * n, end), xq)[0]
    xm = [mpmath.mpf(v) for v in x]
    for i in range(n):
        e = [0.0] * n
        e[i] = 1.0
        if method == "linear":
            k = methods.find_interval(xm, mpmath.mpf(xq))
            t = (mpmath.mpf(xq) - xm[k]) / (xm[k + 1] - xm[k])
            out.append((1 - t) if i == k else t if i == k + 1 else mpmath.mpf(0))
            continue
        d = methods.spline_mp(x, e, end)
        v = methods.hermite_basis_mp(x, e, d, xq)[0]
        out.append(v - base)
    return out


def main() -> None:
    """Write the data file."""
    rows = [
        "# generator: tools/oracle/gen_interp_u.py (mpmath " + mpmath.__version__ + ", 40 digits)"
    ]
    names = ["linear", "not_a_knot", "natural", "clamped", "second"]
    for case in range(60):
        method = names[case % 5]
        n = 3 + (case * 7) % 38
        x = grid(n, case + 1)
        j = (case * 5) % (n - 1)
        h = x[j + 1] - x[j]
        xq = [x[j] + h / 2, x[j] + h / 1024, x[j + 1] - h / 1024, x[j + 1], x[j]][
            case % 5 if case % 3 else 0
        ]
        vals = ENDS.get(method, [])
        w = weights(method, x, vals, xq)
        rows.append(
            "\t".join(
                [
                    method,
                    ";".join(repr(v) for v in vals) or "-",
                    ";".join(repr(v) for v in x),
                    repr(xq),
                    ";".join(repr(float(v)) for v in w),
                ]
            )
        )
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text("\n".join(rows) + "\n")
    print(f"wrote {len(rows) - 1} rows to {OUT}")


if __name__ == "__main__":
    with mpmath.workdps(40):
        main()
