# Floater-Hormann rational interpolation (Rust)

Task: INTERP-FLOATER-HORMANN-RATIONAL-RS. Source: M. S. Floater and K. Hormann, Numerische Mathematik
107 (2007) 315, read via the equations of this task. Module: `src/rational.rs`, re-exported at the
crate root as `ricemath_interp::rational`.

## New signatures (Rust, generic over `Float`: `f32` and `f64`)

```rust
pub fn floater_hormann_weights<T: Float>(x: &[T], d: usize, w: &mut [T]) -> Result<(), Error>;
pub fn barycentric_rational_eval<T: Float>(x: &[T], y: &[T], w: &[T], t: T, extrapolate: Extrapolate) -> Result<T, Error>;
pub fn barycentric_rational_derivative<T: Float>(x: &[T], y: &[T], w: &[T], t: T, extrapolate: Extrapolate) -> Result<T, Error>;
pub fn floater_hormann<T: Float>(x: &[T], y: &[T], d: usize, w: &mut [T], t: T, extrapolate: Extrapolate) -> Result<T, Error>;
```

`extrapolate` is the crate's `Extrapolate`: `Error` returns `OutsideGrid` for `t` outside `[x_0, x_n]`;
`EndPiece` continues the rational formula past the ends (the formula is defined there, so no separate
end piece is needed). The weights are computed with each factor scaled by the mean step; the scale
cancels in the result.

Languages after Rust read these signatures. The C, Python, Go and other bindings are not part of this
task.

Languages that have the functions now: C and the languages over the C library (earlier task), Go
(`go/rational.go`), Ada (`ada/src/ricemath_interp-rational.ads`), WebAssembly and JavaScript
(`wasm/js/interp.js`, functions 39 to 42) and the Excel add-in (`excel/src/rational.ts`).

## Measured accuracy (Rust tests in `tests/rational.rs`)

| Check | Result |
|---|---|
| Cubic on 7 uneven points, d = 3 (exact polynomial) | error below 1e-11 |
| Node values | returned exactly (`assert_eq!`) |
| Derivative of the same cubic, off-node and at nodes | error below 1e-9 |
| d = n, quadratic on 3 points | error below 1e-12 |
| exp on [0, 1], d = 3, equal steps: ratio of error when the step is halved | 6.9 (n 8 to 16), 7.7 (16 to 32), 8.8 (32 to 64), 14.7 (64 to 128); tends to 16, the order d + 1 = 4 |
| 1/(1 + 25 x^2), 21 equal points, d = 3 | max error on a 401-point grid below 0.1 (no swing at the ends) |
| Constant data, steps 1e-200 and 1e150 | finite and within 1e-12 of the constant |

The order-4 rate is reached only after a few halvings: at n = 8 the ratio is 6.9, not 16.

## Not done, and why

- **Reference values from mpmath.** The check against independent reference values uses exact
  polynomial and derivative values instead. A generator in `tools/oracle/` with fixtures and a
  `MANIFEST` entry was not written in this task (the task says the fixture generators are shared; that
  change needs its own row).
- **Uncertainty versions (`_u`, `_propagate`).** No first-order rule is given in the task text, so none
  is added.
- **`_f32` names.** The functions are generic over `Float`, so `f32` is covered by the same code (tested
  in `f32_path_agrees_with_f64_for_a_cubic`); no separate names are added.
- **Automatic choice of `d`.** Not in the task; the docs recommend 3 and warn about a large `d` with
  equal steps.
