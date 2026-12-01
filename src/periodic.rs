//! Periodic C2 cubic spline slopes from a cyclic tridiagonal system.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::error::all_finite;
use crate::grid::{check_grid, check_values};
use crate::{Error, Float};

/// Computes the slopes of the periodic C2 cubic spline without allocation.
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
/// the end piece when requested, rather than repeating the period.
///
/// # Errors
///
/// Checks, in order: finite, strictly increasing `x` with at least 3 knots
/// ([`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::NotIncreasing`]);
/// length and finiteness of `y` ([`Error::LengthMismatch`], [`Error::NotFinite`]);
/// equal endpoint values ([`Error::InvalidInput`] for `y`); length of `d`
/// ([`Error::LengthMismatch`]); length of `work` ([`Error::BufferTooShort`]).
/// A nonfinite computed slope gives [`Error::OutOfRange`] for `d`.
///
/// # Example
///
/// ```
/// use ricemath_interp::periodic::periodic_spline_slopes;
/// let mut work = [0.0_f64; 6];
/// let mut d = [0.0; 3];
/// periodic_spline_slopes(&[0.0, 1.0, 2.0], &[2.0; 3], &mut work, &mut d)?;
/// assert_eq!(d, [0.0; 3]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
pub fn periodic_spline_slopes<T: Float>(
    x: &[T],
    y: &[T],
    work: &mut [T],
    d: &mut [T],
) -> Result<(), Error> {
    check_grid("x", x, 3)?;
    let n = x.len();
    check_values("y", y, n)?;
    if y[0] != y[n - 1] {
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
    let (a0, b0, c0, r0) = row(x, y, 0);
    let (al, bl, cl, rl) = row(x, y, m - 1);
    if m == 2 {
        let p = c0 + a0;
        let q = al + cl;
        let det = b0 * bl - p * q;
        d[0] = (r0 * bl - p * rl) / det;
        d[1] = (b0 * rl - q * r0) / det;
    } else {
        let gamma = -b0;
        let (cp, z) = work[..2 * n].split_at_mut(n);
        let den = b0 - gamma;
        cp[0] = c0 / den;
        d[0] = r0 / den;
        z[0] = gamma / den;
        for i in 1..m {
            let (a, mut b, c, r) = row(x, y, i);
            let (super_diagonal, u) = if i == m - 1 {
                b -= a0 * cl / gamma;
                (T::ZERO, cl)
            } else {
                (c, T::ZERO)
            };
            let den = b - a * cp[i - 1];
            cp[i] = super_diagonal / den;
            d[i] = (r - a * d[i - 1]) / den;
            z[i] = (u - a * z[i - 1]) / den;
        }
        for i in (0..m - 1).rev() {
            d[i] -= cp[i] * d[i + 1];
            z[i] -= cp[i] * z[i + 1];
        }
        let fact = (d[0] + a0 * d[m - 1] / gamma) / (T::ONE + z[0] + a0 * z[m - 1] / gamma);
        for i in 0..m {
            d[i] -= fact * z[i];
        }
    }
    d[n - 1] = d[0];
    all_finite("d", d)
}

// The four coefficients of one row; the left piece wraps at the first knot.
fn row<T: Float>(x: &[T], y: &[T], i: usize) -> (T, T, T, T) {
    let left = if i == 0 { x.len() - 2 } else { i - 1 };
    let h = x[i + 1] - x[i];
    let hl = x[left + 1] - x[left];
    let s = (y[i + 1] - y[i]) / h;
    let sl = (y[left + 1] - y[left]) / hl;
    (h, T::TWO * (hl + h), hl, T::THREE * (h * sl + hl * s))
}
