# Smoothing splines in Rust (INTERP-SMOOTHING-SPLINES-RS)

Module `ricemath_interp::smoothing` (`src/smoothing.rs`). Later tasks for other languages read the
signatures below. No function is re-exported at the crate root (design point I14). No present
function, type or result changed.

## Signatures

```rust
pub struct SmoothingFit<T> { /* private */ }
impl<T: Float> SmoothingFit<T> {
    pub fn lambda(&self) -> T
    pub fn edf(&self) -> T
    pub fn sse(&self) -> T
}
pub fn smoothing_spline_work_len(n: usize) -> usize
pub fn smoothing_spline_lambda<T: Float>(x: &[T], y: &[T], w: Option<&[T]>, lambda: T, fit: &mut [T], slopes: &mut [T], work: &mut [T]) -> Result<SmoothingFit<T>, Error>
pub fn smoothing_spline_sse<T: Float>(x: &[T], y: &[T], w: Option<&[T]>, target: T, fit: &mut [T], slopes: &mut [T], work: &mut [T]) -> Result<SmoothingFit<T>, Error>
pub fn smoothing_spline_gcv<T: Float>(x: &[T], y: &[T], w: Option<&[T]>, fit: &mut [T], slopes: &mut [T], work: &mut [T]) -> Result<SmoothingFit<T>, Error>
```

`T` is `f32` or `f64`. `x` is strictly increasing with at least 3 points. `w` is `None` (unit
weights) or one weight above 0 for each point. `fit` and `slopes` (output) have `n` values: the
fitted values and the slopes of the natural cubic spline at the knots; they are the arguments
`y` and `d` of `PiecewiseCubic::new`. `work` has at least `smoothing_spline_work_len(n) = 7 n`
values. Errors: `TooFewPoints`, `NotIncreasing`, `NotFinite`, `LengthMismatch` (`y`, `w`, `fit`,
`slopes`), `BufferTooShort`, `InvalidInput` (`w`, `lambda`, `target`), `OutOfRange`.

## Method and sources

The equations are derived from the definition of the smoothing spline (minimise
`sum w_i (y_i - g_i)^2 + lambda integral g''^2`). The minimiser is the natural cubic spline;
continuity of `g'` gives `R gamma = Q^T g`, the penalty is `gamma^T R gamma`, and the condition of
the minimum gives `(R + lambda Q^T W^-1 Q) gamma = Q^T y` and `g = y - lambda W^-1 Q gamma`. The
system has 5 bands and is solved by `L D L^T` in time proportional to `n`. The effective degrees
of freedom come from the trace of `W^-1 Q M^-1 Q^T`; the band of `M^-1` is found by the recursion
`Z = D^-1 L^-1 + (I - L^T) Z`, derived from `M^-1 = L^-T D^-1 L^-1`. The citations are
`read: none`, `locator: missing`. No constant is taken from memory. The search ranges are
`lambda_0 10^-d` to `lambda_0 10^d` with `d = floor(mantissa digits / 4)` (13 for `f64`, 6 for
`f32`) and `lambda_0` the ratio of the traces of `R` and `Q^T W^-1 Q`; they are a choice of the
search, not a fitted constant.

- `smoothing_spline_lambda`: one solve.
- `smoothing_spline_sse`: bisection of `log lambda` (100 halvings) on the squared error, which
  grows with `lambda` from 0 to that of the weighted least-squares line.
- `smoothing_spline_gcv`: `V(lambda) = n sse / (n - edf)^2`, `n - edf` computed as
  `lambda * trace` (no cancellation for a small `lambda`); scan with 2 points per decade, then 30
  halvings of the best interval (about 110 solves).

## Tests and reference data

`tools/oracle/gen_smoothing.py` writes `tests/smoothing_data/smoothing.tsv` (103 rows). It shares
no code with the crate: mpmath at 60 digits builds the natural spline of each unit vector from a
dense system of the `4 (n - 1)` piece coefficients, gets the penalty matrix by `quad`, solves
`(W + lambda K) g = W y` densely and takes `edf` as the trace of `(W + lambda K)^-1 W`. The
cross-validation rows come from a scan of `log10 lambda` in steps of 0.05 and a golden-section
refinement. `tests/smoothing.rs` replays the rows (n = 3 to 12; with and without weights;
`lambda` from 0 to 2^20), and checks `lambda = 0` against the natural cubic spline of the crate,
a very large `lambda` against the weighted least-squares line, the agreement with
`PiecewiseCubic`, the scaling of `y` and `x`, `f32`, 20000 points, and one invalid input for each
argument that has a limit.

## Measured accuracy (f64, largest error over all rows)

| item | error |
|---|---|
| fitted values, given `lambda` (scale: largest `|y|`, at least 1) | 135 eps times the scale |
| effective degrees of freedom (scale `n`) | 45 eps times the scale |
| squared error (scale `n` times the square of the largest `|y|`) | 28 eps times the scale |
| `lambda` for a squared-error target | 1.4e-11 relative |
| squared error against the target | below 1e-9 relative |
| `lambda` of cross-validation (rows with one minimum) | 1.7e-7 relative |

The tests accept 4096 eps times the scale, 1e-7 relative, 1e-9 relative and 1e-4 relative. The
score of cross-validation is flat at its minimum, so `lambda` is known to about the square root
of eps at best.

## Left out, with the reason

- Versions with uncertainties (`_u`): the crate has no `_u` function, so no convention exists.
  The fit is linear in `y` (`g = A y`), so a first-order rule is `var g = A diag(sigma^2) A^T`;
  it needs the band of the hat matrix `A` and is a later row.
- Periodic smoothing splines and other end conditions: the minimiser over all functions has
  natural ends; others need a different penalty. Later.
- Cross-validation with several local minima: the best point of the scan is refined. A narrow
  minimum between two scan points can be missed. If the best score is at an end of the search
  range, the end `lambda` is returned.
- Cross-validation by leave-one-out with other scores (for example `Cp`, REML): later.
- The C header, Java, Go and the other languages: the next tasks.

## Languages that have the functions now

C, C#, Java, Python, Perl, MATLAB and Octave, R and Fortran have all three functions (double and float). COBOL and the Excel XLL: later rows.

Native ports:

- Rust, and Go (`go/bspline.go`, `go/smoothing.go`, a native port of the Rust code).
- Ada (`ada/src/ricemath_interp-smoothing.ads`, a native port; no weights is an empty vector).
