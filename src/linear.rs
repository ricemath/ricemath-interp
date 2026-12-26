//! Linear interpolation on a strictly increasing grid (the broken line through the points).
//!
//! The same calculation in Python: `linear_local`, `linear_antiderivative` and
//! `linear_integral` in `tools/oracle/methods.py`.

use crate::error::{Error, finite};
use crate::float::Float;
use crate::grid::get;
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
///
/// # Citation
/// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
/// - locator: `missing`
/// - read: `none`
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
    /// # Usage
    ///
    /// Use it for the broken line through data; for a smooth curve compute slopes (for
    /// example [`pchip_slopes`](crate::pchip_slopes)) and use
    /// [`PiecewiseCubic`](crate::PiecewiseCubic).
    /// `x` and `y` may have any units; `x` is strictly increasing with at least 2 knots.
    /// `f64` is the safer choice: in `f32`, close knots can round to equal ones.
    /// Common mistakes: unsorted `x`; `x` and `y` of different lengths.
    ///
    /// # Errors
    ///
    /// - [`Error::TooFewPoints`]: fewer than 2 knots.
    /// - [`Error::NotFinite`]: a NaN or infinite entry of `x`, then of `y`.
    /// - [`Error::NotIncreasing`]: a knot is not greater than the knot before it.
    /// - [`Error::LengthMismatch`]: `y.len() != x.len()`.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// // Temperature (degrees C) against time (s).
    /// let (t, temp) = ([0.0_f64, 10.0, 30.0], [20.0, 30.0, 20.0]);
    /// let line = Linear::new(&t, &temp, Extrapolate::Error)?;
    /// assert_eq!(line.value(5.0)?, 25.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Build once, then call [`value`](Self::value), [`eval`](Self::eval),
    /// [`derivative`](Self::derivative) or [`integral`](Self::integral). For a smooth curve use a
    /// slope function and [`PiecewiseCubic::new`](crate::PiecewiseCubic::new). For a surface use
    /// [`bilinear`](crate::bilinear()). The curve is a [piecewise
    /// linear](https://en.wikipedia.org/wiki/Linear_interpolation) interpolant.
    ///
    /// # See also
    ///
    /// - [`eval`](Self::eval): value and derivative at a point.
    /// - [`PiecewiseCubic::new`](crate::PiecewiseCubic::new): a cubic curve with slopes.
    /// - [`bilinear`](crate::bilinear()): linear interpolation on a 2-D grid.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#linearnew`.
    pub fn new(x: &'a [T], y: &'a [T], extrapolate: Extrapolate) -> Result<Self, Error> {
        check_grid("x", x, 2)?;
        check_values("y", y, x.len())?;
        Ok(Self { x, y, extrapolate })
    }

    /// The knots `x`.
    ///
    /// # Usage
    ///
    /// Use it to read back the grid, for example to find its ends; for the data at the knots
    /// use [`values`](Self::values). No input; the unit is that of the `x` given to `new`.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// let line = Linear::new(&[0.0_f64, 10.0], &[20.0, 30.0], Extrapolate::Error)?;
    /// assert_eq!(line.knots(), [0.0, 10.0]);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It returns what you gave to [`new`](Self::new). The batch function
    /// [`linear_values_sorted`](crate::linear_values_sorted) reads it.
    ///
    /// # See also
    ///
    /// - [`values`](Self::values): the values at these knots.
    /// - [`find_interval`]: the piece of a point on these knots.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#linear-accessors`.
    #[must_use]
    pub fn knots(&self) -> &'a [T] {
        self.x
    }

    /// The values `y` at the knots.
    ///
    /// # Usage
    ///
    /// Use it to read back the data; for a value between knots use [`value`](Self::value).
    /// No input; the unit is that of the `y` given to `new`.
    /// Common mistake: confusing it with `value(t)`, which interpolates.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// let line = Linear::new(&[0.0_f64, 10.0], &[20.0, 30.0], Extrapolate::Error)?;
    /// assert_eq!(line.values(), [20.0, 30.0]);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It returns what you gave to [`new`](Self::new). The batch function
    /// [`linear_values_sorted`](crate::linear_values_sorted) reads it.
    ///
    /// # See also
    ///
    /// - [`knots`](Self::knots): the positions of these values.
    /// - [`value`](Self::value): the interpolated value at any point.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#linear-accessors`.
    #[must_use]
    pub fn values(&self) -> &'a [T] {
        self.y
    }

    /// The rule for points outside the grid.
    ///
    /// # Usage
    ///
    /// Use it to ask whether this line rejects outside points ([`Extrapolate::Error`]) or
    /// continues its end pieces ([`Extrapolate::EndPiece`]). No input.
    /// Common mistake: expecting `EndPiece` to hold the end value; it continues the slope.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// let line = Linear::new(&[0.0_f64, 10.0], &[20.0, 30.0], Extrapolate::EndPiece)?;
    /// assert_eq!(line.extrapolate(), Extrapolate::EndPiece);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It returns the rule that you gave to [`new`](Self::new). The methods [`value`](Self::value)
    /// and [`eval`](Self::eval) follow it.
    ///
    /// # See also
    ///
    /// - [`new`](Self::new): where the rule is chosen.
    /// - [`eval`](Self::eval): applies the rule to a point.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#linear-accessors`.
    #[must_use]
    pub fn extrapolate(&self) -> Extrapolate {
        self.extrapolate
    }

    /// The value and the derivative at `t`.
    ///
    /// # Usage
    ///
    /// Use it when you need both results at one point; otherwise use [`value`](Self::value)
    /// or [`derivative`](Self::derivative). `t` is finite, in the unit of `x`, and inside the
    /// grid unless the rule is [`Extrapolate::EndPiece`]. The derivative is in `y` units per
    /// `x` unit; at an interior knot it is that of the piece on the right.
    /// Common mistake: giving `t` in another unit than `x` (ms for s).
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] (name `"t"`): `t` is not finite.
    /// - [`Error::OutsideGrid`]: `t` is outside `[x_0, x_(n-1)]` and the rule is
    ///   [`Extrapolate::Error`].
    /// - [`Error::OutOfRange`] (name `"value"`): a result is not finite.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// let line = Linear::new(&[0.0_f64, 10.0, 30.0], &[20.0, 30.0, 20.0], Extrapolate::Error)?;
    /// assert_eq!(line.eval(20.0)?, [25.0, -0.5]);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Use [`value`](Self::value) or [`derivative`](Self::derivative) when you need one number, and
    /// [`linear_values_sorted`](crate::linear_values_sorted) for many sorted points. The method is
    /// [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
    ///
    /// # See also
    ///
    /// - [`value`](Self::value): the value only.
    /// - [`derivative`](Self::derivative): the derivative only.
    /// - [`linear_values_sorted`](crate::linear_values_sorted): values at many sorted points.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#lineareval`.
    pub fn eval(&self, t: T) -> Result<[T; 2], Error> {
        let i = locate("t", self.x, t, self.extrapolate)?;
        let h = *get(self.x, i + 1)? - *get(self.x, i)?;
        let dy = *get(self.y, i + 1)? - *get(self.y, i)?;
        let s = (t - *get(self.x, i)?) / h;
        Ok([
            finite("value", *get(self.y, i)? + s * dy)?,
            finite("value", dy / h)?,
        ])
    }

    /// The value at `t`. The errors are those of [`eval`](Self::eval).
    ///
    /// # Usage
    ///
    /// Use it for one point; for many sorted points use
    /// [`linear_values_sorted`](crate::linear_values_sorted).
    /// `t` is finite, in the unit of `x`, and inside the grid unless the rule is
    /// [`Extrapolate::EndPiece`]. The result is in the unit of `y`.
    /// Common mistakes: `t` in another unit than `x`; expecting a clamped value outside.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] (name `"t"`): `t` is not finite.
    /// - [`Error::OutsideGrid`]: `t` is outside the grid and the rule is
    ///   [`Extrapolate::Error`].
    /// - [`Error::OutOfRange`] (name `"value"`): the value or the derivative is not finite.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// let line = Linear::new(&[0.0_f64, 10.0], &[20.0, 30.0], Extrapolate::Error)?;
    /// assert_eq!(line.value(5.0)?, 25.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It is one half of [`eval`](Self::eval). For many sorted points use
    /// [`linear_values_sorted`](crate::linear_values_sorted). For a smooth curve use
    /// [`PiecewiseCubic::value`](crate::PiecewiseCubic::value). The method is [linear
    /// interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
    ///
    /// # See also
    ///
    /// - [`eval`](Self::eval): value and derivative together.
    /// - [`linear_values_sorted`](crate::linear_values_sorted): the batch form.
    /// - [`PiecewiseCubic::value`](crate::PiecewiseCubic::value): the value of a cubic curve.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#linearvalue`.
    pub fn value(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[0])
    }

    /// The derivative at `t`. The errors are those of [`eval`](Self::eval).
    ///
    /// # Usage
    ///
    /// Use it for the slope of the piece that holds `t`; for a continuous derivative use a
    /// cubic curve ([`PiecewiseCubic::derivative`](crate::PiecewiseCubic::derivative)).
    /// `t` is finite, in the unit of `x`, and inside the grid unless the rule is
    /// [`Extrapolate::EndPiece`]. The result is in `y` units per `x` unit.
    /// Common mistake: at an interior knot it is the slope on the right, not a mean.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] (name `"t"`): `t` is not finite.
    /// - [`Error::OutsideGrid`]: `t` is outside the grid and the rule is
    ///   [`Extrapolate::Error`].
    /// - [`Error::OutOfRange`] (name `"value"`): the value or the derivative is not finite.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// let line = Linear::new(&[0.0_f64, 10.0, 30.0], &[20.0, 30.0, 20.0], Extrapolate::Error)?;
    /// assert_eq!(line.derivative(10.0)?, -0.5); // the piece on the right
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It is the second number of [`eval`](Self::eval). A smooth curve with a continuous slope is
    /// [`PiecewiseCubic::derivative`](crate::PiecewiseCubic::derivative). The result is the
    /// [derivative](https://en.wikipedia.org/wiki/Derivative) of the straight piece.
    ///
    /// # See also
    ///
    /// - [`eval`](Self::eval): value and derivative together.
    /// - [`value`](Self::value): the value only.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#linearderivative`.
    pub fn derivative(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[1])
    }

    /// The integral from `a` to `b`; `b < a` gives the negative of the integral from `b` to
    /// `a`. The whole pieces add `h (y_i + y_(i+1))/2`; a part of a piece from `x_i` to
    /// `x_i + u` is `u (y_i + (u/h) (y_(i+1) - y_i)/2)`.
    ///
    /// # Usage
    ///
    /// Use it for the area under the broken line (the trapezoid rule on the data); for a
    /// cubic curve use [`PiecewiseCubic::integral`](crate::PiecewiseCubic::integral).
    /// `a` and `b` are finite, in the unit of `x`, in any order, and inside the grid unless
    /// the rule is [`Extrapolate::EndPiece`]. The result is in `y` units times `x` units.
    /// Common mistakes: swapping the limits (the sign flips); reading the result as a mean
    /// without dividing by `b - a`.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] (name `"a"`, then `"b"`): a limit is not finite.
    /// - [`Error::OutsideGrid`]: a limit is outside the grid and the rule is
    ///   [`Extrapolate::Error`].
    /// - [`Error::OutOfRange`] (name `"value"`): the result is not finite.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, Linear};
    /// // Power (W) against time (s): the integral is energy (J).
    /// let line = Linear::new(&[0.0_f64, 10.0], &[20.0, 30.0], Extrapolate::Error)?;
    /// assert_eq!(line.integral(0.0, 10.0)?, 250.0);
    /// assert_eq!(line.integral(10.0, 0.0)?, -250.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// For the area under a smooth curve use
    /// [`PiecewiseCubic::integral`](crate::PiecewiseCubic::integral). The area is the inverse of
    /// [`derivative`](Self::derivative), up to a constant. The method is the [trapezoidal
    /// rule](https://en.wikipedia.org/wiki/Trapezoidal_rule).
    ///
    /// # See also
    ///
    /// - [`value`](Self::value): the integrand at a point.
    /// - [`PiecewiseCubic::integral`](crate::PiecewiseCubic::integral): of a cubic curve.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/linear.md#linearintegral`.
    pub fn integral(&self, a: T, b: T) -> Result<T, Error> {
        locate("a", self.x, a, self.extrapolate)?;
        locate("b", self.x, b, self.extrapolate)?;
        let r = if b < a {
            -self.integral_up(b, a)?
        } else {
            self.integral_up(a, b)?
        };
        finite("value", r)
    }

    fn integral_up(&self, a: T, b: T) -> Result<T, Error> {
        let ia = find_interval(self.x, a);
        let ib = find_interval(self.x, b);
        if ia == ib {
            return Ok(
                self.part(ia, b - *get(self.x, ia)?)? - self.part(ia, a - *get(self.x, ia)?)?
            );
        }
        let full = |i: usize| -> Result<T, Error> {
            Ok((*get(self.x, i + 1)? - *get(self.x, i)?)
                * (*get(self.y, i)? + *get(self.y, i + 1)?)
                / T::TWO)
        };
        let mut total = full(ia)? - self.part(ia, a - *get(self.x, ia)?)?;
        for i in ia + 1..ib {
            total += full(i)?;
        }
        Ok(total + self.part(ib, b - *get(self.x, ib)?)?)
    }

    fn part(&self, i: usize, u: T) -> Result<T, Error> {
        let h = *get(self.x, i + 1)? - *get(self.x, i)?;
        Ok(u * (*get(self.y, i)? + (u / h) * (*get(self.y, i + 1)? - *get(self.y, i)?) / T::TWO))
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
