//! The periodic cubic spline slopes.
//!
//! Status: planned. Row `PERIODIC-CUBIC-SPLINE-SLOPES` writes the function of this module and
//! its test file `tests/periodic.rs`, and sets `status: implemented` in the spec file named
//! below. Nothing else is in this file yet.
//!
//! Item to write (keep the signature exactly; the spec file holds the equations and the
//! routes):
//!
//! ```text
//! pub fn periodic_spline_slopes<T: Float>(
//!     x: &[T],
//!     y: &[T],
//!     work: &mut [T],
//!     d: &mut [T],
//! ) -> Result<(), Error>
//! ```
//!
//! | Item | Spec | Fixture items |
//! |---|---|---|
//! | `periodic_spline_slopes` | `spec/periodic_spline_slopes.yaml` | `spline_periodic` |
//!
//! Input checks, in this order (helpers of `crate::grid` and `crate::error`):
//! `check_grid("x", x, 3)`; `check_values("y", y, n)`; `y[0] == y[n - 1]` exactly, else
//! `Error::InvalidInput` with the name `"y"`; `d.len() == n`, else `Error::LengthMismatch`
//! with the name `"d"`; `work.len() >= 2 * n`, else `Error::BufferTooShort` with the name
//! `"work"`. After the solve: a slope that is not finite gives `Error::OutOfRange` with the
//! name `"d"`.
//!
//! How: the period is `x_(n-1) - x_0`; the unknowns are `d_0..d_(n-2)` and `d_(n-1) = d_0`
//! exactly. The cyclic tridiagonal system of the spec (design point I7 of `PLAN.md`): with
//! `m = n - 1` unknowns, `m = 2` is solved by Cramer's rule, `m >= 3` by the Sherman-Morrison
//! form with `gamma = -b_0` and two Thomas solves that share the modified super-diagonal
//! (`work[..n]` and `work[n..2n]`). No allocation.
//!
//! The same calculation in Python: `periodic_float` and `thomas` in
//! `tools/oracle/methods.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook numerical analysis; no source text was read (`read: none`). See the spec.
