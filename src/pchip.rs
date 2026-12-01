//! Monotone piecewise cubic Hermite (PCHIP) slopes without allocation.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::{Error, Float, check_grid, check_values};

/// Computes PCHIP slopes into the caller's slice `d`.
///
/// All three slices must have the same length, at least two. With interval widths `h`
/// and secants `m`, an interior slope is zero when adjacent secants have opposite signs
/// or either is zero. Otherwise it is `(w1 + w2)/(w1/m_left + w2/m_right)`, where
/// `w1 = 2*h_right + h_left` and `w2 = h_right + 2*h_left`.
/// The three-point end slope `((2*h0 + h1)*m0 - h0*m1)/(h0 + h1)` is limited to zero
/// if its sign differs from `m0`, or to `3*m0` if adjacent secants differ in sign and
/// its magnitude exceeds `3*abs(m0)`. The right end uses reversed intervals.
/// Two points give the secant at both ends.
///
/// # Errors
///
/// Checks `x` first (at least two finite, strictly increasing knots), then `y`
/// (matching length and finite values), then the length of `d`. Returns
/// [`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::NotIncreasing`] or
/// [`Error::LengthMismatch`] for these checks. A nonfinite computed slope gives
/// [`Error::OutOfRange`] with name `"d"`.
///
/// # Examples
///
/// ```
/// use ricemath_interp::pchip::pchip_slopes;
/// let mut d = [0.0; 3];
/// pchip_slopes(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &mut d)?;
/// assert_eq!(d, [1.0; 3]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
pub fn pchip_slopes<T: Float>(x: &[T], y: &[T], d: &mut [T]) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_values("y", y, n)?;
    if d.len() != n {
        return Err(Error::LengthMismatch {
            name: "d",
            expected: n,
            got: d.len(),
        });
    }
    let mut h_left = x[1] - x[0];
    let mut m_left = (y[1] - y[0]) / h_left;
    if n == 2 {
        d.fill(m_left);
    } else {
        let h_next = x[2] - x[1];
        let m_next = (y[2] - y[1]) / h_next;
        d[0] = end_slope(h_left, h_next, m_left, m_next);
        for k in 1..n - 1 {
            let h_right = x[k + 1] - x[k];
            let m_right = (y[k + 1] - y[k]) / h_right;
            d[k] = if sign(m_left) * sign(m_right) <= 0 {
                T::ZERO
            } else {
                let w1 = T::TWO * h_right + h_left;
                let w2 = h_right + T::TWO * h_left;
                (w1 + w2) / (w1 / m_left + w2 / m_right)
            };
            h_left = h_right;
            m_left = m_right;
        }
        let h_previous = x[n - 2] - x[n - 3];
        let m_previous = (y[n - 2] - y[n - 3]) / h_previous;
        d[n - 1] = end_slope(h_left, h_previous, m_left, m_previous);
    }
    crate::error::all_finite("d", d)
}

fn sign<T: Float>(v: T) -> i8 {
    if v > T::ZERO {
        1
    } else if v < T::ZERO {
        -1
    } else {
        0
    }
}

fn end_slope<T: Float>(h0: T, h1: T, m0: T, m1: T) -> T {
    let e = ((T::TWO * h0 + h1) * m0 - h0 * m1) / (h0 + h1);
    if sign(e) != sign(m0) {
        T::ZERO
    } else if sign(m0) != sign(m1) && e.abs() > T::THREE * m0.abs() {
        T::THREE * m0
    } else {
        e
    }
}
