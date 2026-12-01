//! The piecewise cubic in Hermite form: knots, values and slopes, with the value, the first
//! and second derivative and the definite integral.
//!
//! Design point I6 (`PLAN.md`). Every 1-D cubic method of the crate (the cubic splines,
//! PCHIP, Akima, makima) computes only the slopes `d_i` at the knots; this type evaluates the
//! curve. The same calculation in Python: `hermite_local`, `hermite_antiderivative`,
//! `hermite_full` and `hermite_integral` in `tools/oracle/methods.py`.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::error::{Error, finite};
use crate::float::Float;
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
    /// # Errors
    ///
    /// [`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::NotIncreasing`] for `x`;
    /// [`Error::LengthMismatch`], [`Error::NotFinite`] for `y`, then for `d`.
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
    #[must_use]
    pub fn knots(&self) -> &'a [T] {
        self.x
    }

    /// The values `y` at the knots.
    #[must_use]
    pub fn values(&self) -> &'a [T] {
        self.y
    }

    /// The slopes `d` at the knots.
    #[must_use]
    pub fn slopes(&self) -> &'a [T] {
        self.d
    }

    /// The rule for points outside the grid.
    #[must_use]
    pub fn extrapolate(&self) -> Extrapolate {
        self.extrapolate
    }

    /// The value, the first derivative and the second derivative at `t`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"t"`) when `t` is not finite; [`Error::OutsideGrid`]
    /// when `t` is outside `[x_0, x_(n-1)]` and the rule is [`Extrapolate::Error`];
    /// [`Error::OutOfRange`] (name `"value"`) when one of the three results is not finite.
    pub fn eval(&self, t: T) -> Result<[T; 3], Error> {
        let i = locate("t", self.x, t, self.extrapolate)?;
        let [v, v1, v2] = hermite_local(
            [self.x[i], self.x[i + 1]],
            [self.y[i], self.y[i + 1]],
            [self.d[i], self.d[i + 1]],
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
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
    pub fn value(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[0])
    }

    /// The first derivative at `t`. The errors are those of [`eval`](Self::eval).
    ///
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
    pub fn derivative(&self, t: T) -> Result<T, Error> {
        self.eval(t).map(|r| r[1])
    }

    /// The second derivative at `t` (at an interior knot: of the piece on the right). The
    /// errors are those of [`eval`](Self::eval).
    ///
    /// # Errors
    ///
    /// As [`eval`](Self::eval).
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
        let ia = crate::grid::find_interval(self.x, a);
        let ib = crate::grid::find_interval(self.x, b);
        if ia == ib {
            return self.part(ia, b - self.x[ia]) - self.part(ia, a - self.x[ia]);
        }
        let mut total = self.full(ia) - self.part(ia, a - self.x[ia]);
        for i in ia + 1..ib {
            total += self.full(i);
        }
        total + self.part(ib, b - self.x[ib])
    }

    /// The integral of piece `i` from `x_i` to `x_i + u`.
    fn part(&self, i: usize, u: T) -> T {
        let (y0, d0, d1) = (self.y[i], self.d[i], self.d[i + 1]);
        let h = self.x[i + 1] - self.x[i];
        let delta = (self.y[i + 1] - y0) / h;
        let c2 = (T::THREE * delta - T::TWO * d0 - d1) / h;
        let c3 = (d0 + d1 - T::TWO * delta) / (h * h);
        let four = T::TWO + T::TWO;
        u * (y0 + u * (d0 / T::TWO + u * (c2 / T::THREE + u * c3 / four)))
    }

    /// The integral of the whole piece `i`.
    fn full(&self, i: usize) -> T {
        let h = self.x[i + 1] - self.x[i];
        let twelve = T::from_u32(12);
        h * (self.y[i] + self.y[i + 1]) / T::TWO + h * h * (self.d[i] - self.d[i + 1]) / twelve
    }
}

/// The value, first and second derivative at `t` of the cubic on `[x[0], x[1]]` with the
/// values `y` and the slopes `d` at its ends (the local form of [`PiecewiseCubic`]). `t` may
/// be outside the piece. The bicubic row uses it along each axis.
pub(crate) fn hermite_local<T: Float>(x: [T; 2], y: [T; 2], d: [T; 2], t: T) -> [T; 3] {
    let h = x[1] - x[0];
    let u = t - x[0];
    let delta = (y[1] - y[0]) / h;
    let c2 = (T::THREE * delta - T::TWO * d[0] - d[1]) / h;
    let c3 = (d[0] + d[1] - T::TWO * delta) / (h * h);
    let six = T::THREE + T::THREE;
    [
        y[0] + u * (d[0] + u * (c2 + u * c3)),
        d[0] + u * (T::TWO * c2 + T::THREE * c3 * u),
        T::TWO * c2 + six * c3 * u,
    ]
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
