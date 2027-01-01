# Methods of src/bspline.rs

These derivations start from the recurrence below, not from a read publication.
`k` is the degree (0 to 7), not the order. There are `n = len(t)-k-1`
coefficients and a nonempty domain `[t_k,t_n]`. Knots are finite and
nondecreasing, with at least `2k+2` entries. Abscissae have unit X;
coefficients and ordinates have unit Y. A basis value is dimensionless.
The named Schoenberg–Whitney theorem below is used, not proved here.

## bspline_work_len

Gives the size of the banded storage that the fitting functions need for `n_coef`
coefficients and degree `k`: `n_coef * (3k + 2)` elements.

## bspline_basis

Returns span `i` and `k+1` entries `out[m]=B_(i-k+m,k)(x)`.

Derivation: Define `B_(j,0)` as the indicator of `[t_j,t_(j+1))` and set

```text
B_(j,p) = (x-t_j)/(t_(j+p)-t_j) B_(j,p-1)
        + (t_(j+p+1)-x)/(t_(j+p+1)-t_(j+1)) B_(j+1,p-1).
```

A zero-denominator term is defined as zero, including a collapsed support.
Induction gives support `[t_j,t_(j+p+1)]`: both terms vanish off that
interval. On the chosen nonempty span, degree zero therefore starts with
one value, 1. At stage `p`, the previous `p` local values each contribute
to two neighbours. Their common denominator is
`right[r+1]+left[p-r]=t_(i+r+1)-t_(i+1-p+r)`; the numerators are
`right[r+1]=t_(i+r+1)-x` and `left[p-r]=x-t_(i+1-p+r)`.
Thus `saved + right*temp` and the next `saved=left*temp` in `basis_local`
are exactly the two terms of the recurrence. These denominators enclose
the active positive-width span, so the local algorithm never divides by a
collapsed support. Induction also gives nonnegative values on the domain
and partition of unity: summing over j pairs the two coefficients of each
lower-degree basis into 1. Terms with zero support contribute nothing.

At an interior knot the nonempty span to the right supplies the value;
at `t_n` the last nonempty span supplies its left limit. `x` must be finite
and in the domain. Invalid degree, knots, point or short output produce the
corresponding input, grid, outside-grid or buffer error. Output needs at
least `k+1` entries; later entries are untouched.

## bspline_basis_derivs

Returns rows `out[r*(k+1)+m]`, for orders `0..order`, in units `X^-r`.

Derivation: Differentiate the recurrence on an open span. For degree one,
the degree-zero terms are constant, giving the identity below directly.
For degree p, put `A=t_(j+p)-t_j`, `C=t_(j+p+1)-t_(j+1)`,
`L=x-t_j`, `R=t_(j+p+1)-x`, `U=x-t_(j+1)`, `V=t_(j+p)-x`.
The product rule first gives `B_(j,p-1)/A-B_(j+1,p-1)/C`.
Substituting the induction hypothesis into the remaining two derivatives
gives p-1 times a combination of degree p-2 bases. Its outer coefficients
are `L/(A*(t_(j+p-1)-t_j))` and
`-R/(C*(t_(j+p+1)-t_(j+2)))`. Its middle coefficient is
`(-L/A+R/C)/(t_(j+p)-t_(j+1))`.
Expanding `B_(j,p-1)/A-B_(j+1,p-1)/C` by the recurrence gives the same
outer coefficients; its middle numerator is `V/A-U/C`. These middle
numerators agree because `(L+V)/A=(R+U)/C=1`. The derivative is therefore
p times that lower-degree difference:

```text
D B_(j,p) = p B_(j,p-1)/(t_(j+p)-t_j)
          - p B_(j+1,p-1)/(t_(j+p+1)-t_(j+1)).
```

This completes induction; zero-support terms are omitted. For a linear
combination, reindex the negative group from j to j-1. The coefficient of
`B_(j,p-1)` is then `p*(c_j-c_(j-1))/(t_(j+p)-t_j)`.
For each basis column the code starts with a unit coefficient vector and
repeats this difference `r` times, then takes its dot product with the
local degree `k-r` basis. This gives each requested derivative without a
separate formula. It uses the same one-sided span convention as the value;
at a discontinuity these are piece derivatives, not distributional ones.
`order` must be at most k and output needs `(order+1)*(k+1)` entries;
other input errors are those of `bspline_basis`.

## bspline_value

Evaluates `s(x)=sum_j c_j B_(j,k)(x)` in units Y.

Derivation: By the support proof in `bspline_basis`, only indices
`i-k..i` contribute on span i. `local_coef` gathers those coefficients;
the order-zero path of `deriv_local` forms their dot product with the
recurrence values. This equals the defining full sum, including the
one-sided endpoint values. There must be exactly n finite coefficients.
The basis input rules apply, and a nonfinite result is `OutOfRange`.

## bspline_derivative

Evaluates a piece derivative of any nonnegative order r, in units `Y/X^r`.

Derivation: The regrouping in `bspline_basis_derivs` transforms a degree p
coefficient vector into the degree p-1 vector
`c'_j=p*(c_j-c_(j-1))/(t_(j+p)-t_j)`. Apply it successively with
`p=k,k-1,...,k-r+1`. On the selected span, the remaining local coefficients
multiply exactly the degree `k-r` basis. In `deriv_local`, descending q
preserves the old pair until its difference is computed; at step s the
active entries are `s..k`. For `r>k` the piece polynomial has derivative
zero. Order zero is the value dot product.

The value input rules apply. `Extrapolate::Error` rejects outside points;
`EndPiece` evaluates the same first or last nonempty span polynomial beyond
its end. The finite point and coefficient checks precede the above-degree
zero return. Nonfinite results are `OutOfRange`.

## bspline_integral

Evaluates the oriented integral on `[a,b]`, in units `Y*X`.

Derivation: Put `p=k+1` and let `Q_m=B_(m,p)` on the same knot sequence,
extended beyond its finite ends as needed for this local argument. Summing
the derivative identity from m=j upward cancels every interior term:

```text
D sum_(m>=j) Q_m = p B_(j,k)/(t_(j+p)-t_j).
F(x) = sum_j c_j (t_(j+p)-t_j)/p * sum_(m>=j) Q_m(x).
D F(x) = sum_j c_j B_(j,k)(x) = s(x).
```

Terms of zero support have zero weight. On an active span only the higher
basis indices `i-p..i` are nonzero. `antiderivative` accumulates their
suffix while traversing j downward. If `j+p<i`, the entire partition is
included and its suffix is 1; if `j>i`, it is zero. Higher basis functions
beyond index n-1 vanish on the domain, with the endpoint understood as a
one-sided limit. Consequently the finite suffix calculation has the same
derivative as F. Any integration constant cancels in `F(b)-F(a)`.
This also proves sign reversal and zero for equal bounds.

Both finite bounds must lie in the domain, even when equal or reversed.
Knot and coefficient validation is as for values; a nonfinite difference
is `OutOfRange`. Each evaluation costs O(n), using no caller work slice.

## bspline_insert_knot

Inserts x after span i and produces `len(t)+1` knots and `n+1` coefficients.

Derivation: Write Q for the basis after insertion. For degree p define
`a_(j,p)=1` when `j<=i-p`, `a_(j,p)=0` when `j>i`, and otherwise
`a_(j,p)=(x-t_j)/(t_(j+p)-t_j)`, where x is the inserted knot.
Degree zero simply splits the active interval; its old indicator is the
sum of its two new indicators, while all other intervals are copied with
the shifted index. Inductively substitute that identity at degree p-1
into the two terms of the old recurrence. Express the new basis terms by
the recurrence with the inserted knot. On the affected indices the factor
of the left new basis is `(x-t_j)/(t_(j+p)-t_j)` and the factor of the right
one is `(t_(j+p+1)-x)/(t_(j+p+1)-t_(j+1))=1-a_(j+1,p)`.
For an explicit coefficient check, write L,R for the two old recurrence
weights at a variable evaluation point q and l,r for the new ones.
Substitution on the left gives the three degree p-1 coefficients
`L*a_(j,p-1)`, `L*(1-a_(j+1,p-1))+R*a_(j+1,p-1)`, and
`R*(1-a_(j+2,p-1))`. Substitution on the proposed right side gives
`a_(j,p)*l_j`, `a_(j,p)*r_j+(1-a_(j+1,p))*l_(j+1)`, and
`(1-a_(j+1,p))*r_(j+1)`. Insert the linear fractions defining these
weights and cancel their knot differences: the first and third agree
by cancelling the common distance to the left and right end respectively;
the middle agrees after grouping its q coefficient and its constant.
At the two ends of the affected range the same cancellation uses a=1
or a=0. Outside that range the knot sequences coincide. This proves the
induction identity, including repeated knots by omitting zero supports:

```text
B_(j,k) = a_(j,k) Q_(j,k) + (1-a_(j+1,k)) Q_(j+1,k),
s = sum_j [a_(j,k)c_j + (1-a_(j,k))c_(j-1)] Q_(j,k).
```

Collecting coefficients proves the code's three branches: copy c_j for
`j+k<=i`, blend on `i-k<j<=i`, and copy `c_(j-1)` for `j>i`. The curve
and its units are unchanged. The blended denominators contain the active
span and are positive. Knot/value validation applies; the output lengths
must be exact, and inserting an already `(k+1)`-fold knot is rejected.

## bspline_interpolate_knots

Finds n coefficients for n strictly increasing finite sites and n finite
ordinates, using caller-supplied knots. Sites must lie in the knot domain.

Derivation: Inserting each site into `s(x_i)=y_i` gives `A c=y` with
`A_ij=B_(j,k)(x_i)`. The support proof gives at most k+1 consecutive
nonzero entries per row. For ordered admissible sites, this fits lower
and upper bandwidth k. The code first applies the Schoenberg–Whitney
condition: each ordered basis support must receive a site where that
basis is positive (allowing the nonzero clamped endpoint limits). The
Schoenberg–Whitney theorem is the nonsingularity result used here; it is
not a conclusion proved just by writing the linear equations.

`interpolate_core` assembles the local entries and y into the band and
right side. Elimination with row pivoting subtracts multiples of one
equation from the later equations; applying the same subtraction to the
right side preserves the solution set. Back substitution then solves the
triangular equations, proving the returned c satisfies the original
conditions in exact arithmetic. Extra upper-band storage accommodates
pivot fill. The work length is `n*(3k+2)`. Bad shapes, failed support
matching, singular elimination or nonfinite coefficients return errors.
Coefficients have unit Y; the matrix is dimensionless.

## bspline_interpolate

Builds knots and coefficients for not-a-knot interpolation.

Derivation: This calls `bspline_interpolate_end` with `NotAKnot`, so there
are n interpolation equations for n coefficients. To count the knots,
repeat each endpoint k+1 times and supply n-k-1 interior knots. For odd k,
write `r=(k+1)/2`; the interior knots are `x_r..x_(n-r-1)`. For even k,
write `r=k/2`; they are the midpoints `(x_j+x_(j+1))/2` for
`j=r..n-r-2`. These are precisely the indices in the knot-building loop.
For cubic k=3 this omits the second and penultimate sites as knots.
Across each omitted site there is one polynomial rather than two pieces,
so its third derivative cannot jump: the not-a-knot constraint is built
into the space before solving the interpolation equations. The linear
system derivation is in `bspline_interpolate_knots`. For k=0 the midpoint
knots select one constant per site; k=1 gives the piecewise line.

Degree is 0 to 7; the site count must be at least k+1; for k=0 the nonempty
knot-domain requirement additionally rules out a single site. Outputs need n coefficients and n+k+1
knots; work needs `n*(3k+2)`. Finite, increasing-site, ordinate, length,
work and solve checks apply. Knots have unit X and coefficients unit Y.

## bspline_interpolate_end

Builds an interpolant with not-a-knot, natural or clamped ends.

Derivation: For not-a-knot use the preceding construction. Otherwise k
must be odd. Retain every interior site as a simple knot and repeat each
endpoint k+1 times. There are `n+k-1` coefficients. Interpolation supplies
n equations, leaving k-1 conditions; put `h=(k-1)/2` at each end.
Clamped conditions give derivatives of orders 1..h. Natural conditions
set orders `(k+1)/2..k-1` to zero. Since differentiation is linear in c,
each extra row is `sum_j D^r B_(j,k)(x_end)c_j = specified_value`, with
basis derivatives obtained by the proved coefficient differences.
`interpolate_core` places the h left rows before the data rows and h
right rows after them, preserving the band, then solves the combined
square system by the row operations described above. This derives the
assembled equations; singular cases are reported rather than presumed
solvable. For k=1, h=0 and both choices reduce to line interpolation.

At least two increasing finite sites and matching finite ordinates are
required. Natural/clamped outputs have `n+k-1` coefficients and `n+2k`
knots. Clamped arrays each need h finite values; order r has unit `Y/X^r`.
Work needs `bspline_work_len(n_coef,k)`. Unsupported even degree, wrong
lengths, short work, singularity and nonfinite results produce errors.

## bspline_least_squares

Fits finite ordinates at nondecreasing finite sites in the knot domain,
with at least as many sites as coefficients. Repeated sites are allowed.

Derivation: With `B_ij=B_(j,k)(x_i)`, minimise
`J(c)=sum_i (sum_j B_ij c_j-y_i)^2`. Taking the derivative in coordinate l
and dividing by 2 gives `sum_i B_il(sum_j B_ij c_j-y_i)=0`, hence
`B^T B c=B^T y`. This is the packet's weighted equation with `W=I`;
there is no weight argument. The nested local loops accumulate exactly
`B_ip B_iq` into the matrix and `B_ip y_i` into the right side. Overlapping
supports differ in index by at most k, so the normal matrix is banded.
For any nonzero vector v, `v^T B^T B v=sum_i (sum_j B_ij v_j)^2`.
A subset satisfying the Schoenberg–Whitney condition gives a nonsingular
square submatrix by the theorem used above, so this sum is positive.
Consequently the stationary point is the unique minimiser. The code's
greedy support match checks for such a subset, then banded elimination
solves the normal equations. This positivity argument is conditional on
the named theorem, not a proof of that theorem.

Coefficients have unit Y and J has unit Y squared. Exact output and work
lengths are as for the supplied-knot interpolator. Invalid sites, shapes,
failed support matching, singular solves and nonfinite coefficients return
errors. In floating point the normal equations can magnify conditioning;
no exact-arithmetic claim here supplies a universal error bound.
