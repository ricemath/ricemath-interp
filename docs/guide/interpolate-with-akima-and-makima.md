# Interpolate with Akima and makima

Use Akima (1970) or Moler’s modified Akima (makima, 2019) interpolation to compute local cubic values in V from slopes in V/U. Use `akima_slopes` or `makima_slopes`, then `PiecewiseCubic`. Makima adds weights that keep flat runs flat; use PCHIP when monotonicity is required.

## Compute distance from time

Run this body in a function returning `Result<(), ricemath_interp::Error>`.

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic, akima_slopes, makima_slopes};
let time_s = [0.0_f64, 1.0, 2.0];
let distance_m = [-1.0, 2.0, 5.0];
let (mut akima, mut makima) = ([0.0; 3], [0.0; 3]); // m/s
akima_slopes(&time_s, &distance_m, &mut akima)?;
makima_slopes(&time_s, &distance_m, &mut makima)?;
for (name, slopes) in [("Akima", &akima), ("makima", &makima)] {
    let curve = PiecewiseCubic::new(&time_s, &distance_m, slopes, Extrapolate::Error)?;
    let distance = curve.value(0.5)?;
    println!("{name} distance at 0.5 s: {distance} m");
    assert_eq!(distance, 0.5);
}
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | U (s here) | n ≥ 2, finite, strictly increasing | `TooFewPoints`, `NotFinite`, `NotIncreasing` |
| `y` | V (m here) | Exactly n finite entries | `LengthMismatch`, `NotFinite` |
| `d` | V/U (m/s) | Exactly n entries; written by function; no work slice | `LengthMismatch` |
| Evaluation `t` | U | Finite; inside grid with `Error` | `InvalidInput`, `OutsideGrid` |

## Handle errors

Fix the grid or slice length reported by the error; propagate failures with `?`. Nonfinite computed slopes or evaluated results return `OutOfRange`; rescale or use `f64`. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json): route O ratio = `abs(result - oracle) / (k * eps * scale)`; ≤ 1 passes. These fixture measurements use row-specific scales and tolerances, not a uniform relative-error guarantee. Maximum across slopes, points and integrals: `akima` f64 **0.1163**, f32 **0.09833**; `makima` f64 **0.08617**, f32 **0.1210**.

## Pitfalls

These methods are C1; they do not provide PCHIP’s monotonicity guarantee. Both accept two knots and then give a line. Zero total weight uses the average of adjacent secants. Keep slopes in V/U. Finite inputs can still overflow in `f32`; prefer `f64` for steep data.

## Related

[Akima](../../spec/akima_slopes.yaml) and [makima](../../spec/makima_slopes.yaml) specs; [input and tolerance rules](../../PLAN.md). [Interpolate values, derivatives and integrals in one dimension](interpolate-values-derivatives-and-integrals.md); [Fit cubic splines with end conditions](fit-cubic-splines-with-end-conditions.md).
