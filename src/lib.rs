//! Interpolation for `f32` and `f64`: linear, cubic splines (not-a-knot, natural, clamped,
//! second derivative given, periodic), PCHIP, Akima and makima on a strictly increasing grid,
//! with the value, the first and second derivative and the definite integral; bilinear and
//! bicubic on a rectilinear 2-D grid.
//!
//! The caller gives every slice: the crate allocates nothing. A 1-D cubic method computes
//! the slopes `d` at the knots into a slice of the caller; [`PiecewiseCubic`] evaluates the
//! curve from the knots, the values and the slopes. Each routine states the length of the
//! slices it needs.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the shared API ([`Float`], [`Error`], [`Extrapolate`], [`check_grid`],
//! [`check_values`], [`find_interval`]), [`PiecewiseCubic`] and [`Linear`] are written. Each
//! other module holds the description of the items that a row writes; they are called by
//! their module path, for example `ricemath_interp::pchip::pchip_slopes`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing and has no
//! unsafe code.
//!
//! ```
//! use ricemath_interp::{Extrapolate, PiecewiseCubic};
//! // The cubic t^3 on [0, 2]: values and exact slopes at three knots.
//! let x = [0.0_f64, 1.0, 2.0];
//! let y = [0.0, 1.0, 8.0];
//! let d = [0.0, 3.0, 12.0];
//! let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
//! assert_eq!(c.value(1.5)?, 3.375);
//! assert_eq!(c.integral(0.0, 2.0)?, 4.0);
//! # Ok::<(), ricemath_interp::Error>(())
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;

pub mod akima;
pub mod batch;
pub mod bicubic;
pub mod bilinear;
pub mod cubic;
pub mod grid;
pub mod linear;
pub mod pchip;
pub mod periodic;
pub mod spline;

pub use error::Error;
pub use float::Float;

// Root-level re-exports. A function row adds nothing here: the report row of release 0.1
// adds the re-exports of the items that the other rows wrote.
pub use cubic::PiecewiseCubic;
pub use grid::{Extrapolate, check_grid, check_values, find_interval};
pub use linear::Linear;
pub use spline::EndCondition;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
