//! The cubic spline slopes with the end conditions not-a-knot, natural, clamped and second
//! derivative given.
//!
//! Status: planned. Row `CUBIC-SPLINE-SLOPES-FOUR-END-CONDITIONS` writes the function of this
//! module and its test file `tests/spline.rs`, and sets `status: implemented` in the spec file
//! named below. The type [`EndCondition`] is complete in the seed: keep it as it is.
//!
//! Item to write (keep the signature exactly; the spec file holds the equations and the
//! routes):
//!
//! ```text
//! pub fn cubic_spline_slopes<T: Float>(
//!     x: &[T],
//!     y: &[T],
//!     end: EndCondition<T>,
//!     work: &mut [T],
//!     d: &mut [T],
//! ) -> Result<(), Error>
//! ```
//!
//! | Item | Spec | Fixture items |
//! |---|---|---|
//! | `cubic_spline_slopes` | `spec/cubic_spline_slopes.yaml` | `spline_not_a_knot`, `spline_natural`, `spline_clamped`, `spline_second` |
//!
//! Input checks, in this order (helpers of `crate::grid` and `crate::error`):
//! `check_grid("x", x, 2)`; `check_values("y", y, n)`; the end values of `Clamped` and
//! `SecondDerivative` are finite, else `Error::InvalidInput` with the name `"end"`;
//! `d.len() == n`, else `Error::LengthMismatch` with the name `"d"`; `work.len() >= n`, else
//! `Error::BufferTooShort` with the name `"work"`. After the solve: a slope that is not
//! finite gives `Error::OutOfRange` with the name `"d"` (`crate::error::all_finite`).
//!
//! How: the slopes `d_i` solve a tridiagonal system (design point I7 of `PLAN.md`): for each
//! interior knot `h_i d_(i-1) + 2 (h_(i-1) + h_i) d_i + h_(i-1) d_(i+1) = 3 (h_i s_(i-1) +
//! h_(i-1) s_i)` with `h_i = x_(i+1) - x_i` and `s_i = (y_(i+1) - y_i)/h_i`, and the two end
//! rows of the spec. Solve it with the Thomas algorithm without pivots: the modified
//! super-diagonal in `work[..n]`, the right side and then the solution in `d`. not-a-knot with
//! 2 points gives the line, with 3 points the parabola through the points (the formula of
//! the spec); with 4 or more points its end rows are the scaled forms of the spec (no
//! product `h h s` that can overflow in `f32`). No allocation.
//!
//! The same calculation in Python: `spline_rows`, `thomas`, `spline_float` and `nak_small`
//! in `tools/oracle/methods.py` (read it, do not change it). Keep its order of operations:
//! the tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook numerical analysis; no source text was read (`read: none`). See the spec.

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
