"""Reference weights for src/fd_weights.rs: python3 -I tools/oracle/gen_fd_weights.py.

Writes tests/fd_weights_data/fd_weights.tsv. Shares no code with the crate. Route O: exact
rational arithmetic (fractions.Fraction). The weights c_j solve the moment equations
sum_j c_j (x_j - x0)^k = m! * [k = m] for k = 0..n-1 by exact Gaussian elimination (a different
method from the code, which expands the Lagrange basis in powers of (x - x0)). Every input is a
dyadic rational, so the binary inputs of the crate are exact. The weights are written as the
nearest binary64 number of the exact fraction. Standard library only.

100 cases: uniform and uneven grids; x0 on a node, between nodes and outside the nodes;
n = 2 to 12; m = 0 to 4 (m < n).
"""

import pathlib
from collections.abc import Iterator
from fractions import Fraction
from math import factorial

OUT = (
    pathlib.Path(__file__).resolve().parent.parent.parent
    / "tests"
    / "fd_weights_data"
    / "fd_weights.tsv"
)


def solve(a: list[list[Fraction]], b: list[Fraction]) -> list[Fraction]:
    """Exact Gaussian elimination with row pivoting on Fractions: a x = b."""
    n = len(b)
    rows = [[*list(r), v] for r, v in zip(a, b, strict=False)]
    for col in range(n):
        pivot = next(r for r in range(col, n) if rows[r][col] != 0)
        rows[col], rows[pivot] = rows[pivot], rows[col]
        inv = 1 / rows[col][col]
        rows[col] = [v * inv for v in rows[col]]
        for r in range(n):
            if r != col and rows[r][col] != 0:
                f = rows[r][col]
                rows[r] = [v - f * w for v, w in zip(rows[r], rows[col], strict=False)]
    return [rows[r][n] for r in range(n)]


def weights(x0: Fraction, nodes: list[Fraction], m: int) -> list[Fraction]:
    """Return the weights from the moment equations."""
    n = len(nodes)
    a = [[(xj - x0) ** k for xj in nodes] for k in range(n)]
    b = [Fraction(factorial(m)) if k == m else Fraction(0) for k in range(n)]
    return solve(a, b)


class Lcg:
    """A small deterministic generator (no random module, so the file never changes)."""

    def __init__(self, seed: int) -> None:
        """Start the generator at seed."""
        self.state = seed

    def next(self, bound: int) -> int:
        """Return the next value in [0, bound)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return (self.state >> 33) % bound


def cases() -> Iterator[tuple[Fraction, list[Fraction], int]]:
    """Yield (x0, nodes, m) for 100 cases."""
    rng = Lcg(20261225)
    for index in range(100):
        n = 2 + index % 11
        m = (index // 3) % 5
        if m >= n:
            m = n - 1
        if index % 2 == 0:
            h = Fraction(1, 1 << (index % 4))
            start = Fraction(rng.next(9) - 4, 2)
            nodes = [start + h * k for k in range(n)]
        else:
            nodes = []
            x = Fraction(rng.next(9) - 4, 2)
            for _ in range(n):
                nodes.append(x)
                x += Fraction(1 + rng.next(12), 8)
        where = index % 3
        if where == 0:
            x0 = nodes[rng.next(n)]
        elif where == 1:
            k = rng.next(n - 1)
            x0 = (nodes[k] + nodes[k + 1]) / 2 + Fraction(rng.next(5) - 2, 16)
        else:
            x0 = (
                nodes[-1] + Fraction(1 + rng.next(8), 8)
                if rng.next(2)
                else nodes[0] - Fraction(1 + rng.next(8), 8)
            )
        yield x0, nodes, m


def main() -> None:
    """Write the data file."""
    lines = ["# generator: tools/oracle/gen_fd_weights.py (exact Fractions, moment equations)"]
    for index, (x0, nodes, m) in enumerate(cases()):
        c = weights(x0, nodes, m)
        lines.append(
            "\t".join(
                [
                    str(index),
                    repr(float(x0)),
                    ";".join(repr(float(v)) for v in nodes),
                    str(m),
                    ";".join(repr(float(v)) for v in c),
                ]
            )
        )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"gen_fd_weights: {len(lines) - 1} cases -> {OUT}")


if __name__ == "__main__":
    main()
