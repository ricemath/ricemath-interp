//! Floater-Hormann rational interpolation: a barycentric interpolant without real poles,
//! for any strictly increasing set of points.
//!
//! Source: M. S. Floater and K. Hormann, "Barycentric rational interpolation with no poles
//! and high rates of approximation", Numerische Mathematik 107 (2007) 315. The formulas are
//! written from the equations of the text that asked for this module; the source was not read.
//!
//! For points `x_0 < ... < x_n` (units of `x` and `t` are the same, any unit) and degree
//! `d` with `0 <= d <= n`, the weights are
//!
//! `w_k = sum_{i = max(0, k-d)}^{min(k, n-d)} (-1)^i prod_{j = i}^{i+d}, j != k  1/(x_k - x_j)`,
//!
//! and the value at `t` is `r(t) = (sum w_k y_k/(t - x_k)) / (sum w_k/(t - x_k))`. The
//! interpolant reproduces every polynomial of degree up to `d` exactly. The weights are
//! computed with each factor scaled by the mean step `h = (x_n - x_0)/n`; the scale of the
//! weights cancels in `r(t)` and in `r'(t)`, so the result does not depend on that choice.
//!
//! The caller gives every slice: the crate allocates nothing.

use crate::error::Error;
use crate::float::Float;
use crate::grid::{Extrapolate, check_grid, check_values, get, get_mut};

/// The count `n` as a float. Point counts are far below `2^32`; larger counts saturate,
/// which changes only the mean step used for scaling.
fn count<T: Float>(n: usize) -> T {
    T::from_f64(f64::from(u32::try_from(n).unwrap_or(u32::MAX)))
}

/// Computes the Floater-Hormann weights `w_0 .. w_n` of the points `x` for the degree `d`.
///
/// Units: the weights are in units of `1/x^d` and only their ratios matter; the scale is
/// the mean step to the power `d`, so that many points or small steps do not overflow.
///
/// # Usage
///
/// Call it when the points are fixed and many values are needed: the weights are computed once.
/// `x` is strictly increasing (any unit); `w` has at least the length of `x`; `d` is at most
/// `n`. Use `f64` unless the data is `f32`. A common mistake is a large `d` with equal steps.
///
/// # Errors
///
/// - [`Error::TooFewPoints`] when `x` has fewer than 2 points.
/// - [`Error::NotFinite`] or [`Error::NotIncreasing`] when `x` is not finite and strictly
///   increasing.
/// - [`Error::InvalidInput`] when `d > n` (`n = x.len() - 1`).
/// - [`Error::BufferTooShort`] when `w.len() < x.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_interp::rational::floater_hormann_weights;
/// let x = [0.0_f64, 1.0, 2.0];
/// let mut w = [0.0; 3];
/// floater_hormann_weights(&x, 0, &mut w)?;
/// // Degree 0: alternating signs, the same ratio pattern as the piecewise-constant form.
/// assert!(w[0] * w[1] < 0.0 && w[1] * w[2] < 0.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`barycentric_rational_eval`]: the value at a point, from these weights.
/// - [`barycentric_rational_derivative`]: the slope at a point, from these weights.
/// - [`floater_hormann`]: weights and value in one call.
///
/// # Citation
/// - source: `Floater, M. S. and Hormann, K. (2007), Barycentric rational interpolation with no poles and high rates of approximation, Numerische Mathematik 107, 315`
/// - locator: `task text, item 1 (weights, r(t) and r'(t) formulas)`
/// - read: `via`
/// - via: the text that asked for this function; the source was not read
///
/// # References
///
/// - Method: `docs/methods/rational.md#floater_hormann_weights`.
/// - Source: Floater and Hormann (2007), Numerische Mathematik 107(2), 315-331, doi:10.1007/s00211-007-0093-y. Role: see-also. Locator: missing. Read: none, not read.
/// - Note: No real pole is a theorem of Floater and Hormann (2007), which nobody read; the derivation does not prove it.
pub fn floater_hormann_weights<T: Float>(x: &[T], d: usize, w: &mut [T]) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    let n = x.len() - 1;
    if d > n {
        return Err(Error::InvalidInput {
            name: "d",
            reason: "the degree must be at most n = len(x) - 1",
        });
    }
    if w.len() < x.len() {
        return Err(Error::BufferTooShort {
            name: "w",
            needed: x.len(),
            got: w.len(),
        });
    }
    let h = (*get(x, n)? - *get(x, 0)?) / count::<T>(n);
    for k in 0..=n {
        let xk = *get(x, k)?;
        let lo = k.saturating_sub(d);
        let hi = k.min(n - d);
        let mut sum = T::ZERO;
        for i in lo..=hi {
            let mut p = T::ONE;
            for j in i..=i + d {
                if j != k {
                    p = p * (h / (xk - *get(x, j)?));
                }
            }
            if i % 2 == 0 {
                sum += p;
            } else {
                sum -= p;
            }
        }
        *get_mut(w, k)? = sum;
    }
    Ok(())
}

/// Checks the common arguments of the evaluation functions: the knots, the values, the
/// weights, the point `t` (finite) and the range rule of `extrapolate`.
/// The value, or `Error::OutOfRange` when it is not finite in the float type.
fn finite<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::OutOfRange { name: "value" })
    }
}

fn check_eval<T: Float>(
    x: &[T],
    y: &[T],
    w: &[T],
    t: T,
    extrapolate: Extrapolate,
) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    check_values("y", y, x.len())?;
    check_values("w", w, x.len())?;
    if !t.is_finite() {
        return Err(Error::NotFinite {
            name: "t",
            index: 0,
        });
    }
    if extrapolate == Extrapolate::Error {
        let first = *get(x, 0)?;
        let last = *get(x, x.len() - 1)?;
        if t < first || t > last {
            return Err(Error::OutsideGrid);
        }
    }
    Ok(())
}

/// Evaluates the barycentric rational interpolant `r(t)` with the weights `w`.
///
/// `r(t) = (sum w_k y_k/(t - x_k)) / (sum w_k/(t - x_k))`. At a knot `t = x_k` the result is
/// `y_k` exactly. Outside `[x_0, x_n]`: with [`Extrapolate::Error`] the call returns
/// [`Error::OutsideGrid`]; with [`Extrapolate::EndPiece`] the rational function continues
/// past the ends.
///
/// Units: `t`, `x` in the same unit; `y` and the result in the unit of `y`.
///
/// # Usage
///
/// Call it with the weights of [`floater_hormann_weights`] for the same `x`. Use `f64` unless
/// the data is `f32`. A common mistake is weights computed for other points.
///
/// # Errors
///
/// - [`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::NotIncreasing`] for `x`.
/// - [`Error::LengthMismatch`] when `y` or `w` does not have `x.len()` entries.
/// - [`Error::NotFinite`] when `t` is not finite.
/// - [`Error::OutsideGrid`] when `t` is outside `[x_0, x_n]` and `extrapolate` is `Error`.
/// - [`Error::InvalidInput`] when the weights sum to zero at `t`.
///
/// # Examples
///
/// ```
/// use ricemath_interp::Extrapolate;
/// use ricemath_interp::rational::{barycentric_rational_eval, floater_hormann_weights};
/// let x = [0.0_f64, 1.0, 2.0];
/// let y = [0.0, 1.0, 4.0];
/// let mut w = [0.0; 3];
/// floater_hormann_weights(&x, 2, &mut w)?;
/// assert_eq!(barycentric_rational_eval(&x, &y, &w, 1.0, Extrapolate::Error)?, 1.0);
/// let v = barycentric_rational_eval(&x, &y, &w, 1.5, Extrapolate::Error)?;
/// assert!((v - 2.25).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`floater_hormann_weights`]: the weights `w`.
/// - [`barycentric_rational_derivative`]: the slope at the same point.
/// - [`floater_hormann`]: weights and value in one call.
///
/// # Citation
/// - source: `Floater, M. S. and Hormann, K. (2007), Barycentric rational interpolation with no poles and high rates of approximation, Numerische Mathematik 107, 315`
/// - locator: `task text, item 1 (weights, r(t) and r'(t) formulas)`
/// - read: `via`
/// - via: the text that asked for this function; the source was not read
///
/// # References
///
/// - Method: `docs/methods/rational.md#barycentric_rational_eval`.
/// - Source: Floater and Hormann (2007), Numerische Mathematik 107(2), 315-331, doi:10.1007/s00211-007-0093-y. Role: see-also. Locator: missing. Read: none, not read.
/// - Note: No real pole is a theorem of Floater and Hormann (2007), which nobody read; the derivation does not prove it.
pub fn barycentric_rational_eval<T: Float>(
    x: &[T],
    y: &[T],
    w: &[T],
    t: T,
    extrapolate: Extrapolate,
) -> Result<T, Error> {
    check_eval(x, y, w, t, extrapolate)?;
    let mut num = T::ZERO;
    let mut den = T::ZERO;
    for k in 0..x.len() {
        let dt = t - *get(x, k)?;
        if dt == T::ZERO {
            return Ok(*get(y, k)?);
        }
        let a = *get(w, k)? / dt;
        num += a * *get(y, k)?;
        den += a;
    }
    if den == T::ZERO {
        return Err(Error::InvalidInput {
            name: "w",
            reason: "the weights sum to zero at t",
        });
    }
    finite(num / den)
}

/// Evaluates the first derivative `r'(t)` of the barycentric rational interpolant.
///
/// For `t` not a knot: `r'(t) = (sum w_k (r(t) - y_k)/(t - x_k)^2) / (sum w_k/(t - x_k))`.
/// At a knot `t = x_i`: `r'(x_i) = -(1/w_i) sum_{k != i} w_k (y_i - y_k)/(x_i - x_k)`, which
/// needs `w_i != 0`. Units: the unit of `y` divided by the unit of `x`.
///
/// # Usage
///
/// Call it with the same `x`, `y` and weights as [`barycentric_rational_eval`]. Use `f64`
/// unless the data is `f32`. A common mistake is a knot whose weight is zero.
///
/// # Errors
///
/// The errors of [`barycentric_rational_eval`], and [`Error::InvalidInput`] when `t` is a
/// knot whose weight is zero.
///
/// # Examples
///
/// ```
/// use ricemath_interp::Extrapolate;
/// use ricemath_interp::rational::{barycentric_rational_derivative, floater_hormann_weights};
/// let x = [0.0_f64, 1.0, 2.0];
/// let y = [0.0, 1.0, 4.0];
/// let mut w = [0.0; 3];
/// floater_hormann_weights(&x, 2, &mut w)?;
/// let d1 = barycentric_rational_derivative(&x, &y, &w, 1.0, Extrapolate::Error)?;
/// assert!((d1 - 2.0).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`barycentric_rational_eval`]: the value at the same point.
/// - [`floater_hormann_weights`]: the weights `w`.
///
/// # Citation
/// - source: `Floater, M. S. and Hormann, K. (2007), Barycentric rational interpolation with no poles and high rates of approximation, Numerische Mathematik 107, 315`
/// - locator: `task text, item 1 (weights, r(t) and r'(t) formulas)`
/// - read: `via`
/// - via: the text that asked for this function; the source was not read
///
/// # References
///
/// - Method: `docs/methods/rational.md#barycentric_rational_derivative`.
/// - Source: Floater and Hormann (2007), Numerische Mathematik 107(2), 315-331, doi:10.1007/s00211-007-0093-y. Role: see-also. Locator: missing. Read: none, not read.
/// - Note: No real pole is a theorem of Floater and Hormann (2007), which nobody read; the derivation does not prove it.
pub fn barycentric_rational_derivative<T: Float>(
    x: &[T],
    y: &[T],
    w: &[T],
    t: T,
    extrapolate: Extrapolate,
) -> Result<T, Error> {
    check_eval(x, y, w, t, extrapolate)?;
    let n = x.len() - 1;
    for i in 0..=n {
        let xi = *get(x, i)?;
        if t == xi {
            let wi = *get(w, i)?;
            if wi == T::ZERO {
                return Err(Error::InvalidInput {
                    name: "w",
                    reason: "the weight at the knot is zero",
                });
            }
            let yi = *get(y, i)?;
            let mut s = T::ZERO;
            for k in 0..=n {
                if k != i {
                    s += *get(w, k)? * (yi - *get(y, k)?) / (xi - *get(x, k)?);
                }
            }
            return finite(-s / wi);
        }
    }
    let r = barycentric_rational_eval(x, y, w, t, Extrapolate::EndPiece)?;
    let mut num = T::ZERO;
    let mut den = T::ZERO;
    for k in 0..=n {
        let dt = t - *get(x, k)?;
        let wk = *get(w, k)?;
        num += wk * (r - *get(y, k)?) / (dt * dt);
        den += wk / dt;
    }
    finite(num / den)
}

/// Computes the Floater-Hormann interpolant of `(x, y)` at one point `t`, with the degree
/// `d`. The caller gives the work slice `w` of at least `x.len()` entries; it receives the
/// weights.
///
/// This is [`floater_hormann_weights`] followed by [`barycentric_rational_eval`].
///
/// # Usage
///
/// Call it for one value. For many values at the same points, compute the weights once with
/// [`floater_hormann_weights`]. Use `f64` unless the data is `f32`.
///
/// # Errors
///
/// The errors of [`floater_hormann_weights`] and [`barycentric_rational_eval`].
///
/// # Examples
///
/// ```
/// use ricemath_interp::Extrapolate;
/// use ricemath_interp::rational::floater_hormann;
/// let x = [0.0_f64, 1.0, 2.0, 3.0];
/// let y = [1.0, 3.0, 7.0, 13.0]; // 1 + t + t^2 at the knots
/// let mut w = [0.0; 4];
/// let v = floater_hormann(&x, &y, 3, &mut w, 1.5, Extrapolate::Error)?;
/// assert!((v - 4.75).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`floater_hormann_weights`]: the weights alone, for many values.
/// - [`barycentric_rational_derivative`]: the slope at a point.
///
/// # Citation
/// - source: `Floater, M. S. and Hormann, K. (2007), Barycentric rational interpolation with no poles and high rates of approximation, Numerische Mathematik 107, 315`
/// - locator: `task text, item 1 (weights, r(t) and r'(t) formulas)`
/// - read: `via`
/// - via: the text that asked for this function; the source was not read
///
/// # References
///
/// - Method: `docs/methods/rational.md#floater_hormann`.
/// - Source: Floater and Hormann (2007), Numerische Mathematik 107(2), 315-331, doi:10.1007/s00211-007-0093-y. Role: see-also. Locator: missing. Read: none, not read.
/// - Note: No real pole is a theorem of Floater and Hormann (2007), which nobody read; the derivation does not prove it.
pub fn floater_hormann<T: Float>(
    x: &[T],
    y: &[T],
    d: usize,
    w: &mut [T],
    t: T,
    extrapolate: Extrapolate,
) -> Result<T, Error> {
    floater_hormann_weights(x, d, w)?;
    barycentric_rational_eval(x, y, get(w, ..x.len())?, t, extrapolate)
}

#[rustfmt::skip]
#[path = "generated/rational.rs"]
mod forms;
pub use forms::*;
