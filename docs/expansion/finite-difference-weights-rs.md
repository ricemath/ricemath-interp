# Finite-difference weights in Rust (INTERP-FINITE-DIFFERENCE-WEIGHTS-RS)

Module `ricemath_interp::fd_weights` (`src/fd_weights.rs`). Later tasks for other languages read the
signatures below. No function is re-exported at the crate root (design point I14). No present
function, type or result changed.

## Signatures

```rust
// the limit of 32 nodes or window points is a private constant, MAX_NODES
pub enum StencilKind { Central, Forward, Backward } // #[non_exhaustive]
pub fn fd_weights<T: Float>(x0: T, nodes: &[T], derivative_order: usize, out: &mut [T], work: &mut [T]) -> Result<(), Error>
pub fn fd_weights_all_orders<T: Float>(x0: T, nodes: &[T], max_order: usize, out: &mut [T]) -> Result<(), Error>
pub fn fd_stencil_uniform<T: Float>(derivative_order: usize, accuracy_order: usize, kind: StencilKind, out: &mut [T]) -> Result<usize, Error>
pub fn derivative_sampled<T: Float>(x: &[T], y: &[T], derivative_order: usize, points: usize, out: &mut [T]) -> Result<(), Error>
pub fn derivative_at<T: Float>(x: &[T], y: &[T], xq: T, derivative_order: usize, points: usize) -> Result<T, Error>
pub fn derivative_sampled_u<T: Float>(x: &[T], y: &[T], u_y: &[T], derivative_order: usize, points: usize, out: &mut [T], out_u: &mut [T]) -> Result<(), Error>
pub fn derivative_at_u<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T, derivative_order: usize, points: usize) -> Result<(T, T), Error>
pub fn noise_gain<T: Float>(weights: &[T]) -> T
```

`T` is `f32` or `f64`. Units: `x` in `X`, `y` in `Y`; a weight of order `m` is in `1/X^m`, a derivative in `Y/X^m`.

- `fd_weights`: `nodes` has 1 to 32 distinct finite values in any order. `derivative_order < nodes.len()`.
  `out.len() == nodes.len()`, `work.len() >= nodes.len()`.
- `fd_weights_all_orders`: `out` is a table of `(max_order + 1) * n` values; row `m` is the weights of order `m`
  (order 0 gives the interpolation weights). The work memory is on the stack (`n <= 32`).
- `fd_stencil_uniform`: spacing 1 (divide by `h^m` for spacing `h`). Central: `derivative_order +
  accuracy_order - 1` points rounded up to odd, nodes `-k..k`. Forward: `derivative_order + accuracy_order`
  points, nodes `0..n-1`. Backward: nodes `-(n-1)..0`. Returns the number of points.
- `derivative_sampled`: the window of `points` samples for sample `i` starts at `i - (points - 1) / 2` (for an even
  number of points the extra sample is on the right), moved to stay inside the data; `out.len() == x.len()`.
  `derivative_at`: the same for the interval `[x_k, x_(k+1)]` that holds `xq` (`xq` in `[x_0, x_last]`).
- `derivative_sampled_u` and `derivative_at_u`: `u^2 = sum_j c_j^2 u_j^2` for independent samples; `u_y` finite and
  not negative. `noise_gain` = `sqrt(sum_j c_j^2)`; it grows as `1/h^m` (tested: halving `h` multiplies the gain
  by `2^m`).
- Errors: `TooFewPoints` (no nodes), `NotFinite`, `DuplicatePoints` (equal nodes), `NotIncreasing` (`x` in the
  sampled forms), `LengthMismatch` (`out`, `y`, `u_y`, `out_u`), `BufferTooShort` (`work`, `out` of the
  stencil), `InvalidInput` (`x0`, `xq`, `nodes` above 32, `derivative_order`, `max_order`, `accuracy_order`,
  `points` above the number of samples or 32, `u_y`), `OutsideGrid` (`xq`), `OutOfRange`.

## Method and sources

The definition is `sum_j c_j p(x_j) = p^(m)(x0)` for every polynomial `p` of degree below `n`; then `c_j` is the
`m`-th derivative at `x0` of the Lagrange basis polynomial `L_j` (derived for this task; no outside source read).
The code builds the coefficients of `L_j` in powers of `(x - x0)` by multiplying the factors
`((x - x0) - (x_i - x0)) / (x_j - x_i)` and takes `m!` times the coefficient of `(x - x0)^m`. The cost is `n^2` for
each `j`; the limit is 32 nodes. The recursive algorithm of Fornberg (Math. Comp. 51 (1988) 699-706) is cited
`read: none` and not used: there is no copy in `docs/sources/` and the run is offline. The uncertainty rule is
the standard one for a linear sum of independent values (derived; no source read).

## Validation

Generator `tools/oracle/gen_fd_weights.py` (standard library, exact `fractions.Fraction`) solves the moment
equations `sum_j c_j (x_j - x0)^k = m! [k = m]` by exact elimination and writes
`tests/fd_weights_data/fd_weights.tsv`: 100 cases (uniform and uneven grids, `x0` on a node, between nodes and
outside, `n = 2..12`, `m = 0..4`). Tests are in `tests/fd_weights.rs`.

Measured accuracy (f64): the 100 cases agree within 1e-12 of the largest weight (the test limit); a polynomial of
degree `n - 1` is differentiated within 1e-10 (relative to the largest term); `derivative_sampled` of `x^3` with
4 points on an uneven grid is exact within 1e-10 at every sample, the ends too. The five standard stencils of the
task text (3-point and 5-point central first and second derivative, 3-point forward first derivative) agree
within 1e-15. The `f32` versions are the same generic functions (checked at 1e-5).

## Left out

- `fd_weights_exact` (exact fractions): the crate has no exact number type from ricemath-core and no dependency
  may be added.
- `_f32` copies: every function is generic over `f32` and `f64`.
- `fd_weights_u`: the nodes are exact numbers, so there is no first-order rule to propagate.
- The recursive method of Fornberg: not read, see above. The simple method is the one in the code.
- No draft of `docs/sverif/proposed/` names this job (`cubic_derivative_sorted` is the derivative of a spline),
  so no draft was moved and no name was merged.
- `capi/` and the language folders: the next tasks.

## Languages that have these functions now

C (`capi/`), Java (`java/`), Python with ctypes (`python/`), Go (`go/`, all functions), WebAssembly and JavaScript (`wasm/`, all functions), Excel add-in (`excel/`: `FD_WEIGHTS` and `INTERPOLATE_U`; the page names the others) and Ada (`ada/`: the weights and derivatives only). Not yet: Ada values with uncertainty, C#, the pyo3 module, Perl, MATLAB and Octave, R, Fortran, COBOL, Excel XLL.
