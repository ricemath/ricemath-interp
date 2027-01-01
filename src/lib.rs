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
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The shared API ([`Float`], [`Error`], [`Extrapolate`], [`check_grid`], [`check_values`],
//! [`find_interval`]), [`PiecewiseCubic`], [`Linear`], [`EndCondition`] and every public item
//! of the other modules are re-exported at the crate root.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. The default
//! build has no unsafe code. The optional feature `simd` uses unsafe code for the processor
//! instructions, in `src/simd/` only.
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
//!
//! ```
//! use ricemath_interp::{
//!     EndCondition, Extrapolate, Linear, PiecewiseCubic, akima_slopes, bicubic, bicubic_slopes,
//!     bilinear, cubic_spline_slopes, cubic_values_sorted, linear_values_sorted, makima_slopes,
//!     pchip_slopes, periodic_spline_slopes,
//! };
//!
//! let mut d = [0.0; 3];
//! pchip_slopes(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &mut d)?;
//! assert_eq!(d, [1.0; 3]);
//! let mut slopes = [0.0; 2];
//! cubic_spline_slopes(
//!     &[0.0, 1.0],
//!     &[1.0, 3.0],
//!     EndCondition::NotAKnot,
//!     &mut [0.0; 2],
//!     &mut slopes,
//! )?;
//! assert_eq!(slopes, [2.0, 2.0]);
//! let x = [0.0_f64, 1.0, 2.0];
//! let y = [-1.0, 2.0, 5.0];
//! akima_slopes(&x, &y, &mut d)?;
//! assert_eq!(d, [3.0; 3]);
//! makima_slopes(&x, &y, &mut d)?;
//! assert_eq!(d, [3.0; 3]);
//! periodic_spline_slopes(&x, &[2.0; 3], &mut [0.0; 6], &mut d)?;
//! assert_eq!(d, [0.0; 3]);
//! let curve = PiecewiseCubic::new(&[0.0, 1.0], &[0.0, 1.0], &[1.0, 1.0], Extrapolate::Error)?;
//! let mut out = [0.0; 3];
//! cubic_values_sorted(&curve, &[0.0, 0.5, 1.0], &mut out)?;
//! assert_eq!(out, [0.0, 0.5, 1.0]);
//! let line = Linear::new(&[0.0_f32, 1.0], &[1.0, 3.0], Extrapolate::EndPiece)?;
//! let mut out32 = [0.0_f32; 3];
//! linear_values_sorted(&line, &[-1.0, 0.5, 2.0], &mut out32)?;
//! assert_eq!(out32, [-1.0, 2.0, 5.0]);
//! let z = [2.0, 8.0, 1.0, 7.0];
//! assert_eq!(
//!     bilinear(&[0.0, 1.0], &[0.0, 2.0], &z, [0.5, 1.0], Extrapolate::Error)?,
//!     [4.5, -1.0, 3.0]
//! );
//! let axis = [0.0, 1.0];
//! let grid = [0.0, 2.0, 1.0, 3.0];
//! let mut node = [0.0; 12];
//! bicubic_slopes(&axis, &axis, &grid, &mut [0.0; 6], &mut node)?;
//! assert_eq!(
//!     bicubic(&axis, &axis, &grid, &node, [0.5, 0.5], Extrapolate::Error)?,
//!     [1.5, 1.0, 2.0]
//! );
//! # Ok::<(), ricemath_interp::Error>(())
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;

pub mod aaa;
pub mod akima;
pub mod batch;
pub mod bicubic;
pub mod bilinear;
pub mod bspline;
pub mod cubic;
pub mod fd_weights;
pub mod grid;
pub mod linear;
pub mod ndgrid;
pub mod pchip;
pub mod periodic;
pub mod rational;
pub mod scattered;
pub mod simd;
pub mod smoothing;
pub mod spline;
pub mod uncertain;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the seed items and of every public item of the slope, batch
// and grid modules (design point I14).
pub use akima::{akima_slopes, makima_slopes};
pub use batch::{cubic_values_sorted, linear_values_sorted};
pub use bicubic::{bicubic, bicubic_slopes};
pub use bilinear::bilinear;
pub use cubic::PiecewiseCubic;
pub use grid::{
    Extrapolate, check_grid, check_grid_ratio, check_values, check_values_ratio, find_interval,
    find_interval_ratio,
};
pub use linear::Linear;
pub use pchip::pchip_slopes;
pub use periodic::periodic_spline_slopes;
pub use spline::{EndCondition, cubic_spline_slopes};

/// The crate version, from `Cargo.toml`.
///
/// # Citation
/// - source: `no formula: the shared API of the crate (no spec in spec/)`
/// - locator: `missing`
/// - read: `none`
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
