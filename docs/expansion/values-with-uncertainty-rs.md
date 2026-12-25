# Values with uncertainty (Rust)

Row INTERP-VALUES-WITH-UNCERTAINTY-RS. Module `ricemath_interp::uncertain` (`src/uncertain.rs`). Later
tasks for the other languages read the signatures below. Every function is generic over `f32` and `f64`
(`T: Float`); results are plain tuples because the crate depends on `libm` only.

## Signatures

```rust
pub fn influence_weights_linear<T: Float>(x: &[T], xq: T, out: &mut [T]) -> Result<(), Error>;
pub fn influence_weights_cubic<T: Float>(x: &[T], end: EndCondition<T>, xq: T, out: &mut [T], work: &mut [T]) -> Result<(), Error>; // work >= 3 n
pub fn linear_u<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T) -> Result<(T, T), Error>;
pub fn linear_u_cov<T: Float>(x: &[T], y: &[T], cov: &[T], xq: T) -> Result<(T, T), Error>; // cov: n * n, row-major
pub fn linear_u_xq<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T, u_xq: T) -> Result<(T, T), Error>;
pub fn covariance_between_linear<T: Float>(x: &[T], u_y: &[T], xq1: T, xq2: T) -> Result<T, Error>;
pub fn cubic_u<T: Float>(x: &[T], y: &[T], u_y: &[T], end: EndCondition<T>, xq: T, work: &mut [T]) -> Result<(T, T), Error>; // work >= 4 n
pub fn cubic_u_cov<T: Float>(x: &[T], y: &[T], cov: &[T], end: EndCondition<T>, xq: T, work: &mut [T]) -> Result<(T, T), Error>; // work >= 4 n
pub fn cubic_u_xq<T: Float>(x: &[T], y: &[T], u_y: &[T], end: EndCondition<T>, xq: T, u_xq: T, work: &mut [T]) -> Result<(T, T), Error>; // work >= 4 n
pub fn covariance_between_cubic<T: Float>(x: &[T], u_y: &[T], end: EndCondition<T>, xq1: T, xq2: T, work: &mut [T]) -> Result<T, Error>; // work >= 5 n
pub fn pchip_u<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T, work: &mut [T]) -> Result<(T, T, bool), Error>; // work >= 3 n
pub fn pchip_u_xq<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T, u_xq: T, work: &mut [T]) -> Result<(T, T, bool), Error>;
pub fn akima_u<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T, work: &mut [T]) -> Result<(T, T, bool), Error>;
pub fn akima_u_xq<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T, u_xq: T, work: &mut [T]) -> Result<(T, T, bool), Error>;
```

The third element of the PCHIP and Akima results is `rule_switch`.

## Notes on the work list

- No draft in `docs/sverif/proposed/` names these jobs (the drafts there are `bilinear_values`,
  `cubic_cumulative_integral`, `cubic_derivative_sorted`, `linear_inverse_sorted`,
  `nearest_values_sorted`); no draft was moved and no name was merged.
- The text asks for `influence_weights_cubic` without n spline fits. Choice made: `n^2` total, i.e. one
  `O(n)` tridiagonal solve for each unit vector, with the slope solver of the crate; the adjoint solve (`n`
  per query after an `n` set-up) needs the factor of the matrix to be kept and was left out.
- A `Clamped` or `SecondDerivative` end condition with end values that are not 0 makes the spline affine in
  `y`; the weights are the result for `e_i` minus the result for the zero table, so they sum to 1.
- The influence window of `pchip_u` is 4 points and of `akima_u` 6 points; both confirmed from the slope
  formulas (PCHIP slope at a knot uses 3 points, Akima 5).
- `rule_switch` is true when the forward and backward differences of a point differ by more than 10 % and
  by more than a rounding-noise floor (`1000 eps |S| / u_i`), so a straight line never sets it.

## Measured accuracy

- Influence weights against `tests/uncertain_data/weights.tsv` (60 cases, 3 to 40 points, uneven grids,
  all end conditions; mpmath, 40 digits; `tools/oracle/gen_interp_u.py`): within `1e-12` (absolute for
  weights of size 1). Weights sum to 1 within `1e-13`.
- Monte Carlo (seed fixed, 200000 samples, 3 cases): the standard deviation of PCHIP and Akima agrees with
  `pchip_u` and `akima_u` within 2 % when `rule_switch` is false.

## Sources

- First-order propagation through a linear map, and the influence-weight form `S = sum L_i y_i`: derived
  for the task text; `read: none`; no source was read.
- Spline, PCHIP and Akima formulas: as in `spec/cubic_spline_slopes.yaml`, `spec/pchip_slopes.yaml` and
  `spec/akima_slopes.yaml`.

## Left out

- `_f32` copies: the functions are generic, so `f32` works without a copy.
- `_propagate` versions: the crate has none.
- PCHIP and Akima with a covariance matrix, and covariance between two PCHIP or Akima values: the
  sensitivities are local and not linear (`rule_switch`); a later task can reuse the sensitivities.
- `cubic_u_cov` with an uncertain `xq`: use `cubic_u_xq` or `cubic_u_cov`.
- The uncertainty type of ricemath-core: this crate does not use it today.
- `capi/` and the language folders: the next tasks.

## Languages that have these functions now

C (`capi/`), Java (`java/`), Python with ctypes (`python/`), Go (`go/`), WebAssembly and JavaScript (`wasm/`) and the Excel add-in (`excel/`: `INTERPOLATE_U` for `linear_u`, `cubic_u`, `pchip_u` and `akima_u`). Not yet: Ada, C#, the pyo3 module, Perl, MATLAB and Octave, R, Fortran, COBOL, Excel XLL.
