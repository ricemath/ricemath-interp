//! Allocation-free not-a-knot tensor cubic splines on rectilinear grids.

use crate::cubic::hermite_local;
use crate::error::{all_finite, check_point};
use crate::grid::{get, get_mut};
use crate::spline::{EndCondition, cubic_spline_slopes};
use crate::{Error, Extrapolate, Float, check_grid, check_values, find_interval};

/// Computes the slopes at each grid point (`zx`, `zy` and the cross slope `zxy`) that a smooth
/// surface needs, from a tensor cubic spline.
///
/// Values use `z[i * ny + j]`. For `N = x.len() * y.len()`, `z` needs `N`
/// entries and `slopes` exactly `3*N`: first `zx`, then `zy`, then `zxy`.
/// `zx` is the not-a-knot spline slope along x, `zy` along y, and `zxy`
/// along y of `zx`. Two knots give a line, three give a parabola.
/// `work` needs at least `3 * max(x.len(), y.len())` entries.
///
/// # Usage
///
/// Call it once per grid, then call [`bicubic()`](crate::bicubic()) for each point with the same `slopes`.
/// For a rougher but cheaper surface use [`bilinear`](crate::bilinear()). `x` and `y` are
/// strictly increasing with at least 2 knots each; `z[i * ny + j]` is at `(x[i], y[j])`.
/// Use `f64` unless the data is `f32`. Common mistakes: `z` stored with y first, a
/// `slopes` buffer not of length `3 * nx * ny`, a `work` buffer that is too short.
///
/// # Errors
///
/// Checks x then y (at least two finite, increasing knots), finite z with
/// matching length, output length, then workspace length. These give
/// `TooFewPoints`, `NotFinite`, `NotIncreasing`, `LengthMismatch`, or
/// `BufferTooShort`. A spline failure or nonfinite derivative gives
/// `OutOfRange` with name `slopes`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `de Boor, C., A Practical Guide to Splines (tensor product splines)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bicubic_slopes;
/// let mut slopes = [0.0; 12];
/// bicubic_slopes(&[0.0, 1.0], &[0.0, 1.0], &[0.0, 2.0, 1.0, 3.0],
///                &mut [0.0; 6], &mut slopes)?;
/// assert_eq!(&slopes[..4], &[1.0; 4]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # How it fits
///
/// Call it once for a grid, then call [`bicubic()`](crate::bicubic()) for each point with the same
/// `slopes`. It calls [`cubic_spline_slopes`] on each row and column. The method is [bicubic
/// interpolation](https://en.wikipedia.org/wiki/Bicubic_interpolation).
///
/// # See also
///
/// - [`bicubic()`](crate::bicubic()): evaluates the surface with these slopes.
/// - [`cubic_spline_slopes`]: the 1-D slopes used on each line.
///
/// # References
///
/// - Method: `docs/methods/bicubic.md#bicubic_slopes`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bicubic_slopes<T: Float>(
    x: &[T],
    y: &[T],
    z: &[T],
    work: &mut [T],
    slopes: &mut [T],
) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    check_grid("y", y, 2)?;
    let (nx, ny) = (x.len(), y.len());
    let n = nx * ny;
    check_values("z", z, n)?;
    if slopes.len() != 3 * n {
        return Err(Error::LengthMismatch {
            name: "slopes",
            expected: 3 * n,
            got: slopes.len(),
        });
    }
    let m = nx.max(ny);
    if work.len() < 3 * m {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: 3 * m,
            got: work.len(),
        });
    }
    let (zx, rest) = slopes.split_at_mut(n);
    let (zy, zxy) = rest.split_at_mut(n);
    let (line, rest) = work.split_at_mut(m);
    let (scratch, d) = rest.split_at_mut(m);
    let range = |_| Error::OutOfRange { name: "slopes" };
    for j in 0..ny {
        for i in 0..nx {
            *get_mut(line, i)? = *get(z, i * ny + j)?;
        }
        cubic_spline_slopes(
            x,
            get(line, ..nx)?,
            EndCondition::NotAKnot,
            scratch,
            get_mut(d, ..nx)?,
        )
        .map_err(range)?;
        for i in 0..nx {
            *get_mut(zx, i * ny + j)? = *get(d, i)?;
        }
    }
    for i in 0..nx {
        let row = i * ny..(i + 1) * ny;
        cubic_spline_slopes(
            y,
            get(z, row.clone())?,
            EndCondition::NotAKnot,
            scratch,
            get_mut(zy, row.clone())?,
        )
        .map_err(range)?;
        cubic_spline_slopes(
            y,
            get(zx, row.clone())?,
            EndCondition::NotAKnot,
            scratch,
            get_mut(zxy, row)?,
        )
        .map_err(range)?;
    }
    all_finite("slopes", slopes)
}

/// Evaluates `[value, dz/dx, dz/dy]` of a bicubic Hermite patch at `p`.
///
/// `z[i * ny + j]` contains the node values; `z` needs `N = nx*ny` entries.
/// `slopes` needs `3*N` finite entries, in the `zx`, `zy`, `zxy` blocks
/// produced by [`bicubic_slopes`]. Hermite cubics along x on both y edges
/// give values and y slopes; Hermite interpolation along y combines them.
/// The x derivatives of those edges give `dz/dx` in the same way. The surface is the tensor
/// product spline; it differs from scipy `RegularGridInterpolator(method='cubic')` (PLAN.md I10).
///
/// # Usage
///
/// Use it for a smooth surface on a rectilinear grid; compute `slopes` first with
/// [`bicubic_slopes`]. Use [`bilinear`](crate::bilinear()) for a cheaper, continuous but
/// not smooth surface. `p = [x, y]` has the units of the axes; with [`Extrapolate::Error`]
/// it must lie inside both axes. Use `f64` unless the data is `f32`. Common mistakes: `p`
/// in the order `[y, x]`, and slopes computed for a different `z`.
///
/// # Errors
///
/// Checks x, y, z, then slopes (`TooFewPoints`, `NotIncreasing`, `NotFinite`,
/// `LengthMismatch`). Nonfinite coordinates give `InvalidInput` named `p`;
/// outside points give `OutsideGrid` with [`Extrapolate::Error`]. Any
/// nonfinite result gives `OutOfRange` named `value`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `de Boor, C., A Practical Guide to Splines (tensor product splines)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{Extrapolate, bicubic, bicubic_slopes};
/// let axis = [0.0, 1.0];
/// let z = [0.0, 2.0, 1.0, 3.0];
/// let mut d = [0.0; 12];
/// bicubic_slopes(&axis, &axis, &z, &mut [0.0; 6], &mut d)?;
/// assert_eq!(bicubic(&axis, &axis, &z, &d, [0.5, 0.5], Extrapolate::Error)?,
///            [1.5, 1.0, 2.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # How it fits
///
/// Call [`bicubic_slopes`] first and pass its output as `slopes`. Use
/// [`bilinear`](crate::bilinear()) when a surface with creases is good enough. The method is
/// [bicubic interpolation](https://en.wikipedia.org/wiki/Bicubic_interpolation).
///
/// # See also
///
/// - [`bicubic_slopes`]: makes the `slopes` argument.
/// - [`bilinear`](crate::bilinear()): the same grid, linear in each cell.
///
/// # References
///
/// - Method: `docs/methods/bicubic.md#bicubic`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bicubic<T: Float>(
    x: &[T],
    y: &[T],
    z: &[T],
    slopes: &[T],
    p: [T; 2],
    extrapolate: Extrapolate,
) -> Result<[T; 3], Error> {
    check_grid("x", x, 2)?;
    check_grid("y", y, 2)?;
    let n = x.len() * y.len();
    check_values("z", z, n)?;
    check_values("slopes", slopes, 3 * n)?;
    check_point("p", p[0])?;
    check_point("p", p[1])?;
    if extrapolate == Extrapolate::Error
        && (p[0] < *get(x, 0)?
            || p[0] > *get(x, x.len() - 1)?
            || p[1] < *get(y, 0)?
            || p[1] > *get(y, y.len() - 1)?)
    {
        return Err(Error::OutsideGrid);
    }
    let i = find_interval(x, p[0]);
    let j = find_interval(y, p[1]);
    let mut edge = [[T::ZERO; 4]; 2];
    for (k, e) in edge.iter_mut().enumerate() {
        let a = i * y.len() + j + k;
        let b = (i + 1) * y.len() + j + k;
        let [f, fx, _] = hermite_local(
            [*get(x, i)?, *get(x, i + 1)?],
            [*get(z, a)?, *get(z, b)?],
            [*get(slopes, a)?, *get(slopes, b)?],
            p[0],
        );
        let [g, gx, _] = hermite_local(
            [*get(x, i)?, *get(x, i + 1)?],
            [*get(slopes, n + a)?, *get(slopes, n + b)?],
            [*get(slopes, 2 * n + a)?, *get(slopes, 2 * n + b)?],
            p[0],
        );
        *e = [f, fx, g, gx];
    }
    let ys = [*get(y, j)?, *get(y, j + 1)?];
    let [v, vy, _] = hermite_local(ys, [edge[0][0], edge[1][0]], [edge[0][2], edge[1][2]], p[1]);
    let [vx, _, _] = hermite_local(ys, [edge[0][1], edge[1][1]], [edge[0][3], edge[1][3]], p[1]);
    let result = [v, vx, vy];
    all_finite("value", &result)?;
    Ok(result)
}
