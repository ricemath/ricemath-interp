# ricemath-interp

Interpolation in Rust for `f32` and `f64`: linear, cubic splines (not-a-knot, natural, clamped, second
derivative given, periodic), PCHIP (monotone), Akima and makima on a strictly increasing grid, with the value,
the first and second derivative and the definite integral; bilinear and bicubic on a rectilinear 2-D grid.
`no_std`, no allocation (the caller gives every slice), no unsafe code, results bit-identical on every platform.

## Status: started, nothing published

The repository is seeded: the shared API (`Float`, `Error`, the grid checks, the interval search,
`Extrapolate`), `PiecewiseCubic`, `Linear`, the fixtures of every planned item and the gate. The SkyBuild
factory writes the other items row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

```rust
use ricemath_interp::{Error, Extrapolate, Linear, PiecewiseCubic};

fn main() -> Result<(), Error> {
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 8.0];
    let line = Linear::new(&x, &y, Extrapolate::Error)?;
    assert_eq!(line.value(1.5)?, 4.5);

    // A cubic method computes the slopes at the knots; PiecewiseCubic evaluates the curve.
    let d = [0.0, 3.0, 12.0]; // the slopes of t^3
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    assert_eq!(c.value(1.5)?, 3.375);
    assert_eq!(c.integral(0.0, 2.0)?, 4.0);
    Ok(())
}
```

Every item is checked against its defining equations in exact rational arithmetic, against a second
calculation at 60 digits (mpmath) that uses other equations, against scipy in double precision as a coarse
check, and by properties (the scale rule, the data are interpolated, a cubic is reproduced, monotone data stay
monotone, the periodic ends match).

## Items

The release row fills this table (item, source, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to check it.
