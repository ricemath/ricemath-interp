//! Bicubic interpolation on a rectilinear grid: the tensor product of the not-a-knot cubic
//! spline.
//!
//! Status: planned. Row `BICUBIC-TENSOR-SPLINE-ON-A-GRID` writes the two functions of this
//! module and its test file `tests/bicubic.rs`, and sets `status: implemented` in the spec
//! files named below. It needs `crate::spline::cubic_spline_slopes` (row
//! `CUBIC-SPLINE-SLOPES-FOUR-END-CONDITIONS`). Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec files hold the formulas and the
//! routes):
//!
//! ```text
//! pub fn bicubic_slopes<T: Float>(
//!     x: &[T],
//!     y: &[T],
//!     z: &[T],
//!     work: &mut [T],
//!     slopes: &mut [T],
//! ) -> Result<(), Error>
//! pub fn bicubic<T: Float>(
//!     x: &[T],
//!     y: &[T],
//!     z: &[T],
//!     slopes: &[T],
//!     p: [T; 2],
//!     extrapolate: Extrapolate,
//! ) -> Result<[T; 3], Error>
//! ```
//!
//! | Item | Spec | Fixture items |
//! |---|---|---|
//! | `bicubic_slopes` | `spec/bicubic_slopes.yaml` | `bicubic` |
//! | `bicubic` | `spec/bicubic.yaml` | `bicubic` |
//!
//! `z[i * ny + j]` is the value at `(x_i, y_j)`. `slopes` has `3 nx ny` values: `zx` (the
//! slope along x) in `slopes[..N]`, `zy` in `slopes[N..2N]`, `zxy` in `slopes[2N..3N]`, each
//! in the order of `z` (`N = nx ny`).
//!
//! Input checks of `bicubic_slopes`, in this order: `check_grid("x", x, 2)`;
//! `check_grid("y", y, 2)`; `check_values("z", z, nx * ny)`; `slopes.len() == 3 nx ny`, else
//! `Error::LengthMismatch` with the name `"slopes"`; `work.len() >= 3 max(nx, ny)`, else
//! `Error::BufferTooShort` with the name `"work"`; a slope that is not finite gives
//! `Error::OutOfRange` with the name `"slopes"`. Input checks of `bicubic`: the grid checks,
//! `check_values("slopes", slopes, 3 nx ny)`, then the point checks and the result check of
//! `crate::bilinear` (names `"p"` and `"value"`).
//!
//! How (design point I10 of `PLAN.md`): `zx` from `cubic_spline_slopes(.., NotAKnot, ..)`
//! along x for each `j`; `zy` along y for each `i`; `zxy` along y of `zx` for each `i`. A line
//! is copied into `work[..n]`, the spline uses `work[n..2n]` and gives its slopes in
//! `work[2n..3n]`. The value at `p`: on the cell `(i, j)` the 1-D Hermite form
//! (`crate::cubic::hermite_local`) along x on the edges `j` and `j + 1` (values from `z` and
//! `zx`, y-slopes from `zy` and `zxy`), then along y between the two edges; `dz/dx` from the
//! x-derivatives of the edges, `dz/dy` from the derivative along y. No allocation.
//!
//! The same calculation in Python: `bicubic_slopes` and `bicubic_eval` in
//! `tools/oracle/methods.py` (read it, do not change it). Keep its order of operations: the
//! tolerance factor `k` of each fixture row was measured with that order.
//!
//! Source: textbook numerical analysis (de Boor, A Practical Guide to Splines, for the tensor
//! product); no source text was read (`read: none`). See the spec files.
