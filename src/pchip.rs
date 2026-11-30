//! The PCHIP slopes: the monotone piecewise cubic Hermite interpolant.
//!
//! Status: planned. Row `PCHIP-MONOTONE-SLOPES` writes the function of this module and its
//! test file `tests/pchip.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Item to write (keep the signature exactly; the spec file holds the formulas and the
//! routes):
//!
//! ```text
//! pub fn pchip_slopes<T: Float>(x: &[T], y: &[T], d: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Item | Spec | Fixture items |
//! |---|---|---|
//! | `pchip_slopes` | `spec/pchip_slopes.yaml` | `pchip` |
//!
//! Input checks, in this order (helpers of `crate::grid` and `crate::error`):
//! `check_grid("x", x, 2)`; `check_values("y", y, n)`; `d.len() == n`, else
//! `Error::LengthMismatch` with the name `"d"`. After the formulas: a slope that is not finite
//! gives `Error::OutOfRange` with the name `"d"`.
//!
//! How (design point I8 of `PLAN.md`): with `h_k` and the secants `m_k`: an interior slope is
//! 0 when `m_(k-1)` and `m_k` have different signs or one is 0; else the weighted harmonic
//! mean `(w1 + w2)/(w1/m_(k-1) + w2/m_k)` with `w1 = 2 h_k + h_(k-1)`, `w2 = h_k + 2 h_(k-1)`.
//! The end slopes: the three-point formula `((2 h_0 + h_1) m_0 - h_0 m_1)/(h_0 + h_1)`; 0 when
//! its sign differs from the sign of `m_0`; `3 m_0` when the signs of `m_0` and `m_1` differ
//! and its size is more than `3 |m_0|`; the same at the right end with `h_(n-2)`, `h_(n-3)`.
//! 2 points give the line. The sign test compares signs, not a product (no underflow). No
//! allocation.
//!
//! The same calculation in Python: `pchip` and `_pchip_end` in `tools/oracle/methods.py`
//! (read it, do not change it). Keep its order of operations: the tolerance factor `k` of
//! each fixture row was measured with that order.
//!
//! Source: Fritsch and Carlson (1980), Fritsch and Butland (1984); no source text was read
//! (`read: none`). See the spec.
