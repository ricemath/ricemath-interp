# Scattered points in Rust (INTERP-SCATTERED-POINTS-RS)

Module `ricemath_interp::scattered` (`src/scattered.rs`). Later tasks for other languages read the
signatures below. No item is re-exported at the crate root. No present function, type or result
changed. the C library and some other languages have them now (see the end of this note).

## Signatures

```rust
pub enum Kernel { ThinPlate, Cubic, Gaussian, Multiquadric }
pub fn rbf_tail_len(kernel: Kernel, dim: usize) -> usize
pub fn rbf_coef_len(kernel: Kernel, dim: usize, n: usize) -> usize
pub fn rbf_work_len(kernel: Kernel, dim: usize, n: usize) -> usize
pub fn rbf_fit<T: Float>(kernel: Kernel, dim: usize, pts: &[T], y: &[T], shape: T, smoothing: T, work: &mut [T], coef: &mut [T]) -> Result<T, Error>
pub fn rbf_value<T: Float>(kernel: Kernel, dim: usize, pts: &[T], coef: &[T], shape: T, p: &[T]) -> Result<T, Error>
pub fn idw_value<T: Float>(dim: usize, pts: &[T], y: &[T], power: u32, p: &[T]) -> Result<T, Error>
```

`T` is `f32` or `f64`. `dim` is 1, 2 or 3. `pts` holds `n` points row-major (`pts[i * dim + k]`).
`rbf_fit` solves `[A + lambda I, P; P^T, 0] [c; b] = [y; 0]` and returns the condition estimate.
`coef` holds the `n` weights, then the tail (thin-plate and cubic: constant and one term per
coordinate; multiquadric: constant; Gaussian: none). `work` has `rbf_work_len` values, `coef` has
`rbf_coef_len` values. `rbf_value` costs `O(n)` and needs no work memory.

Errors: `InvalidInput` (`dim`, `shape`, `smoothing`, `power`, `p`), `TooFewPoints`, `LengthMismatch`,
`NotFinite`, `BufferTooShort` (`work`), `DuplicatePoints` (both indices), `IllConditioned`
(a bad condition number is reported, never a wrong result), `OutOfRange`.

## Memory and time

The fit stores an `N x N` matrix with `N = n + tail`: `8 N^2` bytes in `f64`, about `2 N^3 / 3`
operations. Sensible largest `n`: about 1000 in `f64` (8 MB, under a second); about 200 in `f32`.

## Accuracy (measured)

Reference rows come from `tools/oracle/gen_scattered.py` (a dense 60-digit mpmath solve; it shares
no code with the crate) in `tests/scattered_data/scattered.tsv`. The tests in `tests/scattered.rs`
check `rbf_value` against them to a relative `1e-8` (the condition of the system limits the
agreement), the interpolation property (smoothing 0) to `1e-11`, and a linear function to
rounding for thin-plate and cubic.

## Left out, with the reason

- Uncertainty versions (`_u`): the crate has none of this family. The first-order rule exists
  (`var s = sum w_i^2 var y_i`, the result is linear in `y`) and a later task can add it.
- Natural-neighbour interpolation: not in the work list.
- Dimensions above 3 and other kernels: not in the work list.
- Other languages: Perl, R, MATLAB, Octave, Fortran and COBOL: later tasks.

## Languages that have the functions now

Rust, the C library (`capi/`), C#, Java, Python, Go (`go/ndgrid.go`, `go/scattered.go`; native ports), Ada (`ada/src/ricemath_interp-ndgrid.ads`, `ada/src/ricemath_interp-scattered.ads`; native ports; the result is a record, not an exception), WebAssembly and JavaScript (`wasm/src/grids.rs` calls 17 to 25, `wasm/js/interp.js`; Excel: `excel/src/functions.ts`; the Office add-in, not the XLL). The length helpers are not in JavaScript or Excel; the fit and slopes calls size their own lists. The other languages (Perl, R, MATLAB, Octave, Fortran, COBOL): later rows.
