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

Computes seven blocks of N=nx*ny*nw slopes, with node index `(i*ny+j)*nw+k`.
Their order is `zx,zy,zxy,zw,zxw,zyw,zxyw`. For example, zxyw has the
unit of z divided by the units of all three coordinates.

Derivation: Let D_x, D_y and D_w be the linear not-a-knot node-slope
operators derived in `docs/methods/bicubic.md#bicubic_slopes`. Each acts
only on its own coordinate index. In a double sum, the scalar matrix
coefficients for two different indices commute, so D_x D_y = D_y D_x;
the same argument applies to every pair. Assign bits 0,1,2 to x,y,w.
For each nonzero mask M, choose its lowest set bit b and apply D_b to
the block indexed by M with b removed, using z for mask zero. Induction
on the number of set bits yields exactly the mixed derivative for M.
The code visits masks 1..7; removing a bit always gives an earlier mask,
so every required source block is already present. This gives the seven
blocks above, with x-slopes of zy for zxy (the bicubic routine instead
uses y-slopes of zx; commutation proves equivalence in exact arithmetic).
The strides `ny*nw,nw,1` implement the three tensor indices.

Applying the univariate C2 spline operator in each direction produces a
surface that is C2 across every coordinate face: with the other variables
fixed it is a linear combination of the corresponding 1-D spline basis.
Two- and three-site axes use the same linear line/parabola rules as the
bicubic construction. All axes need at least two finite strictly
increasing knots and z needs N finite entries. Output needs exactly 7N
entries and work at least `3*max(nx,ny,nw)`. Shape, grid and work errors
are reported; line-solve or nonfinite-slope errors are `OutOfRange`.

## tricubic

Returns `[value,dz/dx,dz/dy,dz/dw]` from z and the seven slope blocks.

Derivation: On each axis use the Hermite polynomial derived by solving
the four endpoint equations in `docs/methods/bicubic.md#bicubic`:

```text
H = (1+2t)(1-t)^2 f0 + t^2(3-2t) f1
  + h*t*(1-t)^2 d0 + h*t^2*(t-1) d1,  t=(q-a)/h.
```

For each w endpoint and each y endpoint, fold in x the four value/slope
pairs `(z,zx)`, `(zy,zxy)`, `(zw,zxw)`, `(zyw,zxyw)`, retaining each
value and x derivative. Fold the first two pairs in y to obtain f,fy,fx;
fold the last two pairs to obtain g,gy,gx, where g is the w-slope field.
Finally fold `(f,g)` in w for value and dw, `(fx,gx)` for dx, and
`(fy,gy)` for dy. These are the code's ex, fw and final hv calls.
Each fold is linear. Expansion produces the products of the three
univariate Hermite factors over eight corners and eight derivative masks,
a total of 64 terms. Exchanging fold order only permutes this finite sum;
uniqueness follows by univariate Hermite uniqueness along each axis in
turn. Derivatives differentiate the factor of the requested coordinate
and include its `1/h`, preserving physical units.

At a cell face its normal endpoint basis restricts the value and normal
slope to the same two-dimensional Hermite traces on both sides. Tangential
derivatives differentiate that shared trace. Thus shared node data give
C1 throughout the cells and their faces; blocks from `tricubic_slopes`
give the stronger C2 tensor spline property proved there.

Axes and z have the slope routine's validation; slopes must contain 7N
finite entries and the query must be finite. Interior knots select the
right cell; final knots select the last cell. `Outside::Error` rejects
outside queries; `Outside::Extend` continues the boundary cell polynomial.
`Outside::Edge` evaluates at the nearest boundary coordinate and zeros the
partial derivative for each coordinate actually moved, as follows from
the constant extension on that outside interval. A coordinate exactly
on the boundary retains its interior derivative. Bad inputs or shapes
return errors; nonfinite values or gradient entries give `OutOfRange`.
