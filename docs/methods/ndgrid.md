# Methods of src/ndgrid.rs

## linear_nd

Derivation. Multilinear interpolation is linear in each axis for fixed other coordinates and equals `z` at the knots. Find the cell of `p`; let `s_k = (p_k - lo_k)/h_k`. Fold the `2^N` corner values one axis at a time, first axis first, with `a + s_k (b - a)` (the one-axis linear interpolation); after `N` folds one value is left. `z` is row-major, last axis fastest. Points outside follow the `Outside` rule.

## linear_nd_grad

Derivation. As `linear_nd`. The partial derivative of axis `k` folds the corner values with `(b - a)/h_k` on axis `k` and with `a + s (b - a)` on the other axes, as the derivative of the fold of `linear_nd`. A partial is 0 on an axis that was moved to the edge.

## linear3

Same as `linear_nd_grad` with 3 axes, with the layout `z[(i ny + j) nw + k]`.

## nearest_nd

Calculates the value of `z` at the grid point whose coordinate on each axis is the knot of least distance; at a tie the lower knot. A definition.

## tricubic_slopes_len

Gives `7 nx ny nw`, the length of the slopes storage (7 blocks). A definition.

## tricubic_slopes

Calculates 7 blocks: `zx, zy, zxy, zw, zxw, zyw, zxyw`. Each is the not-a-knot cubic spline slope along the axis of the lowest letter of the block, applied to the block without that letter. Source: the tensor product of the method of `bicubic_slopes` by one more factor; de Boor not read.

## tricubic

Calculates the value and the gradient: cubic Hermite along x on the 4 cell edges, then along y, then along w, with `z, zx, zy, zxy, zw, zxw, zyw, zxyw` at the corners. The gradient comes from the derivatives of the same steps. Source: as `tricubic_slopes`.
