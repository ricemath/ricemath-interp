//! The Akima slopes (1970 form) and the modified Akima slopes (makima).
//!
//! Status: planned. Row `AKIMA-AND-MAKIMA-SLOPES` writes the two functions of this module and
//! its test file `tests/akima.rs`, and sets `status: implemented` in the spec files named
//! below. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec files hold the formulas and the
//! routes):
//!
//! ```text
//! pub fn akima_slopes<T: Float>(x: &[T], y: &[T], d: &mut [T]) -> Result<(), Error>
//! pub fn makima_slopes<T: Float>(x: &[T], y: &[T], d: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Item | Spec | Fixture items |
//! |---|---|---|
//! | `akima_slopes` | `spec/akima_slopes.yaml` | `akima` |
//! | `makima_slopes` | `spec/makima_slopes.yaml` | `makima` |
//!
//! Input checks, in this order (helpers of `crate::grid` and `crate::error`):
//! `check_grid("x", x, 2)`; `check_values("y", y, n)`; `d.len() == n`, else
//! `Error::LengthMismatch` with the name `"d"`. After the formulas: a slope that is not finite
//! gives `Error::OutOfRange` with the name `"d"`.
//!
//! How (design point I9 of `PLAN.md`): the secants `m_0..m_(n-2)` with two extra secants at
//! each end, `m_(-1) = 2 m_0 - m_1`, `m_(-2) = 2 m_(-1) - m_0`, `m_(n-1) = 2 m_(n-2) - m_(n-3)`,
//! `m_n = 2 m_(n-1) - m_(n-2)`. Akima: `w1 = |m_(i+1) - m_i|`, `w2 = |m_(i-1) - m_(i-2)|`;
//! makima adds `|m_(i+1) + m_i|/2` to `w1` and `|m_(i-1) + m_(i-2)|/2` to `w2`. Then
//! `d_i = m_(i-1) + (w2/(w1 + w2)) (m_i - m_(i-1))` (no product of a weight and a secant, so
//! no overflow in `f32`); when `w1 + w2 = 0` exactly, `d_i = (m_(i-1) + m_i)/2`. 2 points
//! give the line. Compute the secants in a window of four as `i` moves: no work slice and no
//! allocation. A shared private function with a `modified: bool` argument is allowed.
//!
//! The same calculation in Python: `akima` in `tools/oracle/methods.py` (read it, do not
//! change it). Keep its order of operations: the tolerance factor `k` of each fixture row was
//! measured with that order.
//!
//! Source: Akima (1970); the modified form as published by MathWorks (2019); no source text
//! was read (`read: none`). See the spec files.
