//! Linear interpolation on a strictly increasing grid (the broken line through the points).
//!
//! The same calculation in Python: `linear_local`, `linear_antiderivative` and
//! `linear_integral` in `tools/oracle/methods.py`.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::error::{Error, finite};
use crate::float::Float;
use crate::grid::{Extrapolate, check_grid, check_values, find_interval, locate};

/// The broken line through the points `(x_i, y_i)`.
///
/// On the piece `[x_i, x_(i+1)]`, with `h = x_(i+1) - x_i` and `s = (t - x_i)/h`:
/// the value is `y_i + s (y_(i+1) - y_i)` and the derivative is `(y_(i+1) - y_i)/h` (at an
/// interior knot: the derivative of the piece on the right). The type borrows the two
/// slices; it allocates nothing.
///
/// ```
/// use ricemath_interp::{Extrapolate, Linear};
/// let (x, y) = ([0.0_f64, 1.0, 3.0], [1.0, 3.0, 2.0]);
/// let line = Linear::new(&x, &y, Extrapolate::EndPiece)?;
/// assert_eq!(line.value(0.5)?, 2.0);
/// assert_eq!(line.derivative(2.0)?, -0.5);
/// assert_eq!(line.value(4.0)?, 1.5); // the last piece continues
/// assert_eq!(line.integral(0.0, 1.0)?, 2.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Linear<'a, T> {
    x: &'a [T],
    y: &'a [T],
    extrapolate: Extrapolate,
}

impl<'a, T: Float> Linear<'a, T> {
    /// Checks the knots `x` (at least 2, finite, strictly increasing) and the values `y` (the
    /// length of `x`, finite), in this order.
    ///
    /// # Errors
    ///
    /// [`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::NotIncreasing`] for `x`;
    /// [`Error::LengthMismatch`], [`Error::NotFinite`] for `y`.
    pub fn new(x: &'a [T], y: &'a [T], extrapolate: Extrapolate) -> Result<Self, Error> {
        check_grid("x", x, 2)?;
        check_values("y", y, x.len())?;
        Ok(Self { x, y, extrapolate })
    }

    /// The knots `x`.
    #[must_use]
    pub fn knots(&self) -> &'a [T] {
        self.x
    }

    /// The values `y` at the knots.
    #[must_use]
    pub fn values(&self) -> &'a [T] {
        self.y
    }

    /// The rule for points outside the grid.
    #[must_use]
    pub fn extrapolate(&self) -> Extrapolate {
        self.extrapolate
    }

    /// The value and the derivative at `t`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"t"`) when `t` is not finite; [`Error::OutsideGrid`]
    /// when `t` is outside `[x_0, x_(n-1)]` and the rule is [`Extrapolate::Error`];
    /// [`Error::OutOfRange`] (name `"value"`) when a result is not finite.
    pub fn eval(&self, t: T) -> Result<[T; 2], Error> {
        let i = locate("t", self.x, t, self.extrapolate)?;
        let h = self.x[i + 1] - self.x[i];
        let dy = self.y[i + 1] - self.y[i];
        let s = (t - self.x[i]) / h;
        Ok([
            finite("value", self.y[i] + s * dy)?,
            finite("value", dy / h)?,
        ])
    }

    /// The value at `t`. The errors are those of [`eval`](Self::eval).
    ///
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
    pub fn value(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[0])
    }

    /// The derivative at `t`. The errors are those of [`eval`](Self::eval).
    ///
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
    pub fn derivative(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[1])
    }

    /// The integral from `a` to `b`; `b < a` gives the negative of the integral from `b` to
    /// `a`. The whole pieces add `h (y_i + y_(i+1))/2`; a part of a piece from `x_i` to
    /// `x_i + u` is `u (y_i + (u/h) (y_(i+1) - y_i)/2)`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"a"`, then `"b"`) when a limit is not finite;
    /// [`Error::OutsideGrid`] when a limit is outside the grid and the rule is
    /// [`Extrapolate::Error`]; [`Error::OutOfRange`] (name `"value"`) when the result is not
    /// finite.
    pub fn integral(&self, a: T, b: T) -> Result<T, Error> {
        locate("a", self.x, a, self.extrapolate)?;
        locate("b", self.x, b, self.extrapolate)?;
        let r = if b < a {
            -self.integral_up(b, a)
        } else {
            self.integral_up(a, b)
        };
        finite("value", r)
    }

    fn integral_up(&self, a: T, b: T) -> T {
        let ia = find_interval(self.x, a);
        let ib = find_interval(self.x, b);
        if ia == ib {
            return self.part(ia, b - self.x[ia]) - self.part(ia, a - self.x[ia]);
        }
        let full = |i: usize| (self.x[i + 1] - self.x[i]) * (self.y[i] + self.y[i + 1]) / T::TWO;
        let mut total = full(ia) - self.part(ia, a - self.x[ia]);
        for i in ia + 1..ib {
            total += full(i);
        }
        total + self.part(ib, b - self.x[ib])
    }

    fn part(&self, i: usize, u: T) -> T {
        let h = self.x[i + 1] - self.x[i];
        u * (self.y[i] + (u / h) * (self.y[i + 1] - self.y[i]) / T::TWO)
    }
}

#[cfg(test)]
mod tests {
    use super::Linear;
    use crate::error::Error;
    use crate::grid::Extrapolate;

    #[test]
    fn checks_and_rules() {
        assert_eq!(
            Linear::new(&[0.0_f64, 1.0], &[1.0], Extrapolate::Error).err(),
            Some(Error::LengthMismatch {
                name: "y",
                expected: 2,
                got: 1
            })
        );
        let x = [0.0_f32, 1.0, 2.0];
        let y = [0.0, 2.0, 0.0];
        let line = Linear::new(&x, &y, Extrapolate::Error).unwrap();
        assert_eq!(line.derivative(1.0), Ok(-2.0)); // the piece on the right
        assert_eq!(line.value(2.0), Ok(0.0));
        assert_eq!(line.value(2.5), Err(Error::OutsideGrid));
        assert_eq!(line.integral(2.0, 0.0), Ok(-2.0));
    }
}
