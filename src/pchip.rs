//! Monotone piecewise cubic Hermite (PCHIP) slopes without allocation.

use crate::grid::{get, get_mut};
use crate::{Error, Float, check_grid, check_values};

/// Computes slopes for a curve that does not overshoot data that only rise or only fall
/// (PCHIP), and writes them into the caller's slice `d`.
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
/// # Usage
///
/// Use it when the curve must keep the monotonicity of the data (no overshoot); for a C2
/// curve use [`cubic_spline_slopes`](crate::cubic_spline_slopes).
/// `x` (at least 2, finite, strictly increasing) and `y` (finite) may have any units; `d`
/// receives `y` units per `x` unit and goes to [`PiecewiseCubic`](crate::PiecewiseCubic).
/// In `f32`, steep data can overflow (values near `1e36` on steps of `1e-5`): use `f64`.
/// Common mistakes: unsorted `x`; reading `d` as interpolated values (they are slopes).
///
/// # Errors
///
/// Checks `x` first, then `y`, then `d`.
///
/// - [`Error::TooFewPoints`]: fewer than 2 knots.
/// - [`Error::NotFinite`]: a NaN or infinite entry of `x` or `y`.
/// - [`Error::NotIncreasing`]: a knot is not greater than the knot before it.
/// - [`Error::LengthMismatch`]: `y` or `d` does not have the length of `x`.
/// - [`Error::OutOfRange`] (name `"d"`): a computed slope is not finite.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `Fritsch, F. N. and Carlson, R. E. (1980), Monotone piecewise cubic interpolation, SIAM J. Numer. Anal.`
/// - locator: `missing`
/// - read: `none`
/// - source: `Fritsch, F. N. and Butland, J. (1984), A method for constructing local monotone piecewise cubic interpolants, SIAM J. Sci. Stat. Comput.`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::pchip_slopes;
/// let mut d = [0.0_f64; 4];
/// pchip_slopes(&[0.0, 1.0, 2.0, 3.0], &[0.0, 1.0, 1.0, 2.0], &mut d)?;
/// // The flat step stays flat.
/// assert_eq!([d[1], d[2]], [0.0, 0.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # How it fits
///
/// Pass the slopes `d` to [`PiecewiseCubic::new`](crate::PiecewiseCubic::new). For a smoother curve
/// that may overshoot use [`cubic_spline_slopes`](crate::cubic_spline_slopes); for local bumps use
/// [`akima_slopes`](crate::akima_slopes). The method is [monotone cubic
/// interpolation](https://en.wikipedia.org/wiki/Monotone_cubic_interpolation) (PCHIP).
///
/// # See also
///
/// - [`akima_slopes`](crate::akima_slopes): local slopes without the monotone guarantee.
/// - [`makima_slopes`](crate::makima_slopes): the modified Akima weights.
/// - [`cubic_spline_slopes`](crate::cubic_spline_slopes): C2, may overshoot.
/// - [`PiecewiseCubic::new`](crate::PiecewiseCubic::new): evaluates the curve from `d`.
///
/// # References
///
/// - Method: `docs/methods/pchip.md#pchip_slopes`.
/// - Source: Fritsch and Carlson (1980), SIAM Journal on Numerical Analysis 17(2), 238-246, doi:10.1137/0717021. Role: formula. Locator: missing. Read: none, not read.
/// - Source: Fritsch and Butland (1984), SIAM Journal on Scientific and Statistical Computing 5(2), 300-304, doi:10.1137/0905021. Role: formula. Locator: missing. Read: none, not read.
/// - Gap: source not read: the register has no read ref with a locator.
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
    let mut h_left = *get(x, 1)? - *get(x, 0)?;
    let mut m_left = (*get(y, 1)? - *get(y, 0)?) / h_left;
    if n == 2 {
        d.fill(m_left);
    } else {
        let h_next = *get(x, 2)? - *get(x, 1)?;
        let m_next = (*get(y, 2)? - *get(y, 1)?) / h_next;
        *get_mut(d, 0)? = end_slope(h_left, h_next, m_left, m_next);
        for k in 1..n - 1 {
            let h_right = *get(x, k + 1)? - *get(x, k)?;
            let m_right = (*get(y, k + 1)? - *get(y, k)?) / h_right;
            *get_mut(d, k)? = if sign(m_left) * sign(m_right) <= 0 {
                T::ZERO
            } else {
                let w1 = T::TWO * h_right + h_left;
                let w2 = h_right + T::TWO * h_left;
                (w1 + w2) / (w1 / m_left + w2 / m_right)
            };
            h_left = h_right;
            m_left = m_right;
        }
        let h_previous = *get(x, n - 2)? - *get(x, n - 3)?;
        let m_previous = (*get(y, n - 2)? - *get(y, n - 3)?) / h_previous;
        *get_mut(d, n - 1)? = end_slope(h_left, h_previous, m_left, m_previous);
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
