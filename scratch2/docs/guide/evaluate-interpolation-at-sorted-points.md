# Evaluate interpolation at sorted points

Evaluate linear or cubic interpolation at many sorted coordinates in U and write values in V to a caller-owned slice. Use `linear_values_sorted` or `cubic_values_sorted` with an existing curve. Both accept repeated queries and empty batches.

## Compute distance from time

Run this body in a function returning `Result<(), ricemath_interp::Error>`.

```rust
use ricemath_interp::{
    Extrapolate, Linear, PiecewiseCubic, cubic_values_sorted, linear_values_sorted,
};
let time_s = [0.0_f64, 1.0];
let distance_m = [0.0, 1.0];
let speed_m_s = [1.0, 1.0];
let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
let curve = PiecewiseCubic::new(&time_s, &distance_m, &speed_m_s, Extrapolate::Error)?;
let queries_s = [0.0, 0.5, 0.5, 1.0];
let (mut linear_m, mut cubic_m) = ([0.0; 4], [0.0; 4]);
linear_values_sorted(&line, &queries_s, &mut linear_m)?;
cubic_values_sorted(&curve, &queries_s, &mut cubic_m)?;
println!("linear distances [m]: {linear_m:?}; cubic distances [m]: {cubic_m:?}");
assert_eq!(linear_m, queries_s);
assert_eq!(cubic_m, queries_s);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| Curve knots, values, slopes | U, V, V/U | Checked by `Linear::new` or `PiecewiseCubic::new`; n ≥ 2 | Constructor errors; see related guide |
| `t` | U (s here) | m finite nondecreasing points; inside grid with `Error` | `InvalidInput`, `OutsideGrid` |
| `out` | V (m here) | Exactly m entries, including m = 0 | `LengthMismatch` |

## Handle errors

Output length is checked first. Nonfinite or decreasing queries return `InvalidInput`. Nonfinite results return `OutOfRange`. Propagate errors with `?`. After a query error, only the earlier outputs are valid. Do not use the buffer as a complete result. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json): route O ratio = `abs(result - oracle) / (k * eps * scale)`; ≤ 1 passes. These fixture measurements use row-specific scales and tolerances, not a uniform relative-error guarantee. The report has no separate batch entry. Scalar `linear/points` maxima: f64 **0.01293**, f32 **0.007235**; `hermite/points`: f64 **0.07257**, f32 **0.06129**. [Batch tests](../../tests/batch.rs) check agreement with scalar evaluation, including identical bits.

## Pitfalls

Queries must be nondecreasing, not strictly increasing. These functions return values only, not derivatives. The curve’s `EndPiece` rule extends end polynomials; it never wraps periodic queries. Use the same float type for curve, queries and output. `f32` results can overflow even for finite inputs.

## Related

[Linear batch](../../spec/linear_values_sorted.yaml) and [cubic batch](../../spec/cubic_values_sorted.yaml) specs; [input and tolerance rules](../../PLAN.md). [Interpolate values, derivatives and integrals in one dimension](interpolate-values-derivatives-and-integrals.md); [Fit cubic splines with end conditions](fit-cubic-splines-with-end-conditions.md).
