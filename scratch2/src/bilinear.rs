//! Bilinear interpolation and first partial derivatives on a rectilinear grid.

use crate::error::{check_point, finite};
use crate::grid::get;
use crate::{Error, Extrapolate, Float, check_grid, check_values, find_interval};

/// Returns `[value, dz/dx, dz/dy]` at `p` without allocating.
///
/// Each axis must contain at least two finite, strictly increasing knots. `z` has
/// length `x.len() * y.len()`, with `z[i * y.len() + j]` at `(x[i], y[j])`.
/// Interior knots use the cell on their right; the last knot uses the last cell.
/// `Extrapolate::EndPiece` continues the boundary cell outside either axis.
///
/// In the selected cell, let `hx = x[i+1] - x[i]`, `hy = y[j+1] - y[j]`,
/// `sx = (p[0] - x[i])/hx`, and `sy = (p[1] - y[j])/hy`. Then
/// `a = z00 + sx*(z10-z00)`, `b = z01 + sx*(z11-z01)`, and
/// `value = a + sy*(b-a)`. With `gx0 = (z10-z00)/hx` and
/// `gx1 = (z11-z01)/hx`, the partials are `gx0 + sy*(gx1-gx0)` and `(b-a)/hy`.
///
/// # Usage
///
/// Use it for a fast, never-overshooting lookup in a table on a rectilinear grid. Use
/// [`bicubic`](crate::bicubic()) when you need a smooth surface and continuous
/// derivatives. `p = [x, y]` has the units of the axes; with `Extrapolate::Error` it
/// must lie inside both axes. Use `f64` unless the data is `f32`. Common mistakes: `z`
/// stored with y first, and `p` in the order `[y, x]`. The derivatives jump at cell edges.
///
/// # Errors
///
/// Checks `x`, then `y` for [`Error::TooFewPoints`], [`Error::NotFinite`], or
/// [`Error::NotIncreasing`]; then `z` for [`Error::LengthMismatch`] or
/// [`Error::NotFinite`]. Nonfinite coordinates give [`Error::InvalidInput`]
/// named `"p"`. Outside points give [`Error::OutsideGrid`] when extrapolation
/// is `Error`. Any nonfinite result gives [`Error::OutOfRange`] named `"value"`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); bilinear interpolation`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{Extrapolate, bilinear};
/// let x = [0.0_f64, 1.0];
/// let y = [0.0, 2.0];
/// let z = [2.0, 8.0, 1.0, 7.0]; // z = 2 - x + 3*y
/// assert_eq!(bilinear(&x, &y, &z, [0.5, 1.0], Extrapolate::Error),
///            Ok([4.5, -1.0, 3.0]));
/// ```
///
/// # How it fits
///
/// Use [`bicubic_slopes`](crate::bicubic_slopes) and [`bicubic`](crate::bicubic()) for a smooth
/// surface on the same grid. The one-dimensional form is [`Linear`](crate::Linear). The method is
/// [bilinear interpolation](https://en.wikipedia.org/wiki/Bilinear_interpolation).
///
/// # See also
///
/// - [`bicubic`](crate::bicubic()): smooth surface on the same grid.
/// - [`Linear`](crate::Linear): the 1-D form.
///
/// # References
///
/// - Method: `docs/methods/bilinear.md#bilinear`.
pub fn bilinear<T: Float>(
    x: &[T],
    y: &[T],
    z: &[T],
    p: [T; 2],
    extrapolate: Extrapolate,
) -> Result<[T; 3], Error> {
    check_grid("x", x, 2)?;
    check_grid("y", y, 2)?;
    let ny = y.len();
    check_values("z", z, x.len() * ny)?;
    check_point("p", p[0])?;
    check_point("p", p[1])?;
    if extrapolate == Extrapolate::Error
        && (p[0] < *get(x, 0)?
            || p[0] > *get(x, x.len() - 1)?
            || p[1] < *get(y, 0)?
            || p[1] > *get(y, ny - 1)?)
    {
        return Err(Error::OutsideGrid);
    }
    let i = find_interval(x, p[0]);
    let j = find_interval(y, p[1]);
    let hx = *get(x, i + 1)? - *get(x, i)?;
    let hy = *get(y, j + 1)? - *get(y, j)?;
    let z00 = *get(z, i * ny + j)?;
    let z01 = *get(z, i * ny + j + 1)?;
    let z10 = *get(z, (i + 1) * ny + j)?;
    let z11 = *get(z, (i + 1) * ny + j + 1)?;
    let sx = (p[0] - *get(x, i)?) / hx;
    let sy = (p[1] - *get(y, j)?) / hy;
    let a = z00 + sx * (z10 - z00);
    let b = z01 + sx * (z11 - z01);
    let value = a + sy * (b - a);
    let gx_lo = (z10 - z00) / hx;
    let gx_hi = (z11 - z01) / hx;
    let dx = gx_lo + sy * (gx_hi - gx_lo);
    let dy = (b - a) / hy;
    Ok([
        finite("value", value)?,
        finite("value", dx)?,
        finite("value", dy)?,
    ])
}

#[rustfmt::skip]
#[path = "generated/bilinear.rs"]
mod forms;
pub use forms::*;
