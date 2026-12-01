# ricemath-interp

Interpolation in Rust for `f32` and `f64`: linear, cubic splines (not-a-knot, natural, clamped, second
derivative given, periodic), PCHIP (monotone), Akima and makima on a strictly increasing grid, with the value,
the first and second derivative and the definite integral; bilinear and bicubic on a rectilinear 2-D grid.
`no_std`, no allocation (the caller gives every slice), no unsafe code, results bit-identical on every platform.

## Status: release 0.1 ready for the owner

All release 0.1 rows are done. Nothing is on crates.io yet; `publish = false` remains
in place. The owner resolves the release decisions and performs the first publish using
[the release checklist](docs/release-checklist-0.1.md).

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

Here n is the number of 1-D knots, m the number of batch points, nx and ny the axis
lengths, and N = nx * ny. Equal names in a row mean equal slice lengths.

The ratios below are the largest route O `max_ratio` for each type across the item's
fixture rows in [the validation report](docs/validation-report.json):
`abs(result - oracle) / (k * eps * scale)`. A ratio at most 1 passes.
`Linear` includes points and integrals; `PiecewiseCubic` uses the Hermite rows.
The spline entry combines its four end conditions; slope methods include their points
and integrals. Both bicubic entries share the grid2d measurements of the complete
slope-and-evaluation pipeline, not separate slope measurements. A dash means no separate
fixture item is reported, including batch evaluation (checked against scalar evaluation).

| Item | Module | Kind | Required slice lengths | f64 max_ratio | f32 max_ratio |
|---|---|---|---|---|---|
| `Linear` | `linear` | type | `x`, `y`: n >= 2 | 1.643e-02 | 7.235e-03 |
| `PiecewiseCubic` | `cubic` | type | `x`, `y`, `d`: n >= 2 | 7.257e-02 | 7.129e-02 |
| `EndCondition` | `spline` | type | None | — | — |
| `Extrapolate` | `grid` | type | None | — | — |
| `check_grid` | `grid` | function | `x`: at least `min_points` | — | — |
| `check_values` | `grid` | function | `v`: exactly `len` | — | — |
| `find_interval` | `grid` | function | `x`: n >= 2 for a valid grid; shorter returns 0 | — | — |
| `cubic_spline_slopes` | `spline` | function | `x`, `y`, `d`: n >= 2; `work`: >= n | 1.212e-01 | 1.215e-01 |
| `periodic_spline_slopes` | `periodic` | function | `x`, `y`, `d`: n >= 3; `work`: >= 2n | 9.316e-02 | 1.027e-01 |
| `pchip_slopes` | `pchip` | function | `x`, `y`, `d`: n >= 2 | 1.167e-01 | 1.142e-01 |
| `akima_slopes` | `akima` | function | `x`, `y`, `d`: n >= 2 | 1.163e-01 | 9.833e-02 |
| `makima_slopes` | `akima` | function | `x`, `y`, `d`: n >= 2 | 8.617e-02 | 1.210e-01 |
| `cubic_values_sorted` | `batch` | function | `t`, `out`: m >= 0; curve borrows n >= 2 knots | — | — |
| `linear_values_sorted` | `batch` | function | `t`, `out`: m >= 0; line borrows n >= 2 knots | — | — |
| `bilinear` | `bilinear` | function | `x`: nx >= 2; `y`: ny >= 2; `z`: N | 5.282e-02 | 6.400e-02 |
| `bicubic_slopes` | `bicubic` | function | `x`: nx >= 2; `y`: ny >= 2; `z`: N; `slopes`: 3N; `work`: >= 3 max(nx, ny) | 1.254e-01 | 1.162e-01 |
| `bicubic` | `bicubic` | function | `x`: nx >= 2; `y`: ny >= 2; `z`: N; `slopes`: 3N | 1.254e-01 | 1.162e-01 |

## C library

The C library `capi/` gives every function to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to check it.
