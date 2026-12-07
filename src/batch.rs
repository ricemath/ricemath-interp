//! Evaluation at sorted points with one forward walk over the pieces, without allocation.

use crate::cubic::hermite_local;
use crate::error::{check_point, finite};
use crate::grid::{get, get_mut};
use crate::{Error, Extrapolate, Float, Linear, PiecewiseCubic};

/// Writes a piecewise cubic's values at nondecreasing points `t` into `out`.
///
/// `out.len()` must equal `t.len()`; empty slices and repeated points are allowed.
/// On piece `i`, set `h = x[i+1] - x[i]`, `u = t - x[i]`,
/// `delta = (y[i+1] - y[i])/h`, `c2 = (3 delta - 2 d[i] - d[i+1])/h`,
/// `c3 = (d[i] + d[i+1] - 2 delta)/(h h)`. The value is
/// `y[i] + u (d[i] + u (c2 + u c3))`, with the bits of scalar evaluation.
/// The piece index advances at each interior knot. Cost is `O(n + t.len())`
/// for `n` knots, with constant additional storage.///
/// # Usage
///
/// Use it to evaluate many points that are already sorted: one walk costs `O(n + m)`
/// instead of a search per point. For one point use [`PiecewiseCubic::value`]. `t` has the units of the knots
/// and is nondecreasing; `out` has the length of `t`. Use `f64` unless the data is `f32`.
/// A common mistake is an unsorted `t` (an error) or an `out` of the wrong length.
///
/// # Errors
///
/// Checks output length first ([`Error::LengthMismatch`], name `"out"`), then
/// each point: finite and nondecreasing ([`Error::InvalidInput`], name `"t"`),
/// inside the grid with [`Extrapolate::Error`] ([`Error::OutsideGrid`]), and
/// a finite result ([`Error::OutOfRange`], name `"value"`). Only outputs before
/// the first failing point are written.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
///
/// - source: `no formula: the evaluation of PiecewiseCubic`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{Extrapolate, PiecewiseCubic, cubic_values_sorted};
/// let c = PiecewiseCubic::new(&[0.0_f64, 1.0], &[0.0, 1.0], &[1.0, 1.0],
///                             Extrapolate::Error)?;
/// let mut out = [0.0; 3];
/// cubic_values_sorted(&c, &[0.0, 0.5, 1.0], &mut out)?;
/// assert_eq!(out, [0.0, 0.5, 1.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`PiecewiseCubic::value`]: one point.
/// - [`linear_values_sorted`]: the broken-line form.
pub fn cubic_values_sorted<T: Float>(
    c: &PiecewiseCubic<'_, T>,
    t: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    let (x, y, d) = (c.knots(), c.values(), c.slopes());
    walk(x, c.extrapolate(), t, out, |i, point| {
        Ok(hermite_local(
            [*get(x, i)?, *get(x, i + 1)?],
            [*get(y, i)?, *get(y, i + 1)?],
            [*get(d, i)?, *get(d, i + 1)?],
            point,
        )[0])
    })
}

/// Writes a broken line's values at nondecreasing points `t` into `out`.
///
/// `out.len()` must equal `t.len()`; empty slices and repeated points are allowed.
/// On piece `i`, computes `s = (t - x[i])/(x[i+1] - x[i])`, then
/// `y[i] + s * (y[i+1] - y[i])`, with the bits of scalar evaluation.
/// A single forward walk takes `O(n + t.len())` time for `n` knots and
/// constant additional storage.///
/// # Usage
///
/// Use it to evaluate many points that are already sorted: one walk costs `O(n + m)`
/// instead of a search per point. For one point use [`Linear::value`]. `t` has the units of the knots
/// and is nondecreasing; `out` has the length of `t`. Use `f64` unless the data is `f32`.
/// A common mistake is an unsorted `t` (an error) or an `out` of the wrong length.
///
/// # Errors
///
/// Checks output length first ([`Error::LengthMismatch`], name `"out"`), then
/// each point: finite and nondecreasing ([`Error::InvalidInput`], name `"t"`),
/// inside the grid with [`Extrapolate::Error`] ([`Error::OutsideGrid`]), and
/// a finite result ([`Error::OutOfRange`], name `"value"`). Only outputs before
/// the first failing point are written.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
///
/// - source: `no formula: the evaluation of Linear`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{Extrapolate, Linear, linear_values_sorted};
/// let line = Linear::new(&[0.0_f32, 1.0], &[1.0, 3.0], Extrapolate::EndPiece)?;
/// let mut out = [0.0; 3];
/// linear_values_sorted(&line, &[-1.0, 0.5, 2.0], &mut out)?;
/// assert_eq!(out, [-1.0, 2.0, 5.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`Linear::value`]: one point.
/// - [`cubic_values_sorted`]: the piecewise cubic form.
pub fn linear_values_sorted<T: Float>(
    line: &Linear<'_, T>,
    t: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    let (x, y) = (line.knots(), line.values());
    walk(x, line.extrapolate(), t, out, |i, point| {
        let h = *get(x, i + 1)? - *get(x, i)?;
        let dy = *get(y, i + 1)? - *get(y, i)?;
        let s = (point - *get(x, i)?) / h;
        Ok(*get(y, i)? + s * dy)
    })
}

fn walk<T: Float>(
    x: &[T],
    ext: Extrapolate,
    t: &[T],
    out: &mut [T],
    value: impl Fn(usize, T) -> Result<T, Error>,
) -> Result<(), Error> {
    if out.len() != t.len() {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: t.len(),
            got: out.len(),
        });
    }
    let mut i = 0;
    for (j, &point) in t.iter().enumerate() {
        check_point("t", point)?;
        if j > 0 && point < *get(t, j - 1)? {
            return Err(Error::InvalidInput {
                name: "t",
                reason: "must be nondecreasing",
            });
        }
        if ext == Extrapolate::Error && (point < *get(x, 0)? || point > *get(x, x.len() - 1)?) {
            return Err(Error::OutsideGrid);
        }
        while i < x.len() - 2 && point >= *get(x, i + 1)? {
            i += 1;
        }
        *get_mut(out, j)? = finite("value", value(i, point)?)?;
    }
    Ok(())
}
