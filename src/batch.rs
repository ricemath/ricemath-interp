//! Evaluation at sorted points with one forward walk over the pieces, without allocation.

use crate::cubic::hermite_local;
use crate::error::{check_point, finite};
use crate::grid::{get, get_mut};
use crate::simd::{self, Lanes};
use crate::{Error, Extrapolate, Float, Linear, PiecewiseCubic};

/// Writes a piecewise cubic's values at nondecreasing points `t` into `out`.
///
/// `out.len()` must equal `t.len()`; empty slices and repeated points are allowed.
/// On piece `i`, set `h = x[i+1] - x[i]`, `u = t - x[i]`,
/// `delta = (y[i+1] - y[i])/h`, `c2 = (3 delta - 2 d[i] - d[i+1])/h`,
/// `c3 = (d[i] + d[i+1] - 2 delta)/(h h)`. The value is
/// `y[i] + u (d[i] + u (c2 + u c3))`, with the bits of scalar evaluation.
/// The piece index advances at each interior knot. Cost is `O(n + t.len())`
/// for `n` knots, with constant additional storage.
///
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
/// # How it fits
///
/// Build the curve with [`PiecewiseCubic::new`] first. Use [`linear_values_sorted`] for a broken
/// line and [`PiecewiseCubic::value`] for one point. The values are those of
/// [cubic Hermite interpolation](https://en.wikipedia.org/wiki/Cubic_Hermite_spline).
///
/// # See also
///
/// - [`PiecewiseCubic::value`]: one point.
/// - [`linear_values_sorted`]: the broken-line form.
///
/// # References
///
/// - Same method as `PiecewiseCubic::value`.
pub fn cubic_values_sorted<T: Float>(
    c: &PiecewiseCubic<'_, T>,
    t: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    let (x, y, d) = (c.knots(), c.values(), c.slopes());
    let wide = |idx: &[usize], pts: &[T]| {
        let mut l = Lanes::default();
        for (k, (&i, &p)) in idx.iter().zip(pts).enumerate() {
            let (x0, x1, y0, y1) = (*get(x, i)?, *get(x, i + 1)?, *get(y, i)?, *get(y, i + 1)?);
            let (d0, d1) = (*get(d, i)?, *get(d, i + 1)?);
            let w = [x0, x1, y0, y1, d0, d1, p].map(Float::to_f64);
            l.set(k, w)?;
        }
        Ok(lanes_out(true, T::MANTISSA_DIGITS == 24, &l, idx.len()))
    };
    walk(x, c.extrapolate(), t, out, wide, |i, point| {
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
/// # How it fits
///
/// Build the line with [`Linear::new`] first. Use [`cubic_values_sorted`] for a smooth curve and
/// [`Linear::value`] for one point. The values are those of [linear
/// interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
///
/// # See also
///
/// - [`Linear::value`]: one point.
/// - [`cubic_values_sorted`]: the piecewise cubic form.
///
/// # References
///
/// - Same method as `Linear::value`.
pub fn linear_values_sorted<T: Float>(
    line: &Linear<'_, T>,
    t: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    let (x, y) = (line.knots(), line.values());
    let wide = |idx: &[usize], pts: &[T]| {
        let mut l = Lanes::default();
        for (k, (&i, &p)) in idx.iter().zip(pts).enumerate() {
            let (x0, x1, y0, y1) = (*get(x, i)?, *get(x, i + 1)?, *get(y, i)?, *get(y, i + 1)?);
            l.set(k, [x0, x1, y0, y1, T::ZERO, T::ZERO, p].map(Float::to_f64))?;
        }
        Ok(lanes_out(false, T::MANTISSA_DIGITS == 24, &l, idx.len()))
    };
    walk(x, line.extrapolate(), t, out, wide, |i, point| {
        let h = *get(x, i + 1)? - *get(x, i)?;
        let dy = *get(y, i + 1)? - *get(y, i)?;
        let s = (point - *get(x, i)?) / h;
        Ok(*get(y, i)? + s * dy)
    })
}

/// Results of one vector chunk: `None` for a lane that the scalar code computes.
type Chunk<T> = Result<Option<[Option<T>; 8]>, Error>;

fn lanes_out<T: Float>(cubic: bool, single: bool, l: &Lanes, n: usize) -> Option<[Option<T>; 8]> {
    let (r, mask) = simd::run(cubic, single, l)?;
    let mut res = [None; 8];
    for (k, (slot, v)) in res.iter_mut().zip(r).enumerate().take(n) {
        if (mask >> k) & 1 == 0 {
            *slot = Some(T::from_f64(v));
        }
    }
    Some(res)
}

fn flush<T: Float>(
    out: &mut [T],
    start: usize,
    (idx, pts): (&[usize], &[T]),
    fast: Option<[Option<T>; 8]>,
    value: &impl Fn(usize, T) -> Result<T, Error>,
) -> Result<(), Error> {
    for (k, (&i, &p)) in idx.iter().zip(pts).enumerate() {
        let v = match fast.and_then(|f| f.get(k).copied().flatten()) {
            Some(v) => v,
            None => value(i, p)?,
        };
        *get_mut(out, start + k)? = finite("value", v)?;
    }
    Ok(())
}

fn walk<T: Float>(
    x: &[T],
    ext: Extrapolate,
    t: &[T],
    out: &mut [T],
    wide: impl Fn(&[usize], &[T]) -> Chunk<T>,
    value: impl Fn(usize, T) -> Result<T, Error>,
) -> Result<(), Error> {
    if out.len() != t.len() {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: t.len(),
            got: out.len(),
        });
    }
    let lanes = simd::width(T::MANTISSA_DIGITS == 24);
    let (mut i, mut start, mut n) = (0, 0, 0);
    let (mut pi, mut pt) = ([0_usize; 8], [T::ZERO; 8]);
    for (j, &point) in t.iter().enumerate() {
        let step = (|| {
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
            Ok(())
        })();
        if let Err(e) = step {
            // Outputs before the failing point are written first, as in the scalar walk.
            flush(
                out,
                start,
                (pi.get(..n).unwrap_or(&[]), pt.get(..n).unwrap_or(&[])),
                None,
                &value,
            )?;
            return Err(e);
        }
        while i < x.len() - 2 && point >= *get(x, i + 1)? {
            i += 1;
        }
        *get_mut(&mut pi, n)? = i;
        *get_mut(&mut pt, n)? = point;
        n += 1;
        if n == lanes.max(1) {
            let (si, st) = (pi.get(..n).unwrap_or(&[]), pt.get(..n).unwrap_or(&[]));
            let fast = if n == lanes { wide(si, st)? } else { None };
            flush(out, start, (si, st), fast, &value)?;
            start += n;
            n = 0;
        }
    }
    flush(
        out,
        start,
        (pi.get(..n).unwrap_or(&[]), pt.get(..n).unwrap_or(&[])),
        None,
        &value,
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
