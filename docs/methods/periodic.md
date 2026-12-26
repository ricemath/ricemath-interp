# Methods of src/periodic.rs

## periodic_spline_slopes

Returns the node slopes d of the periodic C2 cubic spline. With n sites,
there are `m=n-1` unknowns; the final slope is copied from the first.
Let `h_i=x_(i+1)-x_i` and `s_i=(y_(i+1)-y_i)/h_i`. Indices on the
unknowns and intervals wrap modulo m. Coordinates have unit X, values Y,
and slopes Y/X. The period is `x_(n-1)-x_0`.

Derivation: On a piece let `u=q-x_i`. The Hermite polynomial is
`y_i + u*d_i + u^2*c2 + u^3*c3`. Substituting its value and derivative
at `u=h_i` gives

```text
c2=(3s_i-2d_i-d_(i+1))/h_i,
c3=(d_i+d_(i+1)-2s_i)/h_i^2.
p_i''(x_i)=(6s_i-4d_i-2d_(i+1))/h_i,
p_i''(x_(i+1))=(-6s_i+2d_i+4d_(i+1))/h_i.
```

Equate the right second derivative of piece i-1 to the left second
derivative of piece i and divide by 2. Collecting the three slopes gives

```text
d_(i-1)/h_(i-1) + 2(1/h_(i-1)+1/h_i)d_i + d_(i+1)/h_i
  = 3(s_(i-1)/h_(i-1)+s_i/h_i).
```

Multiplying by `h_(i-1)*h_i` gives exactly `row`:
`a_i=h_i`, `b_i=2(h_(i-1)+h_i)`, `c_i=h_(i-1)` and
`r_i=3(h_i*s_(i-1)+h_(i-1)*s_i)`. The equations also hold at the
periodic seam because both value and slope are identified there.
Each positive diagonal is twice the sum of the off-diagonal magnitudes.
If a homogeneous solution had a nonzero component of maximal magnitude,
its row equation would require that magnitude to be at most half itself.
Thus the solution is unique.

For m=2 the previous and next slope are the same unknown: add a_i+c_i
before solving the two equations by the determinant formula. For m>=3
let A be the cyclic matrix and `gamma=-b_0`. Form a tridiagonal T by
removing corners `A_(0,m-1)=a_0` and `A_(m-1,0)=c_(m-1)` and changing
its end diagonals to `b_0-gamma` and
`b_(m-1)-a_0*c_(m-1)/gamma`. Set

```text
u=(gamma,0,...,0,c_(m-1))^T,
v=(1,0,...,0,a_0/gamma)^T.
A=T+u v^T.
```

Multiplication verifies both restored corners and the two diagonal
corrections. The code solves `T q=r` and `T z=u` simultaneously by Thomas
elimination (stored in d and z). T retains positive strict diagonal
dominance: its first diagonal grows, and its last grows because gamma
is negative; so these solves are well-defined in exact arithmetic.
Substitute `d=q-z*f` into `A d=r`; the remainder is
`u*(v^T q-f*(1+v^T z))`. Choosing
`f=(v^T q)/(1+v^T z)` makes it zero, which is the code's `fact`.
The denominator cannot vanish because A and T are nonsingular.
Finally copy d_0 to d_(n-1).

Requires at least three finite strictly increasing sites, matching finite
values with exactly equal endpoints, d of length n and work of at least
2n. Violations give the corresponding grid, length, input or buffer error;
nonfinite computed slopes give `OutOfRange`. `tests/citation_values.rs`
checks every cyclic equation, including the two-unknown case, on unequal
widths; the existing periodic tests also replay independent fixtures.
