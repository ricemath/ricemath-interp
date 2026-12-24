# B-splines in Rust (INTERP-B-SPLINES-RS)

Module `ricemath_interp::bspline` (`src/bspline.rs`). Later tasks for other languages read the
signatures below. No function is re-exported at the crate root (design point I14). The crate
has no earlier function, type or result changed.

## Signatures

```rust
pub enum BsplineEnd<'a, T> { NotAKnot, Natural, Clamped { left: &'a [T], right: &'a [T] } }
pub fn bspline_work_len(n_coef: usize, k: usize) -> usize
pub fn bspline_basis<T: Float>(t: &[T], k: usize, x: T, out: &mut [T]) -> Result<usize, Error>
pub fn bspline_basis_derivs<T: Float>(t: &[T], k: usize, x: T, order: usize, out: &mut [T], ) -> Result<usize, Error>
pub fn bspline_value<T: Float>(t: &[T], c: &[T], k: usize, x: T) -> Result<T, Error>
pub fn bspline_derivative<T: Float>(t: &[T], c: &[T], k: usize, x: T, order: usize, ext: Extrapolate, ) -> Result<T, Error>
pub fn bspline_integral<T: Float>(t: &[T], c: &[T], k: usize, a: T, b: T) -> Result<T, Error>
pub fn bspline_insert_knot<T: Float>(t: &[T], c: &[T], k: usize, x: T, t_out: &mut [T], c_out: &mut [T], ) -> Result<(), Error>
pub fn bspline_interpolate_knots<T: Float>(t: &[T], x: &[T], y: &[T], k: usize, c: &mut [T], work: &mut [T], ) -> Result<(), Error>
pub fn bspline_interpolate<T: Float>(x: &[T], y: &[T], k: usize, t: &mut [T], c: &mut [T], work: &mut [T], ) -> Result<(), Error>
pub fn bspline_interpolate_end<T: Float>(x: &[T], y: &[T], k: usize, end: BsplineEnd<'_, T>, t: &mut [T], c: &mut [T], work: &mut [T], ) -> Result<(), Error>
pub fn bspline_least_squares<T: Float>(t: &[T], x: &[T], y: &[T], k: usize, c: &mut [T], work: &mut [T], ) -> Result<(), Error>
```

`T` is `f32` or `f64` (`T: Float`). A spline of degree `k` (0 to 7) with `n` coefficients has
`n + k + 1` knots. Work slices: `bspline_work_len(n_coef, k) = n_coef * (3k + 2)`.
Lengths: not-a-knot gives `n` coefficients and `n + k + 1` knots; natural and clamped (odd `k`)
give `n + k - 1` coefficients and `n + 2k` knots.

## Method and sources

All equations are derived from the definition of the basis (Cox-de Boor recurrence): the
derivative by coefficient differencing, the integral from
`d/dx sum_(m >= j) B_(m,k+1) = (k+1) B_(j,k)/(t_(j+k+1) - t_j)`, knot insertion by Boehm's
blend, interpolation and least squares by a banded Gauss elimination with row pivoting. The
citations are `read: none`, `locator: missing`. No constant is taken from memory.

## Tests and reference data

`tools/oracle/gen_bspline.py` writes `tests/bspline_data/bspline.tsv` (378 rows). It shares no
code with the crate: exact `Fraction` arithmetic for basis, derivative and value (route O) and
mpmath at 50 digits for interpolation (dense solve), least squares (normal equations at 50
digits) and partial integrals (`quad`) (route S). `tests/bspline.rs` replays the rows and checks
the partition of unity, exact reproduction of a polynomial of the degree of the spline, equality
with the present not-a-knot cubic spline, knot insertion, the end conditions, the sign of the
integral, a Schoenberg-Whitney violation and one invalid input for each limited argument.

## Measured accuracy (f64, largest error over all rows, in eps = 2.2e-16)

| item | error |
|---|---|
| basis values | 0.8 eps |
| value and derivatives (orders 0 to 3, scale: largest `|c|` times 16^order) | 2 eps times the scale |
| integral (scale: largest `|c|`) | 0.1 eps times the scale |
| interpolation, degrees 0 to 7, 9 points (scale 9) | 12 eps times the scale |
| least squares, degrees 0 to 7, 63 points | 25 eps times the scale |

The tests accept 16, 256, 256, 4096 and 1e6 eps times the scale. The error of interpolation
grows with the condition number of the knot spacing; the least-squares normal equations square the
condition number of the design matrix.

## Left out, with the reason

- Periodic ends: the cyclic banded system needs a second banded solver (corner entries). Later row.
- Natural and clamped ends for even degree: they have no standard definition without choosing a
  knot rule. Not-a-knot works for every degree 0 to 7.
- Versions with uncertainties (`_u`): the crate has no `_u` function, so no convention exists.
  For a spline linear in `c` the first-order rule is `var s(x) = sum_j B_j(x)^2 var c_j` when the
  coefficients are independent; the coefficients of an interpolating spline are not independent
  of the data, so a faithful rule needs the inverse band matrix. Later row.
- Weights in the least-squares fit and smoothing splines (a smoothing parameter): later.
- The C header, Java, Go and the other languages: the next tasks.

## Languages that have the functions now

C, C#, Java, Python, Perl, MATLAB and Octave, R and Fortran have every function above (double and float). COBOL and the Excel XLL: later rows.

Native ports:

- Rust, and Go (`go/bspline.go`, `go/smoothing.go`, a native port of the Rust code).
- Ada (`ada/src/ricemath_interp-bspline.ads`, a native port; the result is a `Check_Result` value, not an exception).
