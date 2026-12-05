# Interpolate a rectilinear grid

Use bilinear or tensor-product bicubic interpolation to compute a value in Z and first partial derivatives in Z/X and Z/Y on a two-dimensional rectilinear grid. The bicubic method is a not-a-knot tensor spline, as cited to de Boor in the specs.

## Compute temperature and its spatial gradients

Run this body in a function returning `Result<(), ricemath_interp::Error>`.

```rust
use ricemath_interp::{Extrapolate, bicubic, bicubic_slopes, bilinear};
let x_m = [0.0_f64, 1.0];
let y_m = [0.0, 2.0];
let temperature_k = [2.0, 8.0, 1.0, 7.0]; // z = 2 - x + 3*y
let point_m = [0.5, 1.0];
let linear = bilinear(&x_m, &y_m, &temperature_k, point_m, Extrapolate::Error)?;
let (mut work, mut slopes) = ([0.0; 6], [0.0; 12]);
bicubic_slopes(&x_m, &y_m, &temperature_k, &mut work, &mut slopes)?;
let cubic = bicubic(
    &x_m,
    &y_m,
    &temperature_k,
    &slopes,
    point_m,
    Extrapolate::Error,
)?;
println!("bilinear [K, K/m, K/m]: {linear:?}; bicubic: {cubic:?}");
assert_eq!(linear, [4.5, -1.0, 3.0]);
assert_eq!(cubic, linear);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x`, `y` | X, Y (m here) | nx, ny ≥ 2; finite, strictly increasing; spacing may vary | `TooFewPoints`, `NotFinite`, `NotIncreasing` |
| `z` | Z (K here) | Exactly N = nx * ny finite entries; `z[i * ny + j]` at `(x[i], y[j])` | `LengthMismatch`, `NotFinite` |
| `p` | [X, Y] (m here) | Finite; inside both axes with `Error` | `InvalidInput`, `OutsideGrid` |
| Bicubic `slopes` | Z/X, Z/Y, Z/(XY) | Exactly 3N entries: consecutive `zx`, `zy`, `zxy` blocks; computed entries must be finite | `LengthMismatch`, `NotFinite`, `OutOfRange` |
| Bicubic `work` | Scratch space | At least 3 * max(nx, ny) entries | `BufferTooShort` |

Both methods support `f32` and `f64`. Use one float type throughout. The caller supplies every buffer; no allocation is needed. Compute bicubic slopes once for unchanged axes and values, then reuse them for each query.

## Handle errors

Propagate errors with `?`. Checks proceed through x, y, z, then supplied slopes or output length and workspace length. Nonfinite query coordinates give `InvalidInput`; nonfinite results give `OutOfRange`. A nonfinite computed bicubic slope gives `OutOfRange`. Rescale units or use `f64` if the chosen type overflows.

## Accuracy

[Validation report](../validation-report.json): route O ratio = `abs(result - oracle) / (k * eps * scale)`; ≤ 1 passes. These fixture measurements use row-specific scales and tolerances, not a uniform relative-error guarantee.

| Report item/file | f64 | f32 |
|---|---|---|
| bilinear/grid2d | 0.05282 | 0.06400 |
| bicubic/grid2d | 0.1254 | 0.1162 |

## Pitfalls

Store y entries consecutively within each x row, and pass points as `[x, y]`. Recompute bicubic slopes after changing the axes or values. Bilinear derivatives can jump at cell boundaries. Bicubic uses a not-a-knot tensor spline, not Catmull–Rom or a monotone surface method. `Extrapolate::EndPiece` extends the boundary cell polynomial outside either axis. The API does not convert units.

## Related

[Bilinear](../../spec/bilinear.yaml), [bicubic slopes](../../spec/bicubic_slopes.yaml) and [bicubic evaluation](../../spec/bicubic.yaml) specs; [input and tolerance rules](../../PLAN.md). [Fit cubic splines with end conditions](fit-cubic-splines-with-end-conditions.md); [all guides](index.md).
