//! Evaluation at many sorted points with one forward walk over the pieces.
//!
//! Status: planned. Row `SORTED-BATCH-EVALUATION` writes the two functions of this module and
//! its test file `tests/batch.rs`, and sets `status: implemented` in the spec files named
//! below. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec files hold the rules and the
//! routes):
//!
//! ```text
//! pub fn cubic_values_sorted<T: Float>(
//!     c: &PiecewiseCubic<'_, T>,
//!     t: &[T],
//!     out: &mut [T],
//! ) -> Result<(), Error>
//! pub fn linear_values_sorted<T: Float>(
//!     line: &Linear<'_, T>,
//!     t: &[T],
//!     out: &mut [T],
//! ) -> Result<(), Error>
//! ```
//!
//! | Item | Spec | Fixture items |
//! |---|---|---|
//! | `cubic_values_sorted` | `spec/cubic_values_sorted.yaml` | `hermite` |
//! | `linear_values_sorted` | `spec/linear_values_sorted.yaml` | `linear` |
//!
//! Input checks, in this order: `out.len() == t.len()`, else `Error::LengthMismatch` with
//! the name `"out"`; then for each point in order: finite, else `Error::InvalidInput` with
//! the name `"t"`; not less than the point before it, else `Error::InvalidInput` with the name
//! `"t"`; inside the grid unless the rule is `Extrapolate::EndPiece`, else
//! `Error::OutsideGrid`; a result that is not finite gives `Error::OutOfRange` with the name
//! `"value"`. On an error the values before the bad point are written.
//!
//! How: keep the index of the current piece and move it forward while `t >= x_(i+1)` and
//! `i < n - 2` (the rule of `crate::find_interval`). Each value has the same bits as
//! `PiecewiseCubic::value` (use `crate::cubic::hermite_local`) or `Linear::value` at that
//! point: the public getters `knots`, `values`, `slopes` and `extrapolate` give the data. No
//! allocation.
//!
//! Source: no source text (`read: none`). See the spec files.
