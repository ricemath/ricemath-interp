//! The piecewise cubic in Hermite form: knots, values and slopes, with the value, the first
//! and second derivative and the definite integral.
//!
//! Design point I6 (`PLAN.md`). Every 1-D cubic method of the crate (the cubic splines,
//! PCHIP, Akima, makima) computes only the slopes `d_i` at the knots; this type evaluates the
//! curve. The same calculation in Python: `hermite_local`, `hermite_antiderivative`,
//! `hermite_full` and `hermite_integral` in `tools/oracle/methods.py`.

use crate::error::{Error, finite};
use crate::float::Float;
use crate::grid::get;
use crate::grid::{Extrapolate, check_grid, check_values, locate};

/// A piecewise cubic with the value `y_i` and the slope `d_i` at each knot `x_i`: on the piece
/// `[x_i, x_(i+1)]` it is the cubic with these two values and two slopes.
///
/// The type borrows the three slices; it allocates nothing. On the piece `i`, with
/// `h = x_(i+1) - x_i`, `u = t - x_i` and `delta = (y_(i+1) - y_i)/h`:
///
/// ```text
/// c2 = (3 delta - 2 d_i - d_(i+1))/h,   c3 = (d_i + d_(i+1) - 2 delta)/(h h)
/// p(t) = y_i + u (d_i + u (c2 + u c3))
/// ```
///
/// Evaluation uses the equivalent normalized Hermite basis when dimensional
/// coefficients risk overflow or underflow. Derivatives divide successively by the
/// interval width, without forming its square. All arithmetic uses the caller's type.
/// The local form about `x_i` keeps its accuracy far from the origin. The piece of `t` is
/// given by [`find_interval`](crate::find_interval): at an interior knot the piece on the
/// right gives the second derivative.
///
/// ```
/// use ricemath_interp::{Extrapolate, PiecewiseCubic};
/// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
/// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
/// assert_eq!(c.value(1.0)?, 1.0);
/// assert_eq!(c.derivative(0.0)?, 1.0);
/// assert!(c.value(2.5).is_err());
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
/// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug)]
pub struct PiecewiseCubic<'a, T> {
    x: &'a [T],
    y: &'a [T],
    d: &'a [T],
    extrapolate: Extrapolate,
}

impl<'a, T: Float> PiecewiseCubic<'a, T> {
    /// Checks the knots `x` (at least 2, finite, strictly increasing), the values `y` and the
    /// slopes `d` (each of the length of `x`, finite), in this order.
    ///
    /// # Usage
    ///
    /// Build it once from knots, values and slopes (for example from
    /// [`akima_slopes`](crate::akima_slopes)), then evaluate many times. `x` is strictly
    /// increasing in any unit; `y` and `d` have its length; `d` is in `y` units per `x` unit.
    /// Use `f64` unless the data is `f32`. A common mistake is to pass slopes in other units.
    ///
    /// # Errors
    ///
    /// [`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::NotIncreasing`] for `x`;
    /// [`Error::LengthMismatch`], [`Error::NotFinite`] for `y`, then for `d`.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let c = PiecewiseCubic::new(&[0.0_f64, 1.0], &[0.0, 1.0], &[1.0, 1.0], Extrapolate::Error)?;
    /// assert_eq!(c.value(0.5)?, 0.5);
    /// assert!(PiecewiseCubic::new(&[0.0_f64], &[0.0], &[0.0], Extrapolate::Error).is_err());
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Call a slope function first, such as [`cubic_spline_slopes`](crate::cubic_spline_slopes),
    /// [`pchip_slopes`](crate::pchip_slopes) or [`akima_slopes`](crate::akima_slopes), to fill `d`.
    /// Then ask for values with [`value`](Self::value) or [`eval`](Self::eval). For a broken line
    /// use [`Linear::new`](crate::Linear::new). The form is the [cubic Hermite
    /// spline](https://en.wikipedia.org/wiki/Cubic_Hermite_spline).
    ///
    /// # See also
    ///
    /// - [`Linear::new`](crate::Linear::new): the broken-line form.
    /// - [`value`](Self::value): evaluates the curve.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubicnew`.
    pub fn new(
        x: &'a [T],
        y: &'a [T],
        d: &'a [T],
        extrapolate: Extrapolate,
    ) -> Result<Self, Error> {
        check_grid("x", x, 2)?;
        check_values("y", y, x.len())?;
        check_values("d", d, x.len())?;
        Ok(Self {
            x,
            y,
            d,
            extrapolate,
        })
    }

    /// The knots `x`.
    ///
    /// # Usage
    ///
    /// Use it to read back the grid, for example to find the valid range of `t`.
    /// Same unit as the `x` given to [`new`](Self::new).
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.knots(), &x[..]);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It returns what you gave to [`new`](Self::new). The batch function
    /// [`cubic_values_sorted`](crate::cubic_values_sorted) reads it.
    ///
    /// # See also
    ///
    /// - [`values`](Self::values): the values `y`.
    /// - [`slopes`](Self::slopes): the slopes `d`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubic-accessors`.
    #[must_use]
    pub fn knots(&self) -> &'a [T] {
        self.x
    }

    /// The values `y` at the knots.
    ///
    /// # Usage
    ///
    /// Use it to read back `y`, in the unit given to [`new`](Self::new). It does not
    /// evaluate the curve; use [`value`](Self::value) for that.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.values(), &y[..]);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It returns what you gave to [`new`](Self::new). The batch function
    /// [`cubic_values_sorted`](crate::cubic_values_sorted) reads it.
    ///
    /// # See also
    ///
    /// - [`knots`](Self::knots): the knots.
    /// - [`value`](Self::value): the curve at any `t`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubic-accessors`.
    #[must_use]
    pub fn values(&self) -> &'a [T] {
        self.y
    }

    /// The slopes `d` at the knots.
    ///
    /// # Usage
    ///
    /// Use it to read back `d`, in `y` units per `x` unit. For the slope at any `t`
    /// use [`derivative`](Self::derivative).
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.slopes(), &d[..]);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It returns the slopes that a function such as [`pchip_slopes`](crate::pchip_slopes) made and
    /// you gave to [`new`](Self::new).
    ///
    /// # See also
    ///
    /// - [`derivative`](Self::derivative): the slope at any `t`.
    /// - [`values`](Self::values): the values.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubic-accessors`.
    #[must_use]
    pub fn slopes(&self) -> &'a [T] {
        self.d
    }

    /// The rule for points outside the grid.
    ///
    /// # Usage
    ///
    /// Use it to check how points outside `[x_0, x_(n-1)]` are treated:
    /// [`Extrapolate::Error`] refuses them, [`Extrapolate::EndPiece`] continues the end piece.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.extrapolate(), Extrapolate::Error);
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
    /// - [`new`](Self::new): sets the rule.
    /// - [`eval`](Self::eval): applies the rule.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubic-accessors`.
    #[must_use]
    pub fn extrapolate(&self) -> Extrapolate {
        self.extrapolate
    }

    /// The value, the first derivative and the second derivative at `t`.
    ///
    /// # Usage
    ///
    /// Use it when you need all three results at one `t`; use [`value`](Self::value),
    /// [`derivative`](Self::derivative) or [`second_derivative`](Self::second_derivative)
    /// for one, and [`cubic_values_sorted`](crate::cubic_values_sorted) for many sorted
    /// points. `t` has the unit of the knots and lies in `[x_0, x_(n-1)]` unless the rule
    /// is [`Extrapolate::EndPiece`]. A common mistake is a `t` just outside the grid.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"t"`) when `t` is not finite; [`Error::OutsideGrid`]
    /// when `t` is outside `[x_0, x_(n-1)]` and the rule is [`Extrapolate::Error`];
    /// [`Error::OutOfRange`] (name `"value"`) when one of the three results is not finite.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.eval(1.0)?, [1.0, 0.0, -4.0]);
    /// assert!(c.eval(2.5).is_err());
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Use [`value`](Self::value), [`derivative`](Self::derivative) or
    /// [`second_derivative`](Self::second_derivative) when you need one number, and
    /// [`cubic_values_sorted`](crate::cubic_values_sorted) for many sorted points. The curve is a
    /// [cubic Hermite spline](https://en.wikipedia.org/wiki/Cubic_Hermite_spline).
    ///
    /// # See also
    ///
    /// - [`value`](Self::value): the value only.
    /// - [`derivative`](Self::derivative): the first derivative only.
    /// - [`second_derivative`](Self::second_derivative): the second derivative only.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubiceval`.
    pub fn eval(&self, t: T) -> Result<[T; 3], Error> {
        let i = locate("t", self.x, t, self.extrapolate)?;
        let [v, v1, v2] = hermite_local(
            [*get(self.x, i)?, *get(self.x, i + 1)?],
            [*get(self.y, i)?, *get(self.y, i + 1)?],
            [*get(self.d, i)?, *get(self.d, i + 1)?],
            t,
        );
        Ok([
            finite("value", v)?,
            finite("value", v1)?,
            finite("value", v2)?,
        ])
    }

    /// The value at `t`. The errors are those of [`eval`](Self::eval).
    ///
    /// # Usage
    ///
    /// Use it for the curve's value at one `t`. For many sorted points use
    /// [`cubic_values_sorted`](crate::cubic_values_sorted). `t` has the unit of the knots.
    /// A `t` outside the grid is an error under [`Extrapolate::Error`].
    ///
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.value(1.0)?, 1.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Build the curve with [`PiecewiseCubic::new`](crate::PiecewiseCubic::new) from slopes of a
    /// slope function such as [`pchip_slopes`](crate::pchip_slopes). Use [`eval`](Self::eval) for
    /// the value and the derivatives together. For a broken line see
    /// [`Linear::value`](crate::Linear::value). The curve is a [cubic Hermite
    /// spline](https://en.wikipedia.org/wiki/Cubic_Hermite_spline).
    ///
    /// # See also
    ///
    /// - [`eval`](Self::eval): value and both derivatives.
    /// - [`cubic_values_sorted`](crate::cubic_values_sorted): the batch form.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubicvalue`.
    pub fn value(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[0])
    }

    /// The first derivative at `t`. The errors are those of [`eval`](Self::eval).
    ///
    /// # Usage
    ///
    /// Use it for the slope at one `t`, in `y` units per `x` unit. At an interior knot
    /// it equals the stored slope `d_i`.
    ///
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.derivative(0.0)?, 1.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It is the second number of [`eval`](Self::eval). For the bend use
    /// [`second_derivative`](Self::second_derivative). The result is the
    /// [derivative](https://en.wikipedia.org/wiki/Derivative) of the cubic of the piece.
    ///
    /// # See also
    ///
    /// - [`eval`](Self::eval): value and both derivatives.
    /// - [`second_derivative`](Self::second_derivative): the curvature.
    /// - [`slopes`](Self::slopes): the stored knot slopes.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubicderivative`.
    pub fn derivative(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[1])
    }

    /// The second derivative at `t` (at an interior knot: of the piece on the right). The
    /// errors are those of [`eval`](Self::eval).
    ///
    /// # Usage
    ///
    /// Use it for the curvature at one `t`, in `y` units per `x` unit squared. The slopes
    /// are continuous across knots but the second derivative jumps there.
    ///
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert_eq!(c.second_derivative(1.0)?, -4.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It is the third number of [`eval`](Self::eval). The slope from
    /// [`derivative`](Self::derivative) is continuous across knots, but this number jumps there.
    /// The result is the [second derivative](https://en.wikipedia.org/wiki/Second_derivative) of
    /// the cubic of the piece.
    ///
    /// # See also
    ///
    /// - [`eval`](Self::eval): value and both derivatives.
    /// - [`derivative`](Self::derivative): the first derivative.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubicsecond_derivative`.
    pub fn second_derivative(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[2])
    }

    /// The integral from `a` to `b`; `b < a` gives the negative of the integral from `b` to
    /// `a`.
    ///
    /// The sum: the part of the piece of `a` from `a` to its right end, the whole pieces
    /// between (each `h (y_i + y_(i+1))/2 + h h (d_i - d_(i+1))/12`), and the part of the piece
    /// of `b` from its left end to `b`. A part is the antiderivative of the local cubic in
    /// Horner form, `u (y_i + u (d_i/2 + u (c2/3 + u c3/4)))`.
    ///
    /// # Usage
    ///
    /// Use it for the area under the curve between two limits, in `y` units times `x` units.
    /// Swapping the limits changes the sign; it is not an error. Limits outside the grid are
    /// an error under [`Extrapolate::Error`]. A common mistake is a unit mix-up between
    /// `x` and `y`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"a"`, then `"b"`) when a limit is not finite;
    /// [`Error::OutsideGrid`] when a limit is outside the grid and the rule is
    /// [`Extrapolate::Error`]; [`Error::OutOfRange`] (name `"value"`) when the result is not
    /// finite.
    ///
    /// # Number type (D45)
    ///
    /// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
    /// so nothing is computed in `f64` and rounded once to `f32`.
    ///
    /// # Citation
    /// - source: `Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB, chapter on interpolation); the cubic Hermite form`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::{Extrapolate, PiecewiseCubic};
    /// let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    /// let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    /// assert!((c.integral(0.0, 2.0)? - 7.0 / 6.0).abs() < 1e-12);
    /// assert_eq!(c.integral(2.0, 0.0)?, -c.integral(0.0, 2.0)?);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It is the inverse of [`derivative`](Self::derivative), up to a constant. For the area under
    /// a broken line use [`Linear::integral`](crate::Linear::integral). The result is the
    /// [integral](https://en.wikipedia.org/wiki/Integral) of the cubic pieces.
    ///
    /// # See also
    ///
    /// - [`value`](Self::value): the curve itself.
    /// - [`derivative`](Self::derivative): the inverse operation, up to a constant.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/cubic.md#piecewisecubicintegral`.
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
        let ia = crate::grid::find_interval(self.x, a);
        let ib = crate::grid::find_interval(self.x, b);
        if ia == ib {
            return Ok(
                self.part(ia, b - *get(self.x, ia)?)? - self.part(ia, a - *get(self.x, ia)?)?
            );
        }
        let mut total = self.full(ia)? - self.part(ia, a - *get(self.x, ia)?)?;
        for i in ia + 1..ib {
            total += self.full(i)?;
        }
        Ok(total + self.part(ib, b - *get(self.x, ib)?)?)
    }

    /// The integral of piece `i` from `x_i` to `x_i + u`.
    fn part(&self, i: usize, u: T) -> Result<T, Error> {
        let (y0, d0, d1) = (*get(self.y, i)?, *get(self.d, i)?, *get(self.d, i + 1)?);
        let h = *get(self.x, i + 1)? - *get(self.x, i)?;
        let delta = (*get(self.y, i + 1)? - y0) / h;
        let c2 = (T::THREE * delta - T::TWO * d0 - d1) / h;
        let c3 = (d0 + d1 - T::TWO * delta) / (h * h);
        let four = T::TWO + T::TWO;
        Ok(u * (y0 + u * (d0 / T::TWO + u * (c2 / T::THREE + u * c3 / four))))
    }

    /// The integral of the whole piece `i`.
    fn full(&self, i: usize) -> Result<T, Error> {
        let h = *get(self.x, i + 1)? - *get(self.x, i)?;
        let twelve = T::from_u32(12);
        Ok(h * (*get(self.y, i)? + *get(self.y, i + 1)?) / T::TWO
            + h * h * (*get(self.d, i)? - *get(self.d, i + 1)?) / twelve)
    }
}

/// The value, first and second derivative at `t` of the cubic on `[x[0], x[1]]` with the
/// values `y` and the slopes `d` at its ends (the local form of [`PiecewiseCubic`]). `t` may
/// be outside the piece. The bicubic row uses it along each axis.
pub(crate) fn hermite_local<T: Float>(x: [T; 2], y: [T; 2], d: [T; 2], t: T) -> [T; 3] {
    let h = x[1] - x[0];
    let u = t - x[0];
    let delta = (y[1] - y[0]) / h;
    let n2 = T::THREE * delta - T::TWO * d[0] - d[1];
    let n3 = d[0] + d[1] - T::TWO * delta;
    let c2 = n2 / h;
    let c3 = n3 / (h * h);
    // Dimensional coefficients can overflow or lose significant terms to
    // underflow even when the requested value and derivatives are finite.
    let square = h * h;
    if !square.is_finite()
        || square < T::MIN_POSITIVE
        || (y[1] != y[0] && delta.abs() < T::MIN_POSITIVE)
        || !c2.is_finite()
        || !c3.is_finite()
        || (n2 != T::ZERO && c2.abs() < T::MIN_POSITIVE)
        || (n3 != T::ZERO && c3.abs() < T::MIN_POSITIVE)
    {
        return hermite_normalized(x, y, d, t);
    }
    let six = T::THREE + T::THREE;
    [
        y[0] + u * (d[0] + u * (c2 + u * c3)),
        d[0] + u * (T::TWO * c2 + T::THREE * c3 * u),
        T::TWO * c2 + six * c3 * u,
    ]
}

// The Hermite basis in s = (t - x0)/h. Form values in value units and
// divide derivatives successively by h; never form h squared or cubed.
fn hermite_normalized<T: Float>(x: [T; 2], y: [T; 2], d: [T; 2], t: T) -> [T; 3] {
    let h = x[1] - x[0];
    let (width, s, factor) = if h.is_finite() {
        (h, (t - x[0]) / h, T::ONE)
    } else {
        // Finite endpoints may have a difference larger than MAX.
        let half_width = x[1] * T::HALF - x[0] * T::HALF;
        (
            half_width,
            (t * T::HALF - x[0] * T::HALF) / half_width,
            T::TWO,
        )
    };
    let r = T::ONE - s;
    let six = T::THREE + T::THREE;
    let four = T::TWO + T::TWO;
    let difference = y[1] - y[0];
    let (base, delta) = if difference.is_finite() {
        (
            y[0] + s * s * (T::THREE - T::TWO * s) * difference,
            difference / width / factor,
        )
    } else {
        // Weight before adding opposite large values; divide before differencing
        // for their secant, whose magnitude may still be representable.
        (
            (T::ONE + T::TWO * s) * r * r * y[0] + s * s * (T::THREE - T::TWO * s) * y[1],
            y[1] / width / factor - y[0] / width / factor,
        )
    };
    let v = base + ((s * r * r * width) * d[0] - (s * s * r * width) * d[1]) * factor;
    let v1 = six * s * r * delta
        + r * (T::ONE - T::THREE * s) * d[0]
        + s * (T::THREE * s - T::TWO) * d[1];
    let curvature =
        six * (T::ONE - T::TWO * s) * delta + (six * s - four) * d[0] + (six * s - T::TWO) * d[1];
    let v2 = if curvature.is_finite() {
        curvature / width / factor
    } else {
        // A wide interval can make the curvature finite even when its
        // numerator overflows. Scale each slope before applying its weight.
        six * (T::ONE - T::TWO * s) * (delta / width / factor)
            + (six * s - four) * (d[0] / width / factor)
            + (six * s - T::TWO) * (d[1] / width / factor)
    };
    [v, v1, v2]
}

#[cfg(test)]
mod tests {
    use super::{PiecewiseCubic, hermite_local};
    use crate::error::Error;
    use crate::grid::Extrapolate;

    #[test]
    fn local_form_of_a_cubic() {
        // p(t) = t^3 on [1, 2]: values 1, 8; slopes 3, 12
        let r = hermite_local([1.0_f64, 2.0], [1.0, 8.0], [3.0, 12.0], 1.5);
        assert_eq!(r, [3.375, 6.75, 9.0]);
        let r = hermite_local([1.0_f32, 2.0], [1.0, 8.0], [3.0, 12.0], 3.0);
        assert_eq!(r, [27.0, 27.0, 18.0]);
    }

    #[test]
    fn checks_and_rules() {
        let x = [0.0_f64, 1.0, 2.0];
        let y = [0.0, 1.0, 0.0];
        assert_eq!(
            PiecewiseCubic::new(&x, &y, &[0.0, 0.0], Extrapolate::Error).err(),
            Some(Error::LengthMismatch {
                name: "d",
                expected: 3,
                got: 2
            })
        );
        let c = PiecewiseCubic::new(&x, &y, &[0.0; 3], Extrapolate::Error).unwrap();
        assert_eq!(c.integral(-1.0, 1.0), Err(Error::OutsideGrid));
        assert!(matches!(
            c.integral(f64::NAN, 1.0),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            c.integral(0.0, f64::NAN),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert_eq!(c.integral(0.5, 0.5), Ok(0.0));
    }
}
