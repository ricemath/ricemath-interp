# Methods of src/bilinear.rs

## bilinear

Derivation. Take the cell `(i, j)` with `hx = x_(i+1) - x_i`, `hy = y_(j+1) - y_j`, corner values `z00, z10, z01, z11` and `sx = (px - x_i)/hx`, `sy = (py - y_j)/hy` in `[0, 1]`. The interpolant is linear in x for a fixed y, linear in y for a fixed x, and equal to `z` at the 4 corners. Linear in x along the edge `y_j` gives `a = z00 + sx (z10 - z00)`, along the edge `y_(j+1)` gives `b = z01 + sx (z11 - z01)`. Linear in y between them gives the value `a + sy (b - a)`. The partial derivatives follow by differentiating: `dz/dy = (b - a)/hy` and `dz/dx = gx0 + sy (gx1 - gx0)` with `gx0 = (z10 - z00)/hx` and `gx1 = (z11 - z01)/hx`. The code does these steps in this order. A point outside the grid, or a bad grid, gives an error. No outside source is needed.
