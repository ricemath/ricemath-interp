//! Allocation-free C2 cubic spline slopes with four end conditions.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::{Error, Float, check_grid, check_values};

/// The end condition of a cubic spline (the periodic spline has its own function,
/// `crate::periodic::periodic_spline_slopes`).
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

/// Computes the C2 spline slopes with the requested end condition.
///
/// For `h_i = x[i+1] - x[i]` and secants `s_i`, each interior row is
/// `h_i d[i-1] + 2(h_(i-1)+h_i) d[i] + h_(i-1) d[i+1]
/// = 3(h_i s_(i-1) + h_(i-1) s_i)`. The end rows impose `end`.
/// Not-a-knot with two or three knots gives the line or parabola, respectively.
/// A Thomas solve stores the modified super-diagonal in `work` and slopes in `d`.
/// `y` and `d` must have length `n = x.len()`, and `work` needs at least `n` entries.
///
/// # Errors
///
/// Checks in order: at least two finite, increasing knots (`TooFewPoints`, `NotFinite`,
/// `NotIncreasing`); matching finite values (`LengthMismatch`, `NotFinite`); finite
/// end values (`InvalidInput`); output length (`LengthMismatch`); workspace length
/// (`BufferTooShort`). Nonfinite computed slopes give `OutOfRange` for `d`.
///
/// # Examples
///
/// ```
/// use ricemath_interp::spline::{EndCondition, cubic_spline_slopes};
/// let mut d = [0.0; 2];
/// cubic_spline_slopes(&[0.0, 1.0], &[1.0, 3.0], EndCondition::NotAKnot,
///                     &mut [0.0; 2], &mut d)?;
/// assert_eq!(d, [2.0, 2.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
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
        let h0 = x[1] - x[0];
        let s0 = (y[1] - y[0]) / h0;
        if n == 2 {
            d.fill(s0);
        } else {
            let h1 = x[2] - x[1];
            let s1 = (y[2] - y[1]) / h1;
            let q = (s1 - s0) / (h0 + h1);
            d[0] = s0 - q * h0;
            d[1] = s0 + q * h0;
            d[2] = s0 + q * (h0 + T::TWO * h1);
        }
    } else {
        let (_, b, c, r) = row(x, y, end, 0);
        work[0] = c / b;
        d[0] = r / b;
        for i in 1..n {
            let (a, b, c, r) = row(x, y, end, i);
            let den = b - a * work[i - 1];
            work[i] = c / den;
            d[i] = (r - a * d[i - 1]) / den;
        }
        for i in (0..n - 1).rev() {
            d[i] -= work[i] * d[i + 1];
        }
    }
    crate::error::all_finite("d", d)
}

fn row<T: Float>(x: &[T], y: &[T], end: EndCondition<T>, i: usize) -> (T, T, T, T) {
    let n = x.len();
    let secant = |j: usize| (y[j + 1] - y[j]) / (x[j + 1] - x[j]);
    if i > 0 && i < n - 1 {
        let hl = x[i] - x[i - 1];
        let hr = x[i + 1] - x[i];
        return (
            hr,
            T::TWO * (hl + hr),
            hl,
            T::THREE * (hr * secant(i - 1) + hl * secant(i)),
        );
    }
    let left_end = i == 0;
    let j = if left_end { 0 } else { n - 2 };
    let h = x[j + 1] - x[j];
    let s = secant(j);
    match end {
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
            let other_h = x[k + 1] - x[k];
            let hs = h + other_h;
            let r = (h + T::TWO * hs) * (other_h / hs) * s + h * (h / hs) * secant(k);
            if left_end {
                (T::ZERO, other_h, hs, r)
            } else {
                (hs, other_h, T::ZERO, r)
            }
        }
    }
}
