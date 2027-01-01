//! Interpolated values with the uncertainty that the table points give them.
//!
//! A table (calibration, properties) has an uncertainty `u_i` at each point `y_i`. These
//! functions give the uncertainty of the interpolated value between the points and the covariance of
//! two interpolated values that share table points. The results are plain `(value, u)` pairs
//! (the crate has no uncertainty type; it depends on `libm` only).
//!
//! # Theory (derived for this module, no source read)
//!
//! A method that is linear in `y` (linear interpolation; a cubic spline with an end condition)
//! has `S(xq) = sum_i L_i(xq) y_i + c`, where the influence weight `L_i(xq)` is the result of the
//! same method for the table `(x, e_i)` (`e_i` the unit vector) minus the constant `c` of the
//! method for the table `(x, 0)`. The constant `c` is 0 except for a `Clamped` or
//! `SecondDerivative` end condition with end values that are not 0. The weights sum to 1.
//! For independent points `u^2 = sum L_i^2 u_i^2`; with a covariance matrix `V`, `u^2 = L' V L`;
//! the covariance of two results from one table is `sum L_i(xq1) L_i(xq2) u_i^2`.
//!
//! **Cost of the cubic weights:** the crate solves the spline system once for each unit vector
//! (`n` solves of cost `n`), so the weights of one query point cost `n^2` operations in total.
//! A solve of the adjoint system (`n` operations after an `n` set-up) is left out: it needs the
//! factor of the matrix to be kept, and the crate has no slice for it.
//!
//! PCHIP and Akima are not linear in `y` (their slope rules switch). `pchip_u` and `akima_u`
//! use the sensitivities `dS/dy_i` by central differences with the step `u_i`, only for the
//! points that can influence `xq`: 4 for PCHIP (`y_(i-1)` to `y_(i+2)` for `x_i <= xq < x_(i+1)`)
//! and 6 for Akima (`y_(i-2)` to `y_(i+3)`). The flag `rule_switch` is true when the forward and
//! the backward difference of a point differ by more than 10 %: the linear propagation is then not
//! reliable; sample the table values from their distributions (Monte Carlo) and interpolate each
//! sample instead.
//!
//! A query point with an uncertainty `u_xq` adds `(dS/dx)^2 u_xq^2` to the variance, with the
//! derivative of the method (`Linear::derivative`, `PiecewiseCubic::derivative`).
//!
//! Left out: `_f32` copies (every function is generic over `f32` and `f64`); `_propagate`
//! versions (the crate has none); PCHIP and Akima with a covariance matrix and
//! weights for them (not linear, see above); a cubic `_cov` with an uncertain `xq` (use
//! `cubic_u_xq` or `cubic_u_cov`; the terms add in a later task).

use crate::cubic::PiecewiseCubic;
use crate::error::Error;
use crate::float::Float;
use crate::grid::{Extrapolate, check_grid, check_values, find_interval};
use crate::linear::Linear;
use crate::spline::{EndCondition, cubic_spline_slopes};

fn at<T: Float>(s: &[T], i: usize) -> Result<T, Error> {
    s.get(i).copied().ok_or(Error::OutOfRange { name: "index" })
}

fn put<T: Float>(s: &mut [T], i: usize, v: T) -> Result<(), Error> {
    *s.get_mut(i).ok_or(Error::OutOfRange { name: "index" })? = v;
    Ok(())
}

fn check_u<T: Float>(name: &'static str, u: &[T], n: usize) -> Result<(), Error> {
    check_values(name, u, n)?;
    if u.iter().any(|&v| v < T::ZERO) {
        return Err(Error::InvalidInput {
            name,
            reason: "an uncertainty must not be negative",
        });
    }
    Ok(())
}

fn check_scalar<T: Float>(name: &'static str, v: T, non_negative: bool) -> Result<(), Error> {
    if !v.is_finite() || (non_negative && v < T::ZERO) {
        return Err(Error::InvalidInput {
            name,
            reason: "must be finite (and not negative for an uncertainty)",
        });
    }
    Ok(())
}

fn need_work<T: Float>(work: &[T], needed: usize) -> Result<(), Error> {
    if work.len() < needed {
        return Err(Error::BufferTooShort {
            name: "work",
            needed,
            got: work.len(),
        });
    }
    Ok(())
}

fn check_out<T: Float>(out: &[T], n: usize) -> Result<(), Error> {
    if out.len() != n {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: n,
            got: out.len(),
        });
    }
    Ok(())
}

fn weights_linear<T: Float>(x: &[T], xq: T, out: &mut [T]) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    check_out(out, x.len())?;
    check_scalar("xq", xq, false)?;
    let n = x.len();
    if xq < at(x, 0)? || xq > at(x, n - 1)? {
        return Err(Error::OutsideGrid);
    }
    let i = find_interval(x, xq);
    let x0 = at(x, i)?;
    let t = (xq - x0) / (at(x, i + 1)? - x0);
    out.fill(T::ZERO);
    put(out, i, T::ONE - t)?;
    put(out, i + 1, t)
}

fn weights_cubic<T: Float>(
    x: &[T],
    end: EndCondition<T>,
    xq: T,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_out(out, n)?;
    need_work(work, 3 * n)?;
    check_scalar("xq", xq, false)?;
    let (e, rest) = work.split_at_mut(n);
    let (d, rest) = rest.split_at_mut(n);
    let scr = rest
        .get_mut(..n)
        .ok_or(Error::OutOfRange { name: "work" })?;
    e.fill(T::ZERO);
    cubic_spline_slopes(x, e, end, scr, d)?;
    let offset = PiecewiseCubic::new(x, e, d, Extrapolate::Error)?.value(xq)?;
    for j in 0..n {
        e.fill(T::ZERO);
        put(e, j, T::ONE)?;
        cubic_spline_slopes(x, e, end, scr, d)?;
        let v = PiecewiseCubic::new(x, e, d, Extrapolate::Error)?.value(xq)?;
        put(out, j, v - offset)?;
    }
    Ok(())
}

fn var_independent<T: Float>(w: &[T], u: &[T]) -> T {
    w.iter()
        .zip(u)
        .fold(T::ZERO, |acc, (&wi, &ui)| acc + (wi * ui) * (wi * ui))
}

fn var_cov<T: Float>(w: &[T], cov: &[T], n: usize) -> Result<T, Error> {
    if cov.len() != n * n {
        return Err(Error::LengthMismatch {
            name: "cov",
            expected: n * n,
            got: cov.len(),
        });
    }
    check_values("cov", cov, n * n)?;
    let mut total = T::ZERO;
    for (i, (row, &wi)) in cov.chunks_exact(n).zip(w).enumerate() {
        let inner = row.iter().zip(w).fold(T::ZERO, |a, (&c, &wj)| a + c * wj);
        if at(row, i)? < T::ZERO {
            return Err(Error::InvalidInput {
                name: "cov",
                reason: "a variance on the diagonal must not be negative",
            });
        }
        total += wi * inner;
    }
    Ok(total)
}

fn finish<T: Float>(var: T) -> T {
    if var > T::ZERO { var.sqrt() } else { T::ZERO }
}

/// Writes the influence weights `L_i(xq)` of linear interpolation into `out`.
///
/// Only the two points around `xq` have a weight that is not 0; they sum to 1. `x` has at least
/// 2 strictly increasing points (any unit), `xq` is finite and inside `[x_0, x_(n-1)]`
/// (the unit of `x`), and `out` has length `n = x.len()`.
///
/// # Usage
///
/// Use it to see which table points set the uncertainty of a value, or to build the covariance by hand.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::influence_weights_linear;
/// let mut w = [0.0; 2];
/// influence_weights_linear(&[0.0, 1.0], 0.25, &mut w)?;
/// assert_eq!(w, [0.75, 0.25]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// The grid `x` (`TooFewPoints`, `NotFinite`, `NotIncreasing`), `out` (`LengthMismatch`), `xq`
/// (`InvalidInput` when not finite, `OutsideGrid` when outside the grid).
///
/// # See also
///
/// - [`influence_weights_cubic`]: the same for a cubic spline.
/// - [`linear_u`]: the value and its uncertainty.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#influence_weights_linear`.
pub fn influence_weights_linear<T: Float>(x: &[T], xq: T, out: &mut [T]) -> Result<(), Error> {
    weights_linear(x, xq, out)
}

/// Writes the influence weights `L_i(xq)` of a cubic spline with the end condition `end` into
/// `out`.
///
/// The weights sum to 1 (within `1e-13`). The cost is `n^2` operations: one spline solve for each
/// unit vector (see the module doc). `x` has at least 2 strictly increasing points, `xq` is finite
/// and inside the grid, `out` has length `n`, and `work` has at least `3 n` entries.
///
/// # Usage
///
/// Use it for the weights of [`cubic_spline_slopes`] curves, to
/// find the points that decide a value.
///
/// # Examples
///
/// ```
/// use ricemath_interp::EndCondition;
/// use ricemath_interp::uncertain::influence_weights_cubic;
/// let (mut w, mut work) = ([0.0_f64; 3], [0.0; 9]);
/// influence_weights_cubic(&[0.0, 1.0, 2.0], EndCondition::NotAKnot, 1.0, &mut w, &mut work)?;
/// assert!((w[1] - 1.0).abs() < 1e-13 && w[0].abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`influence_weights_linear`], and `BufferTooShort` for `work`, `InvalidInput` for a
/// non-finite end value.
///
/// # See also
///
/// - [`influence_weights_linear`]: the same for linear interpolation.
/// - [`cubic_u`]: the value and its uncertainty.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#influence_weights_cubic`.
pub fn influence_weights_cubic<T: Float>(
    x: &[T],
    end: EndCondition<T>,
    xq: T,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    weights_cubic(x, end, xq, out, work)
}

/// The linear interpolated value at `xq` and its uncertainty for independent table points:
/// `u^2 = sum L_i^2 u_i^2`.
///
/// `y` and `u_y` have the length of `x` and the unit of the table values; `u_y` is finite and
/// not negative. The result is `(value, u)` in that unit.
///
/// # Usage
///
/// Use it for a calibration table where each point has its own uncertainty.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::linear_u;
/// let (v, u) = linear_u(&[0.0, 1.0], &[10.0, 20.0], &[0.2, 0.2], 0.5)?;
/// assert_eq!(v, 15.0);
/// assert!((u - 0.2 / 2.0_f64.sqrt()).abs() < 1e-15);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`influence_weights_linear`]; `y` and `u_y` (`LengthMismatch`, `NotFinite`); a negative
/// `u_y` gives `InvalidInput`.
///
/// # See also
///
/// - [`linear_u_cov`]: correlated points.
/// - [`linear_u_xq`]: an uncertain `xq`.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#linear_u`.
pub fn linear_u<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T) -> Result<(T, T), Error> {
    linear_u_xq(x, y, u_y, xq, T::ZERO)
}

/// Like [`linear_u`], with a table covariance matrix `cov` (row-major, `n * n`, unit of `y`
/// squared): `u^2 = L' V L`.
///
/// # Usage
///
/// Use it when the table errors are correlated (one calibration fit gave the points).
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::linear_u_cov;
/// let cov = [0.04, 0.04, 0.04, 0.04];
/// let (v, u) = linear_u_cov(&[0.0, 1.0], &[10.0, 20.0], &cov, 0.5)?;
/// assert_eq!(v, 15.0);
/// assert!((u - 0.2_f64).abs() < 1e-15);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`linear_u`]; `cov` of the wrong size gives `LengthMismatch`, a negative variance on the
/// diagonal gives `InvalidInput`.
///
/// # See also
///
/// - [`linear_u`]: independent points.
/// - [`cubic_u_cov`]: the cubic spline.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#linear_u_cov`.
pub fn linear_u_cov<T: Float>(x: &[T], y: &[T], cov: &[T], xq: T) -> Result<(T, T), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_values("y", y, n)?;
    let line = Linear::new(x, y, Extrapolate::Error)?;
    let value = line.value(xq)?;
    let i = find_interval(x, xq);
    let x0 = at(x, i)?;
    let t = (xq - x0) / (at(x, i + 1)? - x0);
    // Two weights only: the quadratic form of the 2 x 2 block.
    let (a, b) = (T::ONE - t, t);
    if cov.len() != n * n {
        return Err(Error::LengthMismatch {
            name: "cov",
            expected: n * n,
            got: cov.len(),
        });
    }
    check_values("cov", cov, n * n)?;
    let c = |r: usize, s: usize| at(cov, r * n + s);
    if c(i, i)? < T::ZERO || c(i + 1, i + 1)? < T::ZERO {
        return Err(Error::InvalidInput {
            name: "cov",
            reason: "a variance on the diagonal must not be negative",
        });
    }
    let var = a * a * c(i, i)? + b * b * c(i + 1, i + 1)? + a * b * (c(i, i + 1)? + c(i + 1, i)?);
    Ok((value, finish(var)))
}

/// Like [`linear_u`], with an uncertain query point: adds `(dS/dx)^2 u_xq^2` (`u_xq` in the
/// unit of `x`, finite, not negative; `dS/dx` is `Linear::derivative`).
///
/// # Usage
///
/// Use it when the measured input `xq` has an uncertainty.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::linear_u_xq;
/// let (v, u) = linear_u_xq(&[0.0, 1.0], &[10.0, 20.0], &[0.0, 0.0], 0.5, 0.1)?;
/// assert_eq!((v, u), (15.0, 1.0));
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`linear_u`]; a negative or non-finite `u_xq` gives `InvalidInput`.
///
/// # See also
///
/// - [`cubic_u_xq`]: the cubic spline.
/// - [`linear_u`]: an exact query point.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#linear_u_xq`.
pub fn linear_u_xq<T: Float>(x: &[T], y: &[T], u_y: &[T], xq: T, u_xq: T) -> Result<(T, T), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_values("y", y, n)?;
    check_u("u_y", u_y, n)?;
    check_scalar("u_xq", u_xq, true)?;
    let line = Linear::new(x, y, Extrapolate::Error)?;
    let value = line.value(xq)?;
    let slope = line.derivative(xq)?;
    let i = find_interval(x, xq);
    let x0 = at(x, i)?;
    let t = (xq - x0) / (at(x, i + 1)? - x0);
    let (a, b) = ((T::ONE - t) * at(u_y, i)?, t * at(u_y, i + 1)?);
    let var = a * a + b * b + (slope * u_xq) * (slope * u_xq);
    Ok((value, finish(var)))
}

/// The covariance of the linear interpolated values at `xq1` and `xq2` from one table with
/// independent points: `sum L_i(xq1) L_i(xq2) u_i^2` (unit of `y` squared).
///
/// `u_y` has the length of `x`, finite, not negative. The covariance of a point with itself is the
/// variance of [`linear_u`].
///
/// # Usage
///
/// Use it as input of a later propagation of two results that come from one table.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::covariance_between_linear;
/// let c = covariance_between_linear(&[0.0, 1.0], &[0.2, 0.2], 0.25, 0.75)?;
/// assert!((c - 0.015_f64).abs() < 1e-15);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`linear_u`], for both query points.
///
/// # See also
///
/// - [`covariance_between_cubic`]: the cubic spline.
/// - [`linear_u`]: the variance.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#covariance_between_linear`.
pub fn covariance_between_linear<T: Float>(x: &[T], u_y: &[T], xq1: T, xq2: T) -> Result<T, Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_u("u_y", u_y, n)?;
    let cell = |q: T| -> Result<(usize, T), Error> {
        check_scalar("xq", q, false)?;
        if q < at(x, 0)? || q > at(x, n - 1)? {
            return Err(Error::OutsideGrid);
        }
        let i = find_interval(x, q);
        let x0 = at(x, i)?;
        Ok((i, (q - x0) / (at(x, i + 1)? - x0)))
    };
    let ((i1, t1), (i2, t2)) = (cell(xq1)?, cell(xq2)?);
    let term = |k: usize| -> Result<T, Error> {
        let l1 = if k == i1 {
            T::ONE - t1
        } else if k == i1 + 1 {
            t1
        } else {
            T::ZERO
        };
        let l2 = if k == i2 {
            T::ONE - t2
        } else if k == i2 + 1 {
            t2
        } else {
            T::ZERO
        };
        let u = at(u_y, k)?;
        if l1 == T::ZERO || l2 == T::ZERO {
            return Ok(T::ZERO);
        }
        Ok(l1 * l2 * (u * u))
    };
    let lo = i1.min(i2);
    let hi = (i1.max(i2) + 1).min(n - 1);
    let mut total = T::ZERO;
    for k in lo..=hi {
        total += term(k)?;
    }
    if !total.is_finite() {
        return Err(Error::OutOfRange { name: "value" });
    }
    Ok(total)
}

/// The cubic spline value at `xq` and its uncertainty for independent table points:
/// `u^2 = sum L_i^2 u_i^2`, with the weights of [`influence_weights_cubic`].
///
/// `work` has at least `4 n` entries. The cost is `n^2` operations.
///
/// # Usage
///
/// Use it for a smooth table curve with independent point uncertainties.
///
/// # Examples
///
/// ```
/// use ricemath_interp::EndCondition;
/// use ricemath_interp::uncertain::cubic_u;
/// let mut work = [0.0; 12];
/// let (v, u) = cubic_u(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &[0.1; 3], EndCondition::NotAKnot, 1.0, &mut work)?;
/// assert!((v - 1.0_f64).abs() < 1e-13 && (u - 0.1_f64).abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`influence_weights_cubic`] (with `work` of `4 n`), and for `y` and `u_y` as [`linear_u`].
///
/// # See also
///
/// - [`cubic_u_cov`]: correlated points.
/// - [`cubic_u_xq`]: an uncertain `xq`.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#cubic_u`.
pub fn cubic_u<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    end: EndCondition<T>,
    xq: T,
    work: &mut [T],
) -> Result<(T, T), Error> {
    cubic_u_xq(x, y, u_y, end, xq, T::ZERO, work)
}

/// Like [`cubic_u`], with a covariance matrix `cov` (row-major `n * n`): `u^2 = L' V L`.
///
/// # Usage
///
/// Use it when the table errors are correlated.
///
/// # Examples
///
/// ```
/// use ricemath_interp::EndCondition;
/// use ricemath_interp::uncertain::cubic_u_cov;
/// let mut cov = [0.0; 9];
/// for k in [0, 4, 8] { cov[k] = 0.01; }
/// let mut work = [0.0; 12];
/// let (_, u) = cubic_u_cov(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &cov, EndCondition::NotAKnot, 1.0, &mut work)?;
/// assert!((u - 0.1_f64).abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`cubic_u`]; `cov` of the wrong size gives `LengthMismatch`.
///
/// # See also
///
/// - [`cubic_u`]: independent points.
/// - [`linear_u_cov`]: linear interpolation.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#cubic_u_cov`.
pub fn cubic_u_cov<T: Float>(
    x: &[T],
    y: &[T],
    cov: &[T],
    end: EndCondition<T>,
    xq: T,
    work: &mut [T],
) -> Result<(T, T), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_values("y", y, n)?;
    need_work(work, 4 * n)?;
    let (w, rest) = work.split_at_mut(n);
    weights_cubic(x, end, xq, w, rest)?;
    let value = cubic_value(x, y, end, xq, rest)?.0;
    let var = var_cov(w, cov, n)?;
    Ok((value, finish(var)))
}

fn cubic_value<T: Float>(
    x: &[T],
    y: &[T],
    end: EndCondition<T>,
    xq: T,
    scratch: &mut [T],
) -> Result<(T, T), Error> {
    let n = x.len();
    let (d, rest) = scratch.split_at_mut(n);
    let scr = rest
        .get_mut(..n)
        .ok_or(Error::OutOfRange { name: "work" })?;
    cubic_spline_slopes(x, y, end, scr, d)?;
    let curve = PiecewiseCubic::new(x, y, d, Extrapolate::Error)?;
    Ok((curve.value(xq)?, curve.derivative(xq)?))
}

/// Like [`cubic_u`], with an uncertain query point: adds `(dS/dx)^2 u_xq^2`
/// (`PiecewiseCubic::derivative`).
///
/// # Usage
///
/// Use it when the measured input `xq` has an uncertainty.
///
/// # Examples
///
/// ```
/// use ricemath_interp::EndCondition;
/// use ricemath_interp::uncertain::cubic_u_xq;
/// let mut work = [0.0; 12];
/// let (_, u) = cubic_u_xq(&[0.0, 1.0, 2.0], &[0.0, 2.0, 4.0], &[0.0; 3], EndCondition::NotAKnot, 1.0, 0.1, &mut work)?;
/// assert!((u - 0.2_f64).abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`cubic_u`]; a negative or non-finite `u_xq` gives `InvalidInput`.
///
/// # See also
///
/// - [`linear_u_xq`]: linear interpolation.
/// - [`cubic_u`]: an exact query point.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#cubic_u_xq`.
pub fn cubic_u_xq<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    end: EndCondition<T>,
    xq: T,
    u_xq: T,
    work: &mut [T],
) -> Result<(T, T), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_values("y", y, n)?;
    check_u("u_y", u_y, n)?;
    check_scalar("u_xq", u_xq, true)?;
    need_work(work, 4 * n)?;
    let (w, rest) = work.split_at_mut(n);
    weights_cubic(x, end, xq, w, rest)?;
    let (value, slope) = cubic_value(x, y, end, xq, rest)?;
    let var = var_independent(w, u_y) + (slope * u_xq) * (slope * u_xq);
    Ok((value, finish(var)))
}

/// The covariance of the cubic spline values at `xq1` and `xq2` from one table with
/// independent points: `sum L_i(xq1) L_i(xq2) u_i^2`. `work` has at least `5 n` entries.
///
/// # Usage
///
/// Use it as input of a later propagation of two results from one table.
///
/// # Examples
///
/// ```
/// use ricemath_interp::EndCondition;
/// use ricemath_interp::uncertain::covariance_between_cubic;
/// let mut work = [0.0; 15];
/// let c = covariance_between_cubic(&[0.0, 1.0, 2.0], &[0.1; 3], EndCondition::NotAKnot, 1.0, 1.0, &mut work)?;
/// assert!((c - 0.01_f64).abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`cubic_u`], for both query points (`work` of `5 n`).
///
/// # See also
///
/// - [`covariance_between_linear`]: linear interpolation.
/// - [`cubic_u`]: the variance.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#covariance_between_cubic`.
pub fn covariance_between_cubic<T: Float>(
    x: &[T],
    u_y: &[T],
    end: EndCondition<T>,
    xq1: T,
    xq2: T,
    work: &mut [T],
) -> Result<T, Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_u("u_y", u_y, n)?;
    need_work(work, 5 * n)?;
    let (w1, rest) = work.split_at_mut(n);
    let (w2, rest) = rest.split_at_mut(n);
    weights_cubic(x, end, xq1, w1, rest)?;
    weights_cubic(x, end, xq2, w2, rest)?;
    let total = w1
        .iter()
        .zip(w2.iter())
        .zip(u_y)
        .fold(T::ZERO, |a, ((&p, &q), &u)| {
            if p == T::ZERO || q == T::ZERO {
                a
            } else {
                a + p * q * (u * u)
            }
        });
    if !total.is_finite() {
        return Err(Error::OutOfRange { name: "value" });
    }
    Ok(total)
}

#[derive(Clone, Copy)]
enum Rule {
    Pchip,
    Akima,
}

fn slopes_of<T: Float>(rule: Rule, x: &[T], y: &[T], d: &mut [T]) -> Result<(), Error> {
    match rule {
        Rule::Pchip => crate::pchip::pchip_slopes(x, y, d),
        Rule::Akima => crate::akima::akima_slopes(x, y, d),
    }
}

fn value_of<T: Float>(rule: Rule, x: &[T], y: &[T], d: &mut [T], xq: T) -> Result<T, Error> {
    slopes_of(rule, x, y, d)?;
    PiecewiseCubic::new(x, y, d, Extrapolate::Error)?.value(xq)
}

fn rule_u<T: Float>(
    rule: Rule,
    x: &[T],
    y: &[T],
    u_y: &[T],
    xq: T,
    u_xq: T,
    work: &mut [T],
) -> Result<(T, T, bool), Error> {
    check_grid("x", x, 2)?;
    let n = x.len();
    check_values("y", y, n)?;
    check_u("u_y", u_y, n)?;
    check_scalar("u_xq", u_xq, true)?;
    check_scalar("xq", xq, false)?;
    need_work(work, 3 * n)?;
    let (yp, rest) = work.split_at_mut(n);
    let (d, rest) = rest.split_at_mut(n);
    let d0 = rest
        .get_mut(..n)
        .ok_or(Error::OutOfRange { name: "work" })?;
    slopes_of(rule, x, y, d0)?;
    let base = PiecewiseCubic::new(x, y, d0, Extrapolate::Error)?;
    let s0 = base.value(xq)?;
    let slope = base.derivative(xq)?;
    let i = find_interval(x, xq);
    let reach = match rule {
        Rule::Pchip => 2,
        Rule::Akima => 3,
    };
    let (lo, hi) = (i.saturating_sub(reach - 1), (i + reach).min(n - 1));
    let (mut acc, mut switch) = (T::ZERO, false);
    let tenth = T::from_f64(0.1);
    let noise = T::from_f64(1e3) * T::EPSILON;
    for j in lo..=hi {
        let (yj, uj) = (at(y, j)?, at(u_y, j)?);
        if uj == T::ZERO {
            continue;
        }
        yp.copy_from_slice(y);
        put(yp, j, yj + uj)?;
        let sp = value_of(rule, x, yp, d, xq)?;
        put(yp, j, yj - uj)?;
        let sm = value_of(rule, x, yp, d, xq)?;
        let (fwd, bwd) = ((sp - s0) / uj, (s0 - sm) / uj);
        let cen = (sp - sm) / (T::TWO * uj);
        acc += (cen * uj) * (cen * uj);
        let (diff, big) = (
            (fwd - bwd).abs(),
            if fwd.abs() > bwd.abs() {
                fwd.abs()
            } else {
                bwd.abs()
            },
        );
        let floor = noise * (s0.abs() + sp.abs() + sm.abs()) / uj;
        if diff > tenth * big && diff > floor {
            switch = true;
        }
    }
    let var = acc + (slope * u_xq) * (slope * u_xq);
    Ok((s0, finish(var), switch))
}

/// The PCHIP value at `xq`, its uncertainty and the flag `rule_switch`, for independent table
/// points: the sensitivities `dS/dy_i` are central differences with the step `u_i`, for the 4
/// points that can influence `xq`.
///
/// The result is `(value, u, rule_switch)`. `rule_switch` is true when the forward and the
/// backward difference of a point differ by more than 10 %: the linear propagation is then not
/// reliable; use a Monte Carlo run instead. `work` has at least `3 n` entries. The cost is `n`
/// operations for each of the 8 evaluations.
///
/// # Usage
///
/// Use it for monotone table data with point uncertainties.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::pchip_u;
/// let mut work = [0.0; 9];
/// let (v, u, switch) = pchip_u(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &[0.01; 3], 0.5, &mut work)?;
/// assert!((v - 0.5_f64).abs() < 1e-13 && u > 0.0 && !switch);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`cubic_u`] (with `work` of `3 n`).
///
/// # See also
///
/// - [`pchip_u_xq`]: an uncertain `xq`.
/// - [`akima_u`]: the Akima rule.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#pchip_u`.
pub fn pchip_u<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    xq: T,
    work: &mut [T],
) -> Result<(T, T, bool), Error> {
    rule_u(Rule::Pchip, x, y, u_y, xq, T::ZERO, work)
}

/// Like [`pchip_u`], with an uncertain query point: adds `(dS/dx)^2 u_xq^2`.
///
/// # Usage
///
/// Use it when the measured input `xq` has an uncertainty.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::pchip_u_xq;
/// let mut work = [0.0; 9];
/// let (_, u, _) = pchip_u_xq(&[0.0, 1.0, 2.0], &[0.0, 2.0, 4.0], &[0.0; 3], 0.5, 0.1, &mut work)?;
/// assert!((u - 0.2_f64).abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`pchip_u`]; a negative or non-finite `u_xq` gives `InvalidInput`.
///
/// # See also
///
/// - [`pchip_u`]: an exact query point.
/// - [`akima_u_xq`]: the Akima rule.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#pchip_u_xq`.
pub fn pchip_u_xq<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    xq: T,
    u_xq: T,
    work: &mut [T],
) -> Result<(T, T, bool), Error> {
    rule_u(Rule::Pchip, x, y, u_y, xq, u_xq, work)
}

/// The Akima value at `xq`, its uncertainty and the flag `rule_switch`; as [`pchip_u`], for the
/// 6 points that can influence `xq` (`y_(i-2)` to `y_(i+3)`).
///
/// # Usage
///
/// Use it for table data with local bumps and point uncertainties.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::akima_u;
/// let mut work = [0.0; 18];
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
/// let (v, u, _) = akima_u(&x, &x, &[0.01; 6], 2.5, &mut work)?;
/// assert!((v - 2.5_f64).abs() < 1e-13 && u > 0.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`pchip_u`].
///
/// # See also
///
/// - [`akima_u_xq`]: an uncertain `xq`.
/// - [`pchip_u`]: the PCHIP rule.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#akima_u`.
pub fn akima_u<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    xq: T,
    work: &mut [T],
) -> Result<(T, T, bool), Error> {
    rule_u(Rule::Akima, x, y, u_y, xq, T::ZERO, work)
}

/// Like [`akima_u`], with an uncertain query point: adds `(dS/dx)^2 u_xq^2`.
///
/// # Usage
///
/// Use it when the measured input `xq` has an uncertainty.
///
/// # Examples
///
/// ```
/// use ricemath_interp::uncertain::akima_u_xq;
/// let mut work = [0.0; 18];
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
/// let (_, u, _) = akima_u_xq(&x, &x, &[0.0; 6], 2.5, 0.1, &mut work)?;
/// assert!((u - 0.1_f64).abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
///
/// - source: `First-order propagation of uncertainty through a linear map (derived for the task text; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Errors
///
/// As [`pchip_u_xq`].
///
/// # See also
///
/// - [`akima_u`]: an exact query point.
/// - [`pchip_u_xq`]: the PCHIP rule.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#akima_u_xq`.
pub fn akima_u_xq<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    xq: T,
    u_xq: T,
    work: &mut [T],
) -> Result<(T, T, bool), Error> {
    rule_u(Rule::Akima, x, y, u_y, xq, u_xq, work)
}

#[rustfmt::skip]
#[path = "generated/uncertain.rs"]
mod forms;
pub use forms::*;
