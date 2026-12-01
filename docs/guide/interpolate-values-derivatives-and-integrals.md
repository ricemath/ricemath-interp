# Interpolate values, derivatives and integrals in one dimension

Use linear or cubic Hermite interpolation to compute values, derivatives and definite integrals, with units V, V/U and V·U. For distance in metres over time in seconds, cubic evaluation also gives acceleration in m/s². `PiecewiseCubic` uses supplied knot slopes; `Linear` needs only knots and values.

## Compute distance from time

Run this body in a function returning `Result<(), ricemath_interp::Error>`.

```rust
use ricemath_interp::{Extrapolate, Linear, PiecewiseCubic};
let time_s = [0.0_f64, 1.0, 2.0];
let distance_m = [0.0, 1.0, 8.0];
let speed_m_s = [0.0, 3.0, 12.0];
let curve = PiecewiseCubic::new(&time_s, &distance_m, &speed_m_s, Extrapolate::Error)?;
let [distance, speed, acceleration] = curve.eval(1.5)?;
let area = curve.integral(0.0, 2.0)?;
println!("{distance} m, {speed} m/s, {acceleration} m/s²; integral {area} m·s");
assert_eq!(
    [distance, speed, acceleration, area],
    [3.375, 6.75, 9.0, 4.0]
);
let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
println!("linear [m, m/s]: {:?}", line.eval(1.5)?);
assert_eq!(line.eval(1.5)?, [4.5, 7.0]);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | U (s here) | n ≥ 2, finite, strictly increasing | `TooFewPoints`, `NotFinite`, `NotIncreasing` |
| `y`, cubic `d` | V (m), V/U (m/s) | Exactly n finite entries each | `LengthMismatch`, `NotFinite` |
| `t`, limits `a`, `b` | U (s) | Finite; in [x₀, xₙ₋₁] with `Error` | `InvalidInput`, `OutsideGrid` |

## Handle errors

Correct invalid slices using the errors in the table. Propagate errors with `?`, as above. A nonfinite computed result returns `OutOfRange`; rescale units or use `f64`. Use `Extrapolate::EndPiece` only when extending an end polynomial is intended. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json): route O ratio = `abs(result - oracle) / (k * eps * scale)`; ≤ 1 passes. These fixture measurements use row-specific scales and tolerances, not a uniform relative-error guarantee.

| Report item/file | f64 | f32 |
|---|---|---|
| linear/points | 0.01293 | 0.007235 |
| linear/integrals | 0.01643 | 0.002930 |
| hermite/points | 0.07257 | 0.06129 |
| hermite/integrals | 0.01196 | 0.07129 |

## Pitfalls

Use consistent units; the API does not convert them. An integral of distance over time is m·s, not distance. At an interior knot, derivatives use the piece on its right. Reversing limits reverses the integral sign. Finite inputs can still overflow in `f32`; prefer `f64` for steep data.

## Related

[Linear](../../spec/linear.yaml) and [Hermite](../../spec/piecewise_cubic.yaml) specs; [input and tolerance rules](../../PLAN.md). [Fit cubic splines with end conditions](fit-cubic-splines-with-end-conditions.md); [Interpolate monotone data with PCHIP](interpolate-monotone-data-with-pchip.md).
