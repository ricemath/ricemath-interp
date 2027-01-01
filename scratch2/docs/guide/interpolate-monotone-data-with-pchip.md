# Interpolate monotone data with PCHIP

Use monotone piecewise cubic Hermite interpolation (PCHIP) to interpolate values in V without overshoot inside the grid. `pchip_slopes` uses Fritsch–Carlson monotonicity rules and the Fritsch–Butland weighted harmonic mean. Pass the resulting slopes in V/U to `PiecewiseCubic`.

## Compute distance from time

Run this body in a function returning `Result<(), ricemath_interp::Error>`.

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic, pchip_slopes};
let time_s = [0.0_f64, 1.0, 2.0, 3.0];
let distance_m = [0.0, 1.0, 1.0, 2.0];
let mut slopes = [0.0; 4]; // m/s
pchip_slopes(&time_s, &distance_m, &mut slopes)?;
let curve = PiecewiseCubic::new(&time_s, &distance_m, &slopes, Extrapolate::Error)?;
let distance = curve.value(1.5)?;
println!("distance at 1.5 s: {distance} m");
assert_eq!(distance, 1.0);
assert_eq!([slopes[1], slopes[2]], [0.0, 0.0]);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | U (s here) | n ≥ 2, finite, strictly increasing | `TooFewPoints`, `NotFinite`, `NotIncreasing` |
| `y` | V (m here) | Exactly n finite entries; monotone for a monotone curve | `LengthMismatch`, `NotFinite`; nonmonotone data accepted |
| `d` | V/U (m/s) | Exactly n entries; written by function | `LengthMismatch` |
| Evaluation `t` | U | Finite; inside grid with `Error` | `InvalidInput`, `OutsideGrid` |

## Handle errors

Fix the grid or slice length reported by the error; propagate failures with `?`. Nonfinite computed slopes or evaluated results return `OutOfRange`; rescale or use `f64`. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json): route O ratio = `abs(result - oracle) / (k * eps * scale)`; ≤ 1 passes. These fixture measurements use row-specific scales and tolerances, not a uniform relative-error guarantee. For `pchip`, maximum across slopes, points and integrals: f64 **0.1167**, f32 **0.1142**.

## Pitfalls

Slopes are not interpolated values. No work slice is needed; two knots give a line. Flat intervals stay flat; an interior slope is zero when adjacent secants change sign or either is zero. PCHIP is C1, not generally C2. Extrapolation has no monotonicity guarantee here. In `f32`, values near 1e36 on steps of 1e-5 can overflow; use `f64`.

## Related

[PCHIP](../../spec/pchip_slopes.yaml) specs; [input and tolerance rules](../../PLAN.md). [Interpolate values, derivatives and integrals in one dimension](interpolate-values-derivatives-and-integrals.md); [Fit cubic splines with end conditions](fit-cubic-splines-with-end-conditions.md).
