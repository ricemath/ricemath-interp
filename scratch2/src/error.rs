//! The error type of every function, and the shared result checks.
//!
//! Design point I3 (`PLAN.md`). The checks of the knots and the values are in `crate::grid`.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// # Citation
/// - source: `no formula: the shared API of the crate (no spec in spec/)`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A grid has fewer points than the method needs.
    TooFewPoints {
        /// The name of the grid (`"x"` or `"y"`).
        name: &'static str,
        /// The number of points given.
        count: usize,
        /// The smallest number of points that the method accepts.
        needed: usize,
    },
    /// A grid is not strictly increasing: `grid[index]` is not greater than `grid[index - 1]`.
    NotIncreasing {
        /// The name of the grid (`"x"` or `"y"`).
        name: &'static str,
        /// The index of the first point that is not greater than the point before it.
        index: usize,
    },
    /// An input value is NaN or infinite.
    NotFinite {
        /// The name of the slice (`"x"`, `"y"`, `"z"`, `"d"`).
        name: &'static str,
        /// The index of the first value that is not finite.
        index: usize,
    },
    /// A slice does not have the length that the grid needs.
    LengthMismatch {
        /// The name of the slice (`"y"`, `"z"`, `"d"`, `"slopes"`).
        name: &'static str,
        /// The length that the grid needs.
        expected: usize,
        /// The length given.
        got: usize,
    },
    /// A work slice is shorter than the routine needs.
    BufferTooShort {
        /// The name of the slice (`"work"`).
        name: &'static str,
        /// The smallest length that the routine accepts.
        needed: usize,
        /// The length given.
        got: usize,
    },
    /// An input is not valid: an end value or a point that is not finite, or periodic data
    /// whose first and last values differ.
    InvalidInput {
        /// The name of the input (`"t"`, `"a"`, `"b"`, `"p"`, `"end"`, `"y"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// Two points of a scattered data set are equal: point `second` has the same coordinates as
    /// point `first` (`first < second`).
    DuplicatePoints {
        /// The index of the first of the two points.
        first: usize,
        /// The index of the later point that equals it.
        second: usize,
    },
    /// The linear system of a fit is so badly conditioned that the result would have no
    /// reliable digit. `log10_estimate` is the whole part of the decimal logarithm of the
    /// condition number estimate (`u32::MAX` when the matrix is singular).
    IllConditioned {
        /// The decimal order of the condition number estimate (the ratio of the largest to the
        /// smallest pivot).
        log10_estimate: u32,
    },
    /// A point is outside the grid and the extrapolation rule is [`Extrapolate::Error`].
    ///
    /// [`Extrapolate::Error`]: crate::Extrapolate::Error
    OutsideGrid,
    /// The inputs are valid, but a computed slope or result is not finite in the float type.
    OutOfRange {
        /// What is out of range (`"d"`, `"value"`, `"slopes"`).
        name: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewPoints {
                name,
                count,
                needed,
            } => write!(f, "grid {name} has {count} points, needs at least {needed}"),
            Self::NotIncreasing { name, index } => {
                write!(f, "grid {name} is not strictly increasing at index {index}")
            }
            Self::NotFinite { name, index } => write!(f, "{name}[{index}] is not finite"),
            Self::LengthMismatch {
                name,
                expected,
                got,
            } => write!(f, "{name} has length {got}, expected {expected}"),
            Self::BufferTooShort { name, needed, got } => {
                write!(f, "{name} has length {got}, needs at least {needed}")
            }
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::DuplicatePoints { first, second } => {
                write!(f, "point {second} equals point {first}")
            }
            Self::IllConditioned { log10_estimate } => {
                write!(
                    f,
                    "the system is ill-conditioned (condition estimate 1e{log10_estimate})"
                )
            }
            Self::OutsideGrid => write!(f, "the point is outside the grid"),
            Self::OutOfRange { name } => {
                write!(f, "{name} is out of the range of the float type")
            }
        }
    }
}

impl core::error::Error for Error {}

/// Returns `v` when it is finite, else [`Error::OutOfRange`] with `name`.
pub(crate) fn finite<T: Float>(name: &'static str, v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::OutOfRange { name })
    }
}

/// Checks that every value of `v` is finite, else [`Error::OutOfRange`] with `name`.
pub(crate) fn all_finite<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.iter().all(|q| q.is_finite()) {
        Ok(())
    } else {
        Err(Error::OutOfRange { name })
    }
}

/// Checks that a point is finite, else [`Error::InvalidInput`] with `name`.
pub(crate) fn check_point<T: Float>(name: &'static str, t: T) -> Result<(), Error> {
    if t.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, all_finite, check_point, finite};

    #[test]
    fn checks() {
        assert_eq!(finite("value", 2.0_f64), Ok(2.0));
        assert_eq!(
            finite("value", f32::INFINITY),
            Err(Error::OutOfRange { name: "value" })
        );
        assert!(all_finite("d", &[1.0_f64, -2.0]).is_ok());
        assert!(all_finite("d", &[1.0_f32, f32::NAN]).is_err());
        assert!(check_point("t", -3.0_f64).is_ok());
        assert!(matches!(
            check_point("t", f64::NAN),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let cases = [
            (
                Error::TooFewPoints {
                    name: "x",
                    count: 1,
                    needed: 2,
                },
                "grid x has 1 points, needs at least 2",
            ),
            (
                Error::NotIncreasing {
                    name: "y",
                    index: 3,
                },
                "grid y is not strictly increasing at index 3",
            ),
            (
                Error::NotFinite {
                    name: "z",
                    index: 4,
                },
                "z[4] is not finite",
            ),
            (
                Error::LengthMismatch {
                    name: "d",
                    expected: 5,
                    got: 4,
                },
                "d has length 4, expected 5",
            ),
            (
                Error::BufferTooShort {
                    name: "work",
                    needed: 8,
                    got: 2,
                },
                "work has length 2, needs at least 8",
            ),
            (
                Error::InvalidInput {
                    name: "t",
                    reason: "x",
                },
                "invalid input t: x",
            ),
            (
                Error::DuplicatePoints {
                    first: 1,
                    second: 4,
                },
                "point 4 equals point 1",
            ),
            (
                Error::IllConditioned { log10_estimate: 20 },
                "the system is ill-conditioned (condition estimate 1e20)",
            ),
            (Error::OutsideGrid, "the point is outside the grid"),
            (
                Error::OutOfRange { name: "d" },
                "d is out of the range of the float type",
            ),
        ];
        for (e, text) in cases {
            assert_eq!(e.to_string(), text);
        }
        let e: &dyn core::error::Error = &Error::OutsideGrid;
        assert!(e.source().is_none());
    }
}
