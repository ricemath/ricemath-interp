# AAA rational approximation in Rust (INTERP-AAA-RATIONAL-APPROXIMATION-RS)

Module `ricemath_interp::aaa` (`src/aaa.rs`). Later tasks for other languages read the signatures
below. No item is re-exported at the crate root. No present function, type or result changed.
The C library, Python, Go, Ada, WebAssembly and JavaScript, and Excel have the functions now (see "Languages" below).

## Signatures

```rust
pub fn aaa_work_len(n: usize, max_degree: usize) -> usize
pub fn aaa_fit<T: Float>(z: &[T], f: &[T], tolerance: T, max_degree: usize, out: &mut [T], work: &mut [T]) -> Result<usize, Error>
pub fn aaa_eval<T: Float>(out: &[T], x: T) -> Result<T, Error>
```

`T` is `f32` or `f64`. `z` are real and all different, `f` real. `max_degree` is 1 to 60 (a value of
`n` or more is cut to `n - 1`). `out` has at least `3 * max_degree` numbers; `aaa_fit` returns
`m`, and `out[..m]` are the support points, `out[m..2m]` their values, `out[2m..3m]` the weights.
`aaa_eval` takes `&out[..3 * m]`. `work` has `aaa_work_len(n, max_degree)` numbers
(`n + n D + 2 D^2 + D`, `D = max_degree`).

Errors: `LengthMismatch` (`f`), `TooFewPoints` (`z`, fewer than 2), `NotFinite` (`z`, `f`, `x`),
`InvalidInput` (`z` equal points, `tolerance`, `max_degree`, `out` length in `aaa_eval`),
`BufferTooShort` (`out`, `work`), `OutOfRange` (a value is not finite, a pole).

## Method

`r(x) = (sum_j w_j f_j / (x - z_j)) / (sum_j w_j / (x - z_j))`. Start with `r` = mean of `f`. Each
step adds the sample of the largest `|f_i - r(z_i)|` to the support points, builds
`A_ij = (f_i - f_j)/(z_i - z_j)` for the other samples, takes `w` as the right singular vector of the
smallest singular value (`|w| = 1`) and stops when the largest error at the other samples is at or
below `tolerance * max|f|` or `m` is `max_degree`. The singular vector: Householder factorisation
of `A`, then one-sided Jacobi rotations on the square triangular factor (the columns of `R V`
become orthogonal; the column of smallest norm gives the vector). It was derived from the
definition; no code of another library was read.

## Measured accuracy

Reference values: `tools/oracle/gen_aaa.py` (mpmath, 60 digits; `tests/aaa_data/aaa.tsv`). Error is
`|r - exact| / max(1, |exact|)` at the query points of the file.

| Case | samples | tolerance | m | largest error |
|---|---|---|---|---|
| rational of type (3, 3) | 41 on [-1, 1] | 1e-13 | 4 | below 1e-12 (test bound) |
| exp(x) | 1000 on [-1, 1] | 1e-13 | 7 | 2.2e-16 |
| tan(pi x / 2) | 400 on [-0.98, 0.98], queries to 0.95 | 1e-10 | 7 | 1.4e-9 |

## Left out, with the reason

- `aaa_poles` (the finite eigenvalues of the pencil of the paper): the crate has no eigenvalue
  code, and the task says to write only fit and eval in that case. A later task can add it.
- Uncertainty versions (`_u`, `_propagate`): the crate has none for any function; the weights come
  from a singular vector and have no useful first-order rule in the data.
- `_f32` versions: the functions are generic over `f32` and `f64`.
- Removal of false pole pairs (Froissart doublets): a tolerance below the noise of the data gives
  poles that mean nothing; this version does not remove them. Use a tolerance at or above the noise.
- Complex samples, weighted or vector-valued data, the sample-selection rule of the paper for
  several functions: not in the task.

## Languages

| Language | Status |
|---|---|
| C (`capi/`) | `rm_interp_aaa_work_len`, `rm_interp_aaa_fit`, `rm_interp_aaa_eval` and the `_f32` forms of fit and eval. Test: `capi/tests/aaa.rs`. |
| Python (ctypes) | `aaa_work_len`, `aaa_fit`, `aaa_eval` and the `_f32` forms. Test: `python/tests/test_aaa.py`. The pyo3 module does not have them. |
| Go (`go/`) | `AaaWorkLen`, `AaaFit`, `AaaEval`. Test: `go/aaa_test.go`. |
| Ada (`ada/`) | `Work_Len`, `Fit`, `Eval` in `RiceMath_Interp.Aaa`. Test: `Check_Aaa` in `ada/tests`. |
| WebAssembly and JavaScript (`wasm/`) | `aaaWorkLen`, `aaaFit`, `aaaEval` (functions 43 to 45). Test: `wasm/tests/aaa.mjs`. |
| Excel (`excel/`) | `AAA_FIT` and `AAA_EVAL`. `aaa_work_len` is not a worksheet function: the add-in makes the work space. Test: `excel/tests/page-examples.test.ts`. |
| C#, Java, Perl, MATLAB and Octave, R, Fortran, COBOL | Not yet. A later task adds them over the C functions. |
