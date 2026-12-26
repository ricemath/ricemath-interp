//! The Akima (1970) slopes and the modified Akima slopes (makima).
//!
//! Both functions write one slope per knot. [`PiecewiseCubic`](crate::PiecewiseCubic)
//! evaluates the cubic. The same calculation, in the same order, is `akima` in
//! `tools/oracle/methods.py` (design point I9 of `PLAN.md`).

use crate::error::{Error, all_finite};
use crate::float::Float;
use crate::grid::{check_grid, check_values};
use crate::grid::{get, get_mut};

/// The Akima (1970) slope at each knot of `(x, y)`.
///
/// `m_0 .. m_(n-2)` are the secants `(y_(j+1) - y_j) / (x_(j+1) - x_j)`. Two more at
/// each end come from linear extension: `m_(-1) = 2 m_0 - m_1`, `m_(-2) = 2 m_(-1) - m_0`,
/// `m_(n-1) = 2 m_(n-2) - m_(n-3)`, `m_n = 2 m_(n-1) - m_(n-2)`. With
/// `w1 = |m_(i+1) - m_i|` and `w2 = |m_(i-1) - m_(i-2)|`,
///
/// ```text
/// d_i = m_(i-1) + (w2 / (w1 + w2)) (m_i - m_(i-1))
/// ```
///
/// When `w1 + w2 = 0` exactly, `d_i = (m_(i-1) + m_i) / 2`. Two knots give the line:
/// both slopes are the one secant.
///
/// `x` has at least 2 knots. `y` and `d` have that length. The function writes `d` and
/// allocates nothing.
///
/// # Usage
///
/// Use it for data with local kinks where a global spline overshoots. Use
/// [`makima_slopes`] when the data has flat runs, or [`pchip_slopes`](crate::pchip_slopes)
/// when the curve must be monotone. `x` is strictly increasing (any unit); `y` and `d`
/// have the length of `x`. Use `f64` unless the data is already `f32`. A common mistake
/// is a `d` of the wrong length, or an unsorted `x`.
///
/// # Errors
///
/// [`Error::TooFewPoints`], [`Error::NotFinite`] and [`Error::NotIncreasing`] for `x`,
/// in that order; [`Error::LengthMismatch`] and [`Error::NotFinite`] for `y`;
/// [`Error::LengthMismatch`] (name `"d"`) when `d` has a different length;
/// [`Error::OutOfRange`] (name `"d"`) when a slope is not finite.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `Akima, H. (1970), A new method of interpolation and smooth curve fitting based on local procedures, J. ACM`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::akima_slopes;
/// // The line y = 3 x - 1. Every slope is 3.
/// let x = [0.0_f64, 1.0, 2.0];
/// let y = [-1.0, 2.0, 5.0];
/// let mut d = [0.0; 3];
/// akima_slopes(&x, &y, &mut d)?;
/// assert_eq!(d, [3.0, 3.0, 3.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # How it fits
///
/// Pass the slopes `d` to
/// [`PiecewiseCubic::new`](crate::PiecewiseCubic::new). Use [`makima_slopes`] for flat runs,
/// [`pchip_slopes`](crate::pchip_slopes) for data that must not overshoot and
/// [`cubic_spline_slopes`](crate::cubic_spline_slopes) for a C2 curve. The method is the [Akima
/// spline](https://en.wikipedia.org/wiki/Akima_spline).
///
/// # See also
///
/// - [`makima_slopes`]: modified weights, better on flat runs.
/// - [`pchip_slopes`](crate::pchip_slopes): monotone slopes.
/// - [`PiecewiseCubic`](crate::PiecewiseCubic): evaluates the slopes as a curve.
///
/// # References
///
/// - Method: `docs/methods/akima.md#akima_slopes`.
/// - Source: Akima (1970), Journal of the ACM 17(4), 589-602, doi:10.1145/321607.321609. Role: formula. Locator: missing. Read: none, not read.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn akima_slopes<T: Float>(x: &[T], y: &[T], d: &mut [T]) -> Result<(), Error> {
    slopes(x, y, d, false)
}

/// The modified Akima (makima) slope at each knot of `(x, y)`.
///
/// The secants, the end extension, the step form and the exact-zero rule are the same as
/// [`akima_slopes`]. The weights add a term that keeps a flat run flat:
///
/// ```text
/// w1 = |m_(i+1) - m_i| + |m_(i+1) + m_i| / 2
/// w2 = |m_(i-1) - m_(i-2)| + |m_(i-1) + m_(i-2)| / 2
/// ```
///
/// `x` has at least 2 knots. `y` and `d` have that length. The function writes `d` and
/// allocates nothing.
///
/// # Usage
///
/// Use it instead of [`akima_slopes`] when the data has flat runs or repeated values:
/// the extra weight term keeps a flat run flat. Inputs, units and lengths are those of
/// [`akima_slopes`]: `x` strictly increasing, `y` and `d` of the same length. Use `f64`
/// unless the data is `f32`. A common mistake is a `d` of the wrong length.
///
/// # Errors
///
/// The same errors as [`akima_slopes`], checked in the same order.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `Moler, C. (2019), Makima piecewise cubic interpolation, MathWorks blog Cleve's Corner`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::makima_slopes;
/// // The line y = 3 x - 1. Every slope is 3.
/// let x = [0.0_f64, 1.0, 2.0];
/// let y = [-1.0, 2.0, 5.0];
/// let mut d = [0.0; 3];
/// makima_slopes(&x, &y, &mut d)?;
/// assert_eq!(d, [3.0, 3.0, 3.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # How it fits
///
/// Use it in place of [`akima_slopes`] when the data have flat parts. Then pass the slopes `d` to
/// [`PiecewiseCubic::new`](crate::PiecewiseCubic::new). The method is the modified form of the
/// [Akima spline](https://en.wikipedia.org/wiki/Akima_spline).
///
/// # See also
///
/// - [`akima_slopes`]: the original weights.
/// - [`pchip_slopes`](crate::pchip_slopes): monotone slopes.
/// - [`PiecewiseCubic`](crate::PiecewiseCubic): evaluates the slopes as a curve.
///
/// # References
///
/// - Method: `docs/methods/akima.md#makima_slopes`.
/// - Note: The spec cites Moler (2019), a blog text, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn makima_slopes<T: Float>(x: &[T], y: &[T], d: &mut [T]) -> Result<(), Error> {
    slopes(x, y, d, true)
}

/// Shared Akima / makima slopes. `modified` selects the makima weights.
///
/// The four-secant window moves one knot at a time, so there is no work slice and no
/// allocation. The step form is the product form rewritten: a product of a weight and a
/// secant overflows in `f32` on large data.
fn slopes<T: Float>(x: &[T], y: &[T], d: &mut [T], modified: bool) -> Result<(), Error> {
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
    if n == 2 {
        let s = (*get(y, 1)? - *get(y, 0)?) / (*get(x, 1)? - *get(x, 0)?);
        *get_mut(d, 0)? = s;
        *get_mut(d, 1)? = s;
        return all_finite("d", d);
    }
    let secant = |j: usize| -> Result<T, Error> {
        Ok((*get(y, j + 1)? - *get(y, j)?) / (*get(x, j + 1)? - *get(x, j)?))
    };
    let m0 = secant(0)?;
    let m1 = secant(1)?;
    // m_(-1) = 2 m_0 - m_1, then m_(-2) = 2 m_(-1) - m_0. Same order as the oracle.
    let mm1 = T::TWO * m0 - m1;
    let mm2 = T::TWO * mm1 - m0;
    let mut w = [mm2, mm1, m0, m1];
    let (head, last) = d.split_at_mut(n - 1);
    for (i, di) in head.iter_mut().enumerate() {
        *di = weighted(w[0], w[1], w[2], w[3], modified);
        let k = i + 2;
        let next = if k + 1 < n {
            secant(k)?
        } else {
            // m_(n-1) = 2 m_(n-2) - m_(n-3), then m_n = 2 m_(n-1) - m_(n-2).
            T::TWO * w[3] - w[2]
        };
        w = [w[1], w[2], w[3], next];
    }
    *get_mut(last, 0)? = weighted(w[0], w[1], w[2], w[3], modified);
    all_finite("d", d)
}

/// One slope from the window `m_(i-2), m_(i-1), m_i, m_(i+1)`.
fn weighted<T: Float>(mm2: T, mm1: T, m0: T, mp1: T, modified: bool) -> T {
    let mut w1 = (mp1 - m0).abs();
    let mut w2 = (mm1 - mm2).abs();
    if modified {
        w1 += (mp1 + m0).abs() / T::TWO;
        w2 += (mm1 + mm2).abs() / T::TWO;
    }
    let sum = w1 + w2;
    if sum == T::ZERO {
        (mm1 + m0) / T::TWO
    } else {
        mm1 + (w2 / sum) * (m0 - mm1)
    }
}
