//! The grid checks, the interval search and the rule for points outside the grid.
//!
//! Design points I4 and I5 (`PLAN.md`). Every method calls [`check_grid`] and
//! [`check_values`] in the order of its parameters, so the first bad input names the error.

use crate::error::{Error, check_point};
use crate::float::Float;

/// What a function does with a point outside `[x_0, x_(n-1)]`.
///
/// # Citation
/// - source: `no formula: the input rules of PLAN.md`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Extrapolate {
    /// Return [`Error::OutsideGrid`].
    #[default]
    Error,
    /// Continue the polynomial of the end piece (the first piece to the left of `x_0`, the
    /// last piece to the right of `x_(n-1)`).
    EndPiece,
}

/// Checks a grid of knots: at least `min_points` points, every point finite, strictly
/// increasing.
///
/// The checks run in this order: the count ([`Error::TooFewPoints`]); then for each index
/// from 0: the point is finite ([`Error::NotFinite`]) and greater than the point before it
/// ([`Error::NotIncreasing`]). `name` names the grid in the error.
///
/// # Usage
///
/// Use it to validate knots (abscissae) before your own piecewise code; the crate's methods
/// already call it. For values at the knots use [`check_values`].
/// `x` is in any one unit; `min_points` is the smallest count your method accepts (2 for the
/// 1-D methods, 3 for the periodic spline).
/// Common mistakes: repeated or descending knots; knots distinct in `f64` that become equal
/// when rounded to `f32`.
///
/// # Errors
///
/// - [`Error::TooFewPoints`]: `x.len() < min_points`.
/// - [`Error::NotFinite`]: a knot is NaN or infinite.
/// - [`Error::NotIncreasing`]: a knot is not greater than the knot before it.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `no formula: the input rules of PLAN.md`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{Error, check_grid};
/// assert_eq!(check_grid("x", &[0.0_f64, 1.0, 3.0], 2), Ok(()));
/// assert_eq!(
///     check_grid("x", &[0.0_f64, 1.0, 1.0], 2),
///     Err(Error::NotIncreasing { name: "x", index: 2 })
/// );
/// ```
///
/// # How it fits
///
/// Call it on data from a file or a user before your own piecewise code. Pair it with
/// [`check_values`] for the values and with [`find_interval`] when the knots are good.
/// [`Linear::new`](crate::Linear::new) and [`PiecewiseCubic::new`](crate::PiecewiseCubic::new) call
/// it for you.
///
/// # See also
///
/// - [`check_values`]: length and finiteness of the values on a grid.
/// - [`find_interval`]: the piece of a point on a checked grid.
///
/// # References
///
/// - Method: `docs/methods/grid.md#check_grid`.
pub fn check_grid<T: Float>(name: &'static str, x: &[T], min_points: usize) -> Result<(), Error> {
    if x.len() < min_points {
        return Err(Error::TooFewPoints {
            name,
            count: x.len(),
            needed: min_points,
        });
    }
    for (i, &v) in x.iter().enumerate() {
        if !v.is_finite() {
            return Err(Error::NotFinite { name, index: i });
        }
        // both points are finite here, so `<=` is the negation of `>`
        if i > 0 && v <= *get(x, i - 1)? {
            return Err(Error::NotIncreasing { name, index: i });
        }
    }
    Ok(())
}

/// Checks a slice of values: its length is `len` and every value is finite.
///
/// # Usage
///
/// Use it for the values (or slopes) given at the knots; for the knots themselves use
/// [`check_grid`], which also requires increasing order.
/// `v` is in any one unit and need not be ordered; `len` is the number of knots.
/// Common mistake: passing a buffer longer than the grid (the length must match exactly).
///
/// # Errors
///
/// - [`Error::LengthMismatch`] (checked first): `v.len() != len`.
/// - [`Error::NotFinite`]: a value is NaN or infinite (the first such index).
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `no formula: the input rules of PLAN.md`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{Error, check_values};
/// assert_eq!(check_values("y", &[20.0_f64, 18.5, 21.0], 3), Ok(()));
/// assert_eq!(
///     check_values("y", &[20.0_f64, f64::NAN], 2),
///     Err(Error::NotFinite { name: "y", index: 1 })
/// );
/// ```
///
/// # How it fits
///
/// Use it for the values or the slopes at the knots. Use [`check_grid`] for the knots.
/// [`Linear::new`](crate::Linear::new) and [`PiecewiseCubic::new`](crate::PiecewiseCubic::new) call
/// it for you.
///
/// # See also
///
/// - [`check_grid`]: the checks of the knots.
///
/// # References
///
/// - Method: `docs/methods/grid.md#check_values`.
pub fn check_values<T: Float>(name: &'static str, v: &[T], len: usize) -> Result<(), Error> {
    if v.len() != len {
        return Err(Error::LengthMismatch {
            name,
            expected: len,
            got: v.len(),
        });
    }
    match v.iter().position(|q| !q.is_finite()) {
        Some(index) => Err(Error::NotFinite { name, index }),
        None => Ok(()),
    }
}

/// The index `i` of the piece `[x_i, x_(i+1)]` that holds `t`, by binary search.
///
/// The rule: `x_i <= t < x_(i+1)` gives `i`, so an interior knot belongs to the piece on its
/// right. `t >= x_(n-1)` gives `n - 2` (the last knot belongs to the last piece) and
/// `t < x_0` gives 0. The grid must have at least 2 points and be increasing (checked by
/// [`check_grid`]); a shorter grid gives 0. A NaN `t` gives 0.
///
/// # Usage
///
/// Use it to pick the piece in your own evaluation code; to get an interpolated value use
/// [`Linear`](crate::Linear) or [`PiecewiseCubic`](crate::PiecewiseCubic), which call it.
/// `x` and `t` share one unit. The function does not check the grid and cannot fail.
/// Common mistakes: passing an unchecked or unsorted grid; reading index 0 as proof that
/// `t` is inside the grid (points outside and NaN also get an end index).
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used,
/// so nothing is computed in `f64` and rounded once to `f32`.
///
/// # Citation
/// - source: `binary search (textbook)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::find_interval;
/// let x = [0.0_f64, 1.0, 2.0, 4.0];
/// assert_eq!(find_interval(&x, 1.0), 1);
/// assert_eq!(find_interval(&x, 0.5), 0);
/// assert_eq!(find_interval(&x, 4.0), 2);
/// assert_eq!(find_interval(&x, 9.0), 2);
/// assert_eq!(find_interval(&x, -9.0), 0);
/// ```
///
/// # How it fits
///
/// Call [`check_grid`] first. [`Linear`](crate::Linear) and
/// [`PiecewiseCubic`](crate::PiecewiseCubic) call this function inside their evaluators. The method
/// is a [binary search](https://en.wikipedia.org/wiki/Binary_search_algorithm).
///
/// # See also
///
/// - [`check_grid`]: validates the grid first.
/// - [`Extrapolate`]: the rule for points outside the grid in the evaluators.
///
/// # References
///
/// - Method: `docs/methods/grid.md#find_interval`.
pub fn find_interval<T: Float>(x: &[T], t: T) -> usize {
    let n = x.len();
    if n < 2 || x.first().is_some_and(|&first| t < first) {
        return 0;
    }
    if x.last().is_some_and(|&last| t >= last) {
        return n - 2;
    }
    let (mut lo, mut hi) = (0, n - 1);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if x.get(mid).is_some_and(|&value| value <= t) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// The piece of a point after the checks of a point: `t` finite ([`Error::InvalidInput`]
/// with `name`), inside `[x_0, x_(n-1)]` unless the rule is [`Extrapolate::EndPiece`]
/// ([`Error::OutsideGrid`]).
pub(crate) fn locate<T: Float>(
    name: &'static str,
    x: &[T],
    t: T,
    extrapolate: Extrapolate,
) -> Result<usize, Error> {
    check_point(name, t)?;
    if extrapolate == Extrapolate::Error && (t < *get(x, 0)? || t > *get(x, x.len() - 1)?) {
        return Err(Error::OutsideGrid);
    }
    Ok(find_interval(x, t))
}

// Bounds failures here indicate an inconsistent internal index after input validation.
// Keep them fallible so malformed indices cannot cause a panic.
pub(crate) fn get<T, I: core::slice::SliceIndex<[T]>>(
    values: &[T],
    index: I,
) -> Result<&I::Output, Error> {
    values.get(index).ok_or(Error::InvalidInput {
        name: "index",
        reason: "outside validated slice",
    })
}

pub(crate) fn get_mut<T, I: core::slice::SliceIndex<[T]>>(
    values: &mut [T],
    index: I,
) -> Result<&mut I::Output, Error> {
    values.get_mut(index).ok_or(Error::InvalidInput {
        name: "index",
        reason: "outside validated slice",
    })
}

#[rustfmt::skip]
#[path = "generated/grid.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{Extrapolate, check_grid, check_values, find_interval, locate};
    use crate::error::Error;

    #[test]
    fn checked_access_rejects_invalid_indices_and_ranges() {
        let mut values = [1_u32, 2];
        assert_eq!(super::get(&values, 1), Ok(&2));
        assert_eq!(super::get(&values, ..2), Ok(values.as_slice()));
        assert!(super::get(&values, 2).is_err());
        assert!(super::get(&values, ..3).is_err());
        assert!(super::get_mut(&mut values, 2).is_err());
        assert!(super::get_mut(&mut values, ..3).is_err());
        assert_eq!(values, [1, 2]);
        *super::get_mut(&mut values, 1).unwrap() = 3;
        assert_eq!(values, [1, 3]);
    }

    #[test]
    fn grid_checks_in_order() {
        assert_eq!(
            check_grid("x", &[1.0_f64], 2),
            Err(Error::TooFewPoints {
                name: "x",
                count: 1,
                needed: 2
            })
        );
        assert_eq!(
            check_grid("x", &[0.0_f64, f64::NAN, 0.0], 2),
            Err(Error::NotFinite {
                name: "x",
                index: 1
            })
        );
        assert_eq!(
            check_grid("y", &[0.0_f32, 2.0, 1.0], 2),
            Err(Error::NotIncreasing {
                name: "y",
                index: 2
            })
        );
        assert_eq!(check_grid("x", &[-1.0_f32, 0.0, 1e30], 3), Ok(()));
        assert_eq!(
            check_values("y", &[1.0_f64, 2.0], 3),
            Err(Error::LengthMismatch {
                name: "y",
                expected: 3,
                got: 2
            })
        );
        assert_eq!(
            check_values("y", &[1.0_f64, f64::INFINITY], 2),
            Err(Error::NotFinite {
                name: "y",
                index: 1
            })
        );
    }

    #[test]
    fn interval_rule() {
        let x = [0.0_f32, 0.5, 1.0, 3.0, 3.5];
        let want = [
            (-1.0, 0),
            (0.0, 0),
            (0.25, 0),
            (0.5, 1),
            (0.75, 1),
            (1.0, 2),
            (2.9, 2),
            (3.0, 3),
            (3.5, 3),
            (8.0, 3),
        ];
        for (t, i) in want {
            assert_eq!(find_interval(&x, t), i, "t = {t}");
        }
        assert_eq!(find_interval(&x, f32::NAN), 0);
        assert_eq!(find_interval(&[1.0_f64], 2.0), 0);
        // every piece of a long grid
        let g: [f64; 9] = core::array::from_fn(|i| f64::from(u32::try_from(i * i).unwrap()));
        for i in 0..8 {
            assert_eq!(find_interval(&g, g[i]), i);
            assert_eq!(find_interval(&g, f64::midpoint(g[i], g[i + 1])), i);
        }
    }

    #[test]
    fn outside_rule() {
        let x = [0.0_f64, 1.0, 2.0];
        assert_eq!(locate("t", &x, 2.0, Extrapolate::Error), Ok(1));
        assert_eq!(
            locate("t", &x, 2.5, Extrapolate::Error),
            Err(Error::OutsideGrid)
        );
        assert_eq!(locate("t", &x, -0.5, Extrapolate::EndPiece), Ok(0));
        assert!(matches!(
            locate("t", &x, f64::INFINITY, Extrapolate::EndPiece),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert_eq!(Extrapolate::default(), Extrapolate::Error);
    }
}
