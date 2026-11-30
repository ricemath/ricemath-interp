//! Bilinear interpolation on a rectilinear grid.
//!
//! Status: planned. Row `BILINEAR-ON-A-RECTILINEAR-GRID` writes the function of this module
//! and its test file `tests/bilinear.rs`, and sets `status: implemented` in the spec file
//! named below. Nothing else is in this file yet.
//!
//! Item to write (keep the signature exactly; the spec file holds the formulas and the
//! routes):
//!
//! ```text
//! pub fn bilinear<T: Float>(
//!     x: &[T],
//!     y: &[T],
//!     z: &[T],
//!     p: [T; 2],
//!     extrapolate: Extrapolate,
//! ) -> Result<[T; 3], Error>
//! ```
//!
//! | Item | Spec | Fixture items |
//! |---|---|---|
//! | `bilinear` | `spec/bilinear.yaml` | `bilinear` |
//!
//! The grid values are in row-major order: `z[i * ny + j]` is the value at `(x_i, y_j)`. The
//! result is `[value, dz/dx, dz/dy]` at `p = [px, py]`.
//!
//! Input checks, in this order (helpers of `crate::grid` and `crate::error`):
//! `check_grid("x", x, 2)`; `check_grid("y", y, 2)`; `check_values("z", z, nx * ny)`; `p[0]`
//! and `p[1]` finite, else `Error::InvalidInput` with the name `"p"`; with
//! `Extrapolate::Error` a point outside the grid on either axis gives `Error::OutsideGrid`;
//! a result that is not finite gives `Error::OutOfRange` with the name `"value"`.
//!
//! How (design point I10 of `PLAN.md`): the cell `(i, j)` from `crate::find_interval` on each
//! axis; `sx = (px - x_i)/hx`, `sy = (py - y_j)/hy`; `a = z00 + sx (z10 - z00)`,
//! `b = z01 + sx (z11 - z01)`; value `a + sy (b - a)`; `dz/dx = gx0 + sy (gx1 - gx0)` with
//! `gx0 = (z10 - z00)/hx`, `gx1 = (z11 - z01)/hx`; `dz/dy = (b - a)/hy`. No allocation.
//!
//! The same calculation in Python: `bilinear` in `tools/oracle/methods.py` (read it, do not
//! change it). Keep its order of operations: the tolerance factor `k` of each fixture row was
//! measured with that order.
//!
//! Source: textbook numerical analysis; no source text was read (`read: none`). See the spec.
