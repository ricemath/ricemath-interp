//! Periodic C2 cubic spline slopes from a cyclic tridiagonal system.

use crate::error::all_finite;
use crate::grid::{check_grid, check_values};
use crate::grid::{get, get_mut};
use crate::{Error, Float};

/// Computes the slopes of a smooth cubic spline for data that repeat (one full cycle), without
/// allocation.
///
/// With `h_i = x[i+1] - x[i]` and secants `s_i`, each cyclic row is
/// `h_i d_(i-1) + 2 (h_left + h_i) d_i + h_left d_(i+1)`
/// `= 3 (h_i s_left + h_left s_i)`. The last slope equals the first exactly.
/// Two unknowns use Cramer's rule; larger systems use Sherman–Morrison with
/// `gamma = -b_0` and a shared Thomas sweep for two right sides.
///
/// `x` has length `n >= 3`, `y` and `d` have length `n`, and `work` needs at
/// least `2 * n` elements. The work contents are overwritten. The resulting
/// slopes can be passed to [`crate::PiecewiseCubic`]; extrapolation continues
/// the end piece when requested, rather than repeating the period. This outside rule differs
/// from scipy, which continues a periodic spline periodically by default (PLAN.md I5).
///
/// # Usage
///
/// Use it for one cycle of a repeating signal; for other data use
/// [`cubic_spline_slopes`](crate::cubic_spline_slopes).
/// `x` (at least 3, finite, strictly increasing; the period is `x_(n-1) - x_0`) and `y`
/// (finite, `y[0] == y[n-1]` exactly) may have any units; `d` is in `y` per `x` unit.
/// In `f32`, steep data can overflow (values near `1e36` on steps of `1e-5`): use `f64`.
/// Common mistakes: a last value that differs by rounding (copy `y[0]` to it); expecting
/// evaluation outside the grid to repeat (reduce the point into one period first).
///
/// # Errors
///
/// Checks in this order: `x`, `y`, the endpoint values, `d`, `work`.
///
/// - [`Error::TooFewPoints`]: fewer than 3 knots.
/// - [`Error::NotFinite`]: a NaN or infinite entry of `x` or `y`.
/// - [`Error::NotIncreasing`]: a knot is not greater than the knot before it.
/// - [`Error::LengthMismatch`]: `y` or `d` does not have the length of `x`.
/// - [`Error::InvalidInput`] (name `"y"`): the two endpoint values differ.
/// - [`Error::BufferTooShort`] (name `"work"`): `work.len() < 2 * n`.
/// - [`Error::OutOfRange`] (name `"d"`): a computed slope is not finite.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the periodic spline and the Sherman-Morrison formula`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::periodic_spline_slopes;
/// // One cycle of a wave, sampled at quarter periods.
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
/// let y = [0.0, 1.0, 0.0, -1.0, 0.0];
/// let (mut work, mut d) = ([0.0; 10], [0.0; 5]);
/// periodic_spline_slopes(&x, &y, &mut work, &mut d)?;
/// for (got, want) in d.iter().zip([1.5, 0.0, -1.5, 0.0, 1.5]) {
///     assert!((got - want).abs() < 1e-12);
/// }
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # How it fits
///
/// Pass the slopes `d` to [`PiecewiseCubic::new`](crate::PiecewiseCubic::new). Use
/// [`cubic_spline_slopes`](crate::cubic_spline_slopes) for data that do not repeat. The method is a
/// [spline](https://en.wikipedia.org/wiki/Spline_(mathematics)) on a [periodic
/// function](https://en.wikipedia.org/wiki/Periodic_function).
///
/// # See also
///
/// - [`cubic_spline_slopes`](crate::cubic_spline_slopes): non-periodic end conditions.
/// - [`PiecewiseCubic::new`](crate::PiecewiseCubic::new): evaluates the curve from `d`.
/// - [`cubic_values_sorted`](crate::cubic_values_sorted): values at many sorted points.
///
/// # References
///
/// - Method: `docs/methods/periodic.md#periodic_spline_slopes`.
/// - Note: The spec cites textbooks (de Boor; Moler), read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn periodic_spline_slopes<T: Float>(
    x: &[T],
    y: &[T],
    work: &mut [T],
    d: &mut [T],
) -> Result<(), Error> {
    check_grid("x", x, 3)?;
    let n = x.len();
    check_values("y", y, n)?;
    if *get(y, 0)? != *get(y, n - 1)? {
        return Err(Error::InvalidInput {
            name: "y",
            reason: "endpoint values must be equal",
        });
    }
    if d.len() != n {
        return Err(Error::LengthMismatch {
            name: "d",
            expected: n,
            got: d.len(),
        });
    }
    if work.len() < 2 * n {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: 2 * n,
            got: work.len(),
        });
    }
    let m = n - 1;
    let (a0, b0, c0, r0) = row(x, y, 0)?;
    let (al, bl, cl, rl) = row(x, y, m - 1)?;
    if m == 2 {
        let p = c0 + a0;
        let q = al + cl;
        let det = b0 * bl - p * q;
        *get_mut(d, 0)? = (r0 * bl - p * rl) / det;
        *get_mut(d, 1)? = (b0 * rl - q * r0) / det;
    } else {
        let gamma = -b0;
        let (cp, z) = get_mut(work, ..2 * n)?.split_at_mut(n);
        let den = b0 - gamma;
        *get_mut(cp, 0)? = c0 / den;
        *get_mut(d, 0)? = r0 / den;
        *get_mut(z, 0)? = gamma / den;
        for i in 1..m {
            let (a, mut b, c, r) = row(x, y, i)?;
            let (super_diagonal, u) = if i == m - 1 {
                b -= a0 * cl / gamma;
                (T::ZERO, cl)
            } else {
                (c, T::ZERO)
            };
            let den = b - a * *get(cp, i - 1)?;
            *get_mut(cp, i)? = super_diagonal / den;
            *get_mut(d, i)? = (r - a * *get(d, i - 1)?) / den;
            *get_mut(z, i)? = (u - a * *get(z, i - 1)?) / den;
        }
        for i in (0..m - 1).rev() {
            let correction = *get(cp, i)? * *get(d, i + 1)?;
            *get_mut(d, i)? -= correction;
            let correction = *get(cp, i)? * *get(z, i + 1)?;
            *get_mut(z, i)? -= correction;
        }
        let fact = (*get(d, 0)? + a0 * *get(d, m - 1)? / gamma)
            / (T::ONE + *get(z, 0)? + a0 * *get(z, m - 1)? / gamma);
        for i in 0..m {
            *get_mut(d, i)? -= fact * *get(z, i)?;
        }
    }
    *get_mut(d, n - 1)? = *get(d, 0)?;
    all_finite("d", d)
}

// The four coefficients of one row; the left piece wraps at the first knot.
fn row<T: Float>(x: &[T], y: &[T], i: usize) -> Result<(T, T, T, T), Error> {
    let left = if i == 0 { x.len() - 2 } else { i - 1 };
    let h = *get(x, i + 1)? - *get(x, i)?;
    let hl = *get(x, left + 1)? - *get(x, left)?;
    let s = (*get(y, i + 1)? - *get(y, i)?) / h;
    let sl = (*get(y, left + 1)? - *get(y, left)?) / hl;
    Ok((h, T::TWO * (hl + h), hl, T::THREE * (h * sl + hl * s)))
}
