//! Allocation-free C2 cubic spline slopes with four end conditions.

use crate::grid::{get, get_mut};
use crate::{Error, Float, check_grid, check_values};

/// The end condition of a cubic spline (the periodic spline has its own function,
/// `crate::periodic::periodic_spline_slopes`).
///
/// # Citation
/// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum EndCondition<T> {
    /// The third derivative is continuous at the second and the second-last knot. With 2
    /// points the spline is the line, with 3 points the parabola through the points.
    NotAKnot,
    /// The second derivative is 0 at both ends.
    Natural,
    /// The first derivative at the ends is given.
    Clamped {
        /// The slope at `x_0`.
        left: T,
        /// The slope at `x_(n-1)`.
        right: T,
    },
    /// The second derivative at the ends is given.
    SecondDerivative {
        /// The second derivative at `x_0`.
        left: T,
        /// The second derivative at `x_(n-1)`.
        right: T,
    },
}

/// Computes the slopes of a smooth cubic spline (C2: no jump in the value, the slope or the
/// bend) with the end condition that you choose.
///
/// For `h_i = x[i+1] - x[i]` and secants `s_i`, each interior row is
/// `h_i d[i-1] + 2(h_(i-1)+h_i) d[i] + h_(i-1) d[i+1]
/// = 3(h_i s_(i-1) + h_(i-1) s_i)`. The end rows impose `end`.
/// Not-a-knot with two or three knots gives the line or parabola, respectively.
/// A Thomas solve stores the modified super-diagonal in `work` and slopes in `d`.
/// `y` and `d` must have length `n = x.len()`, and `work` needs at least `n` entries.
///
/// # Usage
///
/// Use it for a smooth (C2) curve; if the curve must not overshoot monotone data use
/// [`pchip_slopes`](crate::pchip_slopes), for repeating data
/// [`periodic_spline_slopes`](crate::periodic_spline_slopes).
/// `x` (at least 2, finite, strictly increasing) and `y` may have any units. `Clamped` takes
/// end slopes (`y` per `x`), `SecondDerivative` takes `y` per `x` squared; both finite.
/// In `f32`, steep data can overflow (values near `1e36` on steps of `1e-5`): use `f64`.
/// Common mistakes: end values in other units than the data; a short `d` or `work`.
///
/// # Errors
///
/// Checks in this order: `x`, `y`, `end`, `d`, `work`.
///
/// - [`Error::TooFewPoints`]: fewer than 2 knots.
/// - [`Error::NotFinite`]: a NaN or infinite entry of `x` or `y`.
/// - [`Error::NotIncreasing`]: a knot is not greater than the knot before it.
/// - [`Error::LengthMismatch`]: `y` or `d` does not have the length of `x`.
/// - [`Error::InvalidInput`] (name `"end"`): a given end value is not finite.
/// - [`Error::BufferTooShort`] (name `"work"`): `work.len() < x.len()`.
/// - [`Error::OutOfRange`] (name `"d"`): a computed slope is not finite.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the C2 conditions of the cubic spline and its end conditions`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{EndCondition, cubic_spline_slopes};
/// // t^3 with its exact end slopes is reproduced.
/// let end = EndCondition::Clamped { left: 0.0_f64, right: 12.0 };
/// let (mut work, mut d) = ([0.0; 3], [0.0; 3]);
/// cubic_spline_slopes(&[0.0, 1.0, 2.0], &[0.0, 1.0, 8.0], end, &mut work, &mut d)?;
/// for (got, want) in d.iter().zip([0.0, 3.0, 12.0]) {
///     assert!((got - want).abs() < 1e-12);
/// }
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # How it fits
///
/// Pass the slopes `d` to [`PiecewiseCubic::new`](crate::PiecewiseCubic::new). Use
/// [`periodic_spline_slopes`](crate::periodic_spline_slopes) for data that repeat and
/// [`pchip_slopes`](crate::pchip_slopes) when the curve must not overshoot. The method is a [cubic
/// spline](https://en.wikipedia.org/wiki/Spline_(mathematics)).
///
/// # See also
///
/// - [`periodic_spline_slopes`](crate::periodic_spline_slopes): the periodic end condition.
/// - [`pchip_slopes`](crate::pchip_slopes): monotone, only C1.
/// - [`akima_slopes`](crate::akima_slopes): local slopes, only C1.
/// - [`PiecewiseCubic::new`](crate::PiecewiseCubic::new): evaluates the curve from `d`.
/// - [`bicubic_slopes`](crate::bicubic_slopes): the not-a-knot spline on a 2-D grid.
///
/// # References
///
/// - Method: `docs/methods/spline.md#cubic_spline_slopes`.
pub fn cubic_spline_slopes<T: Float>(
    x: &[T],
    y: &[T],
    end: EndCondition<T>,
    work: &mut [T],
    d: &mut [T],
) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_values("y", y, n)?;
    if let EndCondition::Clamped { left, right } | EndCondition::SecondDerivative { left, right } =
        end
    {
        if !left.is_finite() || !right.is_finite() {
            return Err(Error::InvalidInput {
                name: "end",
                reason: "must be finite",
            });
        }
    }
    if d.len() != n {
        return Err(Error::LengthMismatch {
            name: "d",
            expected: n,
            got: d.len(),
        });
    }
    if work.len() < n {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: n,
            got: work.len(),
        });
    }
    if matches!(end, EndCondition::NotAKnot) && n <= 3 {
        let h0 = *get(x, 1)? - *get(x, 0)?;
        let s0 = (*get(y, 1)? - *get(y, 0)?) / h0;
        if n == 2 {
            d.fill(s0);
        } else {
            let h1 = *get(x, 2)? - *get(x, 1)?;
            let s1 = (*get(y, 2)? - *get(y, 1)?) / h1;
            let q = (s1 - s0) / (h0 + h1);
            *get_mut(d, 0)? = s0 - q * h0;
            *get_mut(d, 1)? = s0 + q * h0;
            *get_mut(d, 2)? = s0 + q * (h0 + T::TWO * h1);
        }
    } else {
        let (_, b, c, r) = row(x, y, end, 0)?;
        *get_mut(work, 0)? = c / b;
        *get_mut(d, 0)? = r / b;
        for i in 1..n {
            let (a, b, c, r) = row(x, y, end, i)?;
            let den = b - a * *get(work, i - 1)?;
            *get_mut(work, i)? = c / den;
            *get_mut(d, i)? = (r - a * *get(d, i - 1)?) / den;
        }
        for i in (0..n - 1).rev() {
            let correction = *get(work, i)? * *get(d, i + 1)?;
            *get_mut(d, i)? -= correction;
        }
    }
    crate::error::all_finite("d", d)
}

fn row<T: Float>(x: &[T], y: &[T], end: EndCondition<T>, i: usize) -> Result<(T, T, T, T), Error> {
    let n = x.len();
    let secant = |j: usize| -> Result<T, Error> {
        Ok((*get(y, j + 1)? - *get(y, j)?) / (*get(x, j + 1)? - *get(x, j)?))
    };
    if i > 0 && i < n - 1 {
        let hl = *get(x, i)? - *get(x, i - 1)?;
        let hr = *get(x, i + 1)? - *get(x, i)?;
        return Ok((
            hr,
            T::TWO * (hl + hr),
            hl,
            T::THREE * (hr * secant(i - 1)? + hl * secant(i)?),
        ));
    }
    let left_end = i == 0;
    let j = if left_end { 0 } else { n - 2 };
    let h = *get(x, j + 1)? - *get(x, j)?;
    let s = secant(j)?;
    Ok(match end {
        EndCondition::Clamped { left, right } => (
            T::ZERO,
            T::ONE,
            T::ZERO,
            if left_end { left } else { right },
        ),
        EndCondition::Natural | EndCondition::SecondDerivative { .. } => {
            let r = match end {
                EndCondition::SecondDerivative { left, right } => {
                    if left_end {
                        T::THREE * s - left * h / T::TWO
                    } else {
                        T::THREE * s + right * h / T::TWO
                    }
                }
                _ => T::THREE * s,
            };
            if left_end {
                (T::ZERO, T::TWO, T::ONE, r)
            } else {
                (T::ONE, T::TWO, T::ZERO, r)
            }
        }
        EndCondition::NotAKnot => {
            let k = if left_end { 1 } else { n - 3 };
            let other_h = *get(x, k + 1)? - *get(x, k)?;
            let hs = h + other_h;
            let r = (h + T::TWO * hs) * (other_h / hs) * s + h * (h / hs) * secant(k)?;
            if left_end {
                (T::ZERO, other_h, hs, r)
            } else {
                (hs, other_h, T::ZERO, r)
            }
        }
    })
}

#[rustfmt::skip]
#[path = "generated/spline.rs"]
mod forms;
pub use forms::*;
