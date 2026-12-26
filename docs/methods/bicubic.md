# Methods of src/bicubic.rs

## bicubic_slopes

Computes three blocks `zx,zy,zxy`, each of `N=nx*ny` entries with node
layout `i*ny+j`. Coordinates x and y may have different units X and Y;
z has unit Z. The blocks have units Z/X, Z/Y and Z/(X*Y).

Derivation: For fixed grid x, the not-a-knot spline slope equations are
linear: `A_x d=R_x z`. Their unique solution defines a linear operator
`D_x=A_x^-1 R_x`; the two-site line and three-site parabola rules are
also linear. Applying it to every column yields zx. Applying the analogous
D_y to every row yields zy. Applying D_y to each row of zx gives zxy.
For a node array Z these operations are `D_x Z`, `Z D_y^T`, and
`D_x Z D_y^T`. Associativity proves that taking cross slopes in either
order agrees in exact arithmetic. This explains both the three line
passes of the code and why the cross block is a slope of slopes.

To see the global C2 property, let S_x and S_y denote the univariate
not-a-knot interpolants defined by those slopes and the Hermite form in
`bicubic` below. For each fixed y, the tensor surface is a linear
combination of S_x basis splines, hence C2 across x knots. The same
argument applies to y because the operators commute. Thus using these
computed blocks gives a tensor cubic spline, including its small-grid
line/parabola cases. This claim is stronger than the C1 continuity of
arbitrary shared Hermite node data; it uses the 1-D spline equations.

Both finite axes must be strictly increasing with at least two points;
z must have N finite values. Output needs exactly 3N entries, work at
least `3*max(nx,ny)`. Bad grids, lengths or work give the corresponding
error. A failed line solve or nonfinite computed slope gives `OutOfRange`
with name `slopes`.

## bicubic

Evaluates `[value,dz/dx,dz/dy]` from z and the three slope blocks.

Derivation: On `[a,b]` set `h=b-a`, `t=(q-a)/h`. Write a cubic as
`A+B*t+C*t^2+D*t^3`. Its endpoint values f0,f1 and physical slopes d0,d1
imply `A=f0`, `B=h*d0`, `C+D=f1-f0-h*d0` and
`2C+3D=h*d1-h*d0`. Solving the last two equations and collecting data
coefficients gives

```text
H(q)=h00(t)f0 + h01(t)f1 + h*h10(t)d0 + h*h11(t)d1,
h00=(1+2t)(1-t)^2, h01=t^2(3-2t),
h10=t(1-t)^2,      h11=t^2(t-1).
```

The factor h is required to convert a physical slope to the unit of a
value. Derivatives replace each h_ab by `h_ab'/h`, so slope terms lose
their h. This is the normalized form of `hermite_local`.
On each y edge, the code applies H_x to `(z,zx)`, obtaining f and fx;
it also applies H_x to `(zy,zxy)`, obtaining g and gx. It then applies
H_y to `(f,g)` for value and y derivative, and H_y to `(fx,gx)` for the
x derivative. Expanding gives the sum over the four corners and the four
data types of products of an x basis factor and a y basis factor.
Finite sums and multiplication commute, so reversing x and y gives the
same polynomial in exact arithmetic. The 16 corner values and first and
mixed derivatives determine this polynomial uniquely: apply uniqueness
of the four-condition univariate Hermite problem in each direction.

At an x face the endpoint basis reduces the value trace to H_y of the
shared z and zy data, and the x derivative trace to H_y of the shared zx
and zxy data. Both neighbouring cells use these same traces. The y
argument is identical, proving C1 for any shared node data. C2 requires
the slope construction above. Each derivative has its corresponding
physical unit, Z/X or Z/Y.

The axes and z obey the slope routine's grid/value rules. Slopes need
3N finite entries, and the query must be finite. An interior knot belongs
to its right cell, the final knot to the last cell. `Extrapolate::Error`
rejects outside points; `EndPiece` continues that boundary polynomial
without restricting t to [0,1]. Nonfinite results give `OutOfRange` with
name `value`; grid, length and point errors are reported before evaluation.
