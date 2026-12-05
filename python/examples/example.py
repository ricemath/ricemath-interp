"""Python version of capi/examples/example.c: the same calls and the same output lines."""

from __future__ import annotations

import sys

import ricemath_interp as rm


def main() -> int:
    """Print the lines of the C example."""
    x = [0.0, 1.0, 2.0, 4.0]
    y = [1.0, 3.0, 2.0, 5.0]
    t = [0.5, 1.5, 3.0]
    grid_x = [0.0, 1.0]
    grid_y = [0.0, 2.0]
    z = [2.0, 8.0, 1.0, 7.0]
    out = sys.stdout.write

    d = rm.cubic_spline_slopes(x, y, (rm.EndKind.NOT_A_KNOT, 0.0, 0.0))
    def num(values: list[float] | tuple[float, ...], spec: str = ".15g") -> str:
        return " ".join(format(v, spec) for v in values)

    d = rm.cubic_spline_slopes(x, y, (rm.EndKind.NOT_A_KNOT, 0.0, 0.0))
    out(f"spline slopes: {num(d)}\n")
    out(f"cubic value, d1, d2: {num(rm.cubic_eval(x, y, d, 3.0))}\n")
    out(f"cubic integral: {rm.cubic_integral(x, y, d, 0.0, 4.0):.15g}\n")
    out(f"pchip f32 slopes: {num(rm.pchip_slopes_f32(x, y), '.6g')}\n")
    out(f"linear values: {num(rm.linear_values_sorted(x, y, t))}\n")
    g = rm.bilinear(grid_x, grid_y, z, (0.5, 1.0))
    out(f"bilinear value, dx, dy: {num((g.value, g.dx, g.dy))}\n")
    try:
        rm.cubic_eval(x, y, d, 5.0)
    except rm.InterpError as error:
        position = -1 if error.position is None else error.position
        head = f"code={error.status} kind={error.kind} {error.kind_name}"
        out(f"outside: {head} position={position}\n")
        out(f"outside detail: code={error.kind} field={error.name} reason={error.reason}\n")
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
