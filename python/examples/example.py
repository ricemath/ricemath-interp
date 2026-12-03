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
    out("spline slopes: %.15g %.15g %.15g %.15g\n" % tuple(d))
    value = rm.cubic_eval(x, y, d, 3.0)
    out("cubic value, d1, d2: %.15g %.15g %.15g\n" % value)
    out("cubic integral: %.15g\n" % rm.cubic_integral(x, y, d, 0.0, 4.0))
    slopes = rm.pchip_slopes_f32(x, y)
    out("pchip f32 slopes: %.6g %.6g %.6g %.6g\n" % tuple(slopes))
    out("linear values: %.15g %.15g %.15g\n" % tuple(rm.linear_values_sorted(x, y, t)))
    g = rm.bilinear(grid_x, grid_y, z, (0.5, 1.0))
    out("bilinear value, dx, dy: %.15g %.15g %.15g\n" % (g.value, g.dx, g.dy))
    try:
        rm.cubic_eval(x, y, d, 5.0)
    except rm.InterpError as error:
        position = -1 if error.position is None else error.position
        out(
            "outside: code=%d kind=%d %s position=%d\n"
            % (error.status, error.kind, error.kind_name, position),
        )
        out("outside detail: code=%d field=%s reason=%s\n" % (error.kind, error.name, error.reason))
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
