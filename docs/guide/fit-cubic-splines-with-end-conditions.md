# Fit cubic splines with end conditions

Fit a C2 cubic spline with not-a-knot, natural, clamped or given second-derivative ends; knot slopes have units V/U. Use `cubic_spline_slopes`, then `PiecewiseCubic` to evaluate it. For periodic ends, use `periodic_spline_slopes` instead.

## Compute distance from time

Run this body in a function returning `Result<(), ricemath_interp::Error>`.

```rust
use ricemath_interp::{EndCondition, Extrapolate, PiecewiseCubic, cubic_spline_slopes};
let time_s = [0.0_f64, 1.0, 2.0];
let distance_m = [0.0, 1.0, 8.0];
let end = EndCondition::Clamped {
    left: 0.0,
    right: 12.0,
}; // m/s
let (mut work, mut slopes) = ([0.0; 3], [0.0; 3]);
cubic_spline_slopes(&time_s, &distance_m, end, &mut work, &mut slopes)?;
let curve = PiecewiseCubic::new(&time_s, &distance_m, &slopes, Extrapolate::Error)?;
let distance = curve.value(1.5)?;
println!("distance at 1.5 s: {distance} m");
assert!((distance - 3.375).abs() < 1e-12);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x`, `y` | U, V (s, m here) | n ≥ 2; finite; x strictly increasing; y length n | `TooFewPoints`, `NotFinite`, `NotIncreasing`, `LengthMismatch` |
| `end` | V/U or V/U² | Finite supplied end derivatives | `InvalidInput` |
| `d`, `work` | V/U, scratch | d length n; work length ≥ n | `LengthMismatch`, `BufferTooShort` |
| Periodic `y`, `work` | V, scratch | n ≥ 3; y₀ == yₙ₋₁ exactly; work length ≥ 2n | `TooFewPoints`, `InvalidInput`, `BufferTooShort` |
| Evaluation `t` | U | Finite; inside grid with `Error` | `InvalidInput`, `OutsideGrid` |

## Handle errors

Correct the input or buffer named by the error; propagate failures with `?`. A nonfinite computed slope returns `OutOfRange`; rescale or use `f64`. Evaluation can also return `OutOfRange` for a nonfinite result. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json): route O ratio = `abs(result - oracle) / (k * eps * scale)`; ≤ 1 passes. These fixture measurements use row-specific scales and tolerances, not a uniform relative-error guarantee. Maximum across each method’s slopes, points and integrals entries:

| Report item | f64 | f32 |
|---|---|---|
| spline_not_a_knot | 0.1212 | 0.1171 |
| spline_natural | 0.1022 | 0.1215 |
| spline_clamped | 0.1086 | 0.08201 |
| spline_second | 0.1197 | 0.08712 |
| spline_periodic | 0.09316 | 0.1027 |

## Pitfalls

`Natural` means zero second derivatives. `Clamped` supplies first derivatives; `SecondDerivative` supplies second derivatives. Not-a-knot uses a line for two knots and a parabola for three. Cubic splines may overshoot monotone data. Periodic slopes require equal endpoint values and do not wrap evaluation queries. In `f32`, values near 1e36 on steps of 1e-5 can overflow; use `f64`.

## Related

[Spline](../../spec/cubic_spline_slopes.yaml) and [periodic](../../spec/periodic_spline_slopes.yaml) specs; [input and tolerance rules](../../PLAN.md). [Interpolate values, derivatives and integrals in one dimension](interpolate-values-derivatives-and-integrals.md); [Interpolate monotone data with PCHIP](interpolate-monotone-data-with-pchip.md).
