//! Cubic smoothing splines for noisy data, without allocation.
//!
//! For points `(x_i, y_i)` with weights `w_i > 0` (`i = 0 .. n-1`, `n >= 3`) the smoothing spline
//! `g` minimises
//! `sum_i w_i (y_i - g(x_i))^2 + lambda * integral (g''(x))^2 dx`
//! over all functions with a square-integrable second derivative. The minimiser is the natural
//! cubic spline (second derivative 0 at both ends) through the fitted values `g_i = g(x_i)`.
//! Units: `x` in one unit, `y` and `g` in another; `w` in 1 per `y^2` (a weight of 1 for every
//! point when `w` is `None`); `lambda` in `x^3 w`, so that `lambda g''^2 x` has the unit of
//! `w y^2`.
//!
//! # Method
//! With `h_i = x_(i+1) - x_i` and the second derivatives `gamma_i = g''(x_i)` (`gamma_0 =
//! gamma_(n-1) = 0`), continuity of `g'` gives `R gamma = Q^T g` for the interior knots, where
//! `Q^T g` has the entries `(g_(j+2) - g_(j+1)) / h_(j+1) - (g_(j+1) - g_j) / h_j` and `R` is
//! tridiagonal with `(h_j + h_(j+1)) / 3` on the diagonal and `h_(j+1) / 6` next to it. The
//! integral of `g''^2` is `gamma^T R gamma`. Setting the derivative of the objective to 0
//! gives `g = y - lambda W^-1 Q gamma` and `(R + lambda Q^T W^-1 Q) gamma = Q^T y`, a symmetric
//! positive definite system with 5 bands. It is solved by `L D L^T` in time proportional to `n`.
//! The effective degrees of freedom are the trace of the hat matrix, `edf = n - lambda
//! tr(W^-1 Q M^-1 Q^T)` with `M` the system matrix; the band of `M^-1` that the trace needs
//! comes from the recursion `Z = D^-1 L^-1 + (I - L^T) Z`, also in time proportional to `n`.
//!
//! The caller gives the work slice; [`smoothing_spline_work_len`] gives its length. The result
//! is the fitted values and the slopes at the knots: use them with `PiecewiseCubic::new(x, fit,
//! slopes, ..)` to evaluate the curve, its derivative and its integral.
//!
//! The three ways to choose `lambda` are separate functions: [`smoothing_spline_lambda`] (given),
//! [`smoothing_spline_sse`] (the squared error is given) and [`smoothing_spline_gcv`]
//! (generalised cross-validation). The search for `lambda` is on a scale `lambda_0` built from
//! the data (the ratio of the traces of `R` and `Q^T W^-1 Q`) and covers `lambda_0` times
//! `10^-d` to `10^d` with `d = 13` for `f64` and `d = 6` for `f32` (a quarter of the mantissa
//! digits).
//!
//! Uncertainty versions (`_u`): the crate has no `_u` function, so none is added. The fitted
//! values are linear in `y`, `g = A y` with the hat matrix `A`, so `var g = A diag(sigma^2) A^T`
//! is a first-order rule; it needs the band of the hat matrix and is a later row (see
//! `docs/expansion/smoothing-splines-rs.md`).

use crate::grid::{check_grid, check_values};
use crate::{Error, Float};

/// Work slice length factor: `7 (n - 2)` values are used; `7 n` is given.
const WORK_FACTOR: usize = 7;

/// The result of a smoothing spline fit.
///
/// # Citation
/// - source: `Smoothing spline: penalised least squares with the integral of the squared second derivative (derived from the definition; for example Reinsch 1967, Green and Silverman 1994)`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmoothingFit<T> {
    /// The smoothing parameter used.
    lambda: T,
    /// The effective degrees of freedom, the trace of the hat matrix: `n` for `lambda = 0` and
    /// 2 (a line) for a very large `lambda`.
    edf: T,
    /// The weighted squared error `sum w_i (y_i - g_i)^2` of the fit.
    sse: T,
}

impl<T: Float> SmoothingFit<T> {
    /// The smoothing parameter `lambda` used (unit `x^3` per weight).
    ///
    /// # Usage
    ///
    /// Read the `lambda` that [`smoothing_spline_sse`] or [`smoothing_spline_gcv`] chose; for
    /// [`smoothing_spline_lambda`] it is the value given.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::smoothing::smoothing_spline_lambda;
    /// let x = [0.0_f64, 1.0, 2.0];
    /// let (mut f, mut s, mut w) = ([0.0; 3], [0.0; 3], [0.0; 21]);
    /// let r = smoothing_spline_lambda(&x, &[0.0, 1.0, 0.0], None, 0.0, &mut f, &mut s, &mut w)?;
    /// assert_eq!(r.lambda(), 0.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`edf`](Self::edf): the effective degrees of freedom.
    /// - [`sse`](Self::sse): the squared error.
    ///
    /// # Citation
    /// - source: `Smoothing spline: penalised least squares with the integral of the squared second derivative (derived from the definition; for example Reinsch 1967, Green and Silverman 1994)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # References
    ///
    /// - Method: `docs/methods/smoothing.md#smoothingfit-accessors`.
    #[must_use]
    pub fn lambda(&self) -> T {
        self.lambda
    }

    /// The effective degrees of freedom `edf`, the trace of the hat matrix: `n` for
    /// `lambda = 0` and 2 (a line) for a very large `lambda`.
    ///
    /// # Usage
    ///
    /// A measure of how flexible the fit is: the nearer to `n`, the closer the curve is to the
    /// points; 2 is a straight line.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::smoothing::smoothing_spline_lambda;
    /// let x = [0.0_f64, 1.0, 2.0];
    /// let (mut f, mut s, mut w) = ([0.0; 3], [0.0; 3], [0.0; 21]);
    /// let r = smoothing_spline_lambda(&x, &[0.0, 1.0, 0.0], None, 0.0, &mut f, &mut s, &mut w)?;
    /// assert_eq!(r.edf(), 3.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`lambda`](Self::lambda): the smoothing parameter.
    /// - [`sse`](Self::sse): the squared error.
    ///
    /// # Citation
    /// - source: `Smoothing spline: penalised least squares with the integral of the squared second derivative (derived from the definition; for example Reinsch 1967, Green and Silverman 1994)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # References
    ///
    /// - Method: `docs/methods/smoothing.md#smoothingfit-accessors`.
    #[must_use]
    pub fn edf(&self) -> T {
        self.edf
    }

    /// The weighted squared error `sum w_i (y_i - g_i)^2` of the fit (unit `w y^2`).
    ///
    /// # Usage
    ///
    /// With weights `1 / sigma^2` the result is the chi-squared of the fit.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_interp::smoothing::smoothing_spline_lambda;
    /// let x = [0.0_f64, 1.0, 2.0];
    /// let (mut f, mut s, mut w) = ([0.0; 3], [0.0; 3], [0.0; 21]);
    /// let r = smoothing_spline_lambda(&x, &[0.0, 1.0, 0.0], None, 0.0, &mut f, &mut s, &mut w)?;
    /// assert_eq!(r.sse(), 0.0);
    /// # Ok::<(), ricemath_interp::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`lambda`](Self::lambda): the smoothing parameter.
    /// - [`edf`](Self::edf): the effective degrees of freedom.
    ///
    /// # Citation
    /// - source: `Smoothing spline: penalised least squares with the integral of the squared second derivative (derived from the definition; for example Reinsch 1967, Green and Silverman 1994)`
    /// - locator: `missing`
    /// - read: `none`
    ///
    /// # References
    ///
    /// - Method: `docs/methods/smoothing.md#smoothingfit-accessors`.
    #[must_use]
    pub fn sse(&self) -> T {
        self.sse
    }
}

fn rd<T: Float>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or(T::ZERO)
}

fn wr<T: Float>(v: &mut [T], i: usize, x: T) {
    if let Some(slot) = v.get_mut(i) {
        *slot = x;
    }
}

fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The number of values of the work slice that the three functions need for `n` points.
///
/// # Usage
///
/// Units: a count. For `n = 0` the result is 0; a call with fewer than 3 points is an error.
/// Give a work slice of at least this length to the three smoothing functions.
///
/// # Examples
///
/// ```
/// use ricemath_interp::smoothing::smoothing_spline_work_len;
/// assert_eq!(smoothing_spline_work_len(10), 70);
/// ```
///
/// # See also
///
/// - [`smoothing_spline_lambda`]: the fit for a given `lambda`.
/// - [`smoothing_spline_sse`]: the fit for a given squared error.
/// - [`smoothing_spline_gcv`]: the fit with cross-validation.
///
/// # Citation
/// - source: `no formula: size of the banded work storage`
/// - locator: `missing`
/// - read: `none`
///
/// # References
///
/// - Method: `docs/methods/smoothing.md#smoothing_spline_work_len`.
#[must_use]
pub fn smoothing_spline_work_len(n: usize) -> usize {
    n.saturating_mul(WORK_FACTOR)
}

fn iw<T: Float>(w: Option<&[T]>, i: usize) -> T {
    match w {
        Some(s) => T::ONE / rd(s, i),
        None => T::ONE,
    }
}

fn inv_h<T: Float>(x: &[T], i: usize) -> T {
    T::ONE / (rd(x, i + 1) - rd(x, i))
}

/// Entry `Q[j + r, j]` of the second-difference matrix: row offset `r` of column `j`.
fn qv<T: Float>(x: &[T], j: usize, r: usize) -> T {
    match r {
        0 => inv_h(x, j),
        1 => -(inv_h(x, j) + inv_h(x, j + 1)),
        2 => inv_h(x, j + 1),
        _ => T::ZERO,
    }
}

/// Entry `(j, j + d)` of `Q^T W^-1 Q`.
fn b_entry<T: Float>(x: &[T], w: Option<&[T]>, j: usize, d: usize) -> T {
    let mut s = T::ZERO;
    for r in d..3 {
        s += qv(x, j, r) * qv(x, j + d, r - d) * iw(w, j + r);
    }
    s
}

struct Check {
    m: usize,
}

fn check_all<T: Float>(
    x: &[T],
    y: &[T],
    w: Option<&[T]>,
    fit: &[T],
    slopes: &[T],
    work: &[T],
) -> Result<Check, Error> {
    check_grid("x", x, 3)?;
    let n = x.len();
    check_values("y", y, n)?;
    if let Some(s) = w {
        check_values("w", s, n)?;
        if s.iter().any(|&v| v <= T::ZERO) {
            return Err(bad("w", "weights must be greater than 0"));
        }
    }
    if fit.len() != n {
        return Err(Error::LengthMismatch {
            name: "fit",
            expected: n,
            got: fit.len(),
        });
    }
    if slopes.len() != n {
        return Err(Error::LengthMismatch {
            name: "slopes",
            expected: n,
            got: slopes.len(),
        });
    }
    let needed = smoothing_spline_work_len(n);
    if work.len() < needed {
        return Err(Error::BufferTooShort {
            name: "work",
            needed,
            got: work.len(),
        });
    }
    Ok(Check { m: n - 2 })
}

/// The scale of `lambda`: the trace of `R` over the trace of `Q^T W^-1 Q`.
fn lambda_scale<T: Float>(x: &[T], w: Option<&[T]>, m: usize) -> T {
    let (mut tr, mut tb) = (T::ZERO, T::ZERO);
    for j in 0..m {
        tr += (T::ONE / inv_h(x, j) + T::ONE / inv_h(x, j + 1)) / T::THREE;
        tb += b_entry(x, w, j, 0);
    }
    tr / tb
}

/// What one solve gives: the squared error and the degrees of freedom the fit does not use.
struct Solved<T> {
    lambda: T,
    sse: T,
    /// `n - edf`, computed as `lambda * trace` so it does not lose digits for a small `lambda`.
    dof_res: T,
}

/// Writes the bands 0 to 2 of `M` and the right side `Q^T y` into the work slice.
fn assemble<T: Float>(x: &[T], y: &[T], w: Option<&[T]>, lambda: T, work: &mut [T], m: usize) {
    let g0 = 3 * m;
    for j in 0..m {
        let rd0 = (T::ONE / inv_h(x, j) + T::ONE / inv_h(x, j + 1)) / T::THREE;
        wr(work, j, rd0 + lambda * b_entry(x, w, j, 0));
        let (a1, a2) = if j + 1 < m {
            (
                T::ONE / inv_h(x, j + 1) / (T::TWO * T::THREE) + lambda * b_entry(x, w, j, 1),
                if j + 2 < m {
                    lambda * b_entry(x, w, j, 2)
                } else {
                    T::ZERO
                },
            )
        } else {
            (T::ZERO, T::ZERO)
        };
        wr(work, m + j, a1);
        wr(work, 2 * m + j, a2);
        let mut s = T::ZERO;
        for r in 0..3 {
            s += qv(x, j, r) * rd(y, j + r);
        }
        wr(work, g0 + j, s);
    }
}

/// Factors `M = L D L^T` in place (band 0 becomes `D`, bands 1 and 2 the columns of `L`) and
/// solves for `gamma`, which replaces the right side.
fn factor<T: Float>(work: &mut [T], m: usize) -> Result<(), Error> {
    let g0 = 3 * m;
    for j in 0..m {
        let d = rd(work, j);
        if !(d > T::ZERO && d.is_finite()) {
            return Err(Error::OutOfRange { name: "lambda" });
        }
        let (c1, c2) = (rd(work, m + j), rd(work, 2 * m + j));
        let (l1, l2) = (c1 / d, c2 / d);
        if j + 1 < m {
            wr(work, j + 1, rd(work, j + 1) - l1 * c1);
            wr(work, m + j + 1, rd(work, m + j + 1) - l2 * c1);
        }
        if j + 2 < m {
            wr(work, j + 2, rd(work, j + 2) - l2 * c2);
        }
        wr(work, m + j, l1);
        wr(work, 2 * m + j, l2);
    }
    // L u = b, u / D, L^T gamma = u.
    for j in 0..m {
        let u = rd(work, g0 + j);
        wr(work, g0 + j + 1, rd(work, g0 + j + 1) - rd(work, m + j) * u);
        if j + 2 < m {
            wr(
                work,
                g0 + j + 2,
                rd(work, g0 + j + 2) - rd(work, 2 * m + j) * u,
            );
        }
    }
    for j in (0..m).rev() {
        let v = rd(work, g0 + j) / rd(work, j)
            - rd(work, m + j) * rd(work, g0 + j + 1)
            - rd(work, 2 * m + j) * rd(work, g0 + j + 2);
        wr(work, g0 + j, v);
    }
    Ok(())
}

/// Solves the system at `lambda`. The work slice holds, in blocks of `m` values: the bands 0
/// to 2 of `M` (then `D` and `L`), `gamma`, and the bands 0 to 2 of `M^-1`.
fn solve<T: Float>(
    x: &[T],
    y: &[T],
    w: Option<&[T]>,
    lambda: T,
    work: &mut [T],
    m: usize,
) -> Result<Solved<T>, Error> {
    assemble(x, y, w, lambda, work, m);
    factor(work, m)?;
    let g0 = 3 * m;
    // The bands of M^-1 (Z): z0 = diagonal, z1, z2 = the entries 1 and 2 above it.
    let z = 4 * m;
    for i in (0..m).rev() {
        let (l1, l2) = (rd(work, m + i), rd(work, 2 * m + i));
        let z1 = -(l1 * rd(work, z + i + 1) + l2 * rd(work, z + m + i + 1));
        let z2 = -(l1 * rd(work, z + m + i + 1) + l2 * rd(work, z + i + 2));
        wr(work, z + m + i, z1);
        wr(work, z + 2 * m + i, z2);
        wr(work, z + i, T::ONE / rd(work, i) - l1 * z1 - l2 * z2);
    }
    // The trace and the squared error.
    let n = m + 2;
    let (mut tr, mut ss) = (T::ZERO, T::ZERO);
    for i in 0..n {
        let first = i.saturating_sub(2);
        let last = i.min(m.saturating_sub(1));
        let (mut quad, mut v) = (T::ZERO, T::ZERO);
        for j in first..=last {
            let qj = qv(x, j, i - j);
            v += qj * rd(work, g0 + j);
            for k in first..=last {
                let (lo, hi) = if j <= k { (j, k) } else { (k, j) };
                quad += qj * qv(x, k, i - k) * rd(work, z + (hi - lo) * m + lo);
            }
        }
        let c = iw(w, i);
        tr += c * quad;
        ss += c * v * v;
    }
    let sse = lambda * lambda * ss;
    let dof_res = lambda * tr;
    if !(sse.is_finite() && dof_res.is_finite()) {
        return Err(Error::OutOfRange { name: "lambda" });
    }
    Ok(Solved {
        lambda,
        sse,
        dof_res,
    })
}

/// Writes the fitted values and the slopes of the last solve and gives the result.
fn emit<T: Float>(
    x: &[T],
    y: &[T],
    w: Option<&[T]>,
    solved: &Solved<T>,
    work: &[T],
    fit: &mut [T],
    slopes: &mut [T],
) -> Result<SmoothingFit<T>, Error> {
    let n = x.len();
    let m = n - 2;
    let lambda = solved.lambda;
    let g0 = 3 * m;
    let gam = |p: usize| -> T {
        if p == 0 || p > m {
            T::ZERO
        } else {
            rd(work, g0 + p - 1)
        }
    };
    for i in 0..n {
        let first = i.saturating_sub(2);
        let last = i.min(m.saturating_sub(1));
        let mut v = T::ZERO;
        for j in first..=last {
            v += qv(x, j, i - j) * rd(work, g0 + j);
        }
        wr(fit, i, rd(y, i) - lambda * v * iw(w, i));
    }
    for i in 0..n - 1 {
        let h = rd(x, i + 1) - rd(x, i);
        let secant = (rd(fit, i + 1) - rd(fit, i)) / h;
        let d = secant - h * (T::TWO * gam(i) + gam(i + 1)) / (T::TWO * T::THREE);
        wr(slopes, i, d);
        if i + 2 == n {
            let dl = secant + h * (gam(i) + T::TWO * gam(i + 1)) / (T::TWO * T::THREE);
            wr(slopes, i + 1, dl);
        }
    }
    if !(fit.iter().all(|v| v.is_finite()) && slopes.iter().all(|v| v.is_finite())) {
        return Err(Error::OutOfRange { name: "fit" });
    }
    Ok(SmoothingFit {
        lambda: solved.lambda,
        edf: T::from_u32(u32::try_from(n).unwrap_or(u32::MAX)) - solved.dof_res,
        sse: solved.sse,
    })
}

/// The smoothing spline for a given `lambda`.
///
/// # Usage
///
/// Plain call: `smoothing_spline_lambda(&x, &y, None, lambda, &mut fit, &mut slopes, &mut work)`
/// with unit weights. With weights, pass `Some(&w)`, one value greater than 0 for each point
/// (for example `1 / sigma^2`).
///
/// - `x`: strictly increasing, at least 3 points, finite.
/// - `y`: `x.len()` finite values.
/// - `w`: `None` or `x.len()` weights greater than 0.
/// - `lambda`: 0 or more; 0 gives the natural interpolating spline, a very large value gives the
///   weighted least-squares line.
/// - `fit` and `slopes` (output): `x.len()` values each, the fitted values and the slopes of
///   the spline at the knots.
/// - `work`: at least [`smoothing_spline_work_len`]`(x.len())` values.
///
/// The result has `lambda`, the effective degrees of freedom `edf` and the weighted squared
/// error `sse`. The time is proportional to `n`.
///
/// # Errors
///
/// [`Error::TooFewPoints`], [`Error::NotIncreasing`], [`Error::NotFinite`],
/// [`Error::LengthMismatch`], [`Error::BufferTooShort`], [`Error::InvalidInput`] (`lambda` is
/// negative or not finite, or a weight is not greater than 0) and [`Error::OutOfRange`] (the
/// system is not solvable in the float type, for example for a `lambda` that overflows).
///
/// # See also
///
/// - [`smoothing_spline_sse`]: `lambda` from a squared-error target.
/// - [`smoothing_spline_gcv`]: `lambda` by cross-validation.
/// - [`smoothing_spline_work_len`]: the length of `work`.
///
/// # Examples
///
/// ```
/// use ricemath_interp::smoothing::{smoothing_spline_lambda, smoothing_spline_work_len};
/// // Points on a line stay on the line for every lambda.
/// let x = [0.0_f64, 1.0, 2.0, 3.0];
/// let y = [1.0, 3.0, 5.0, 7.0];
/// let (mut fit, mut slopes) = ([0.0; 4], [0.0; 4]);
/// let mut work = [0.0; 28];
/// assert_eq!(smoothing_spline_work_len(4), 28);
/// let r = smoothing_spline_lambda(&x, &y, None, 0.5, &mut fit, &mut slopes, &mut work)?;
/// assert!((fit[2] - 5.0).abs() < 1e-12 && (slopes[0] - 2.0).abs() < 1e-12);
/// assert!(r.sse() < 1e-20 && r.edf() > 2.0 && r.edf() < 4.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
/// - source: `Smoothing spline: penalised least squares with the integral of the squared second derivative (derived from the definition; for example Reinsch 1967, Green and Silverman 1994)`
/// - locator: `missing`
/// - read: `none`
///
/// # References
///
/// - Method: `docs/methods/smoothing.md#smoothing_spline_lambda`.
/// - Source: Reinsch (1967), Numerische Mathematik 10(3), 177-183, doi:10.1007/bf02162161. Role: formula. Locator: missing. Read: none, not read.
/// - Source: Green and Silverman (1994), Springer US, doi:10.1007/978-1-4899-4473-3. Role: formula. Locator: missing. Read: none, not read.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn smoothing_spline_lambda<T: Float>(
    x: &[T],
    y: &[T],
    w: Option<&[T]>,
    lambda: T,
    fit: &mut [T],
    slopes: &mut [T],
    work: &mut [T],
) -> Result<SmoothingFit<T>, Error> {
    let c = check_all(x, y, w, fit, slopes, work)?;
    if !(lambda.is_finite() && lambda >= T::ZERO) {
        return Err(bad("lambda", "must be finite and not negative"));
    }
    let s = solve(x, y, w, lambda, work, c.m)?;
    emit(x, y, w, &s, work, fit, slopes)
}

/// The decades of the search for `lambda` on each side of the scale.
fn decades<T: Float>() -> u32 {
    T::MANTISSA_DIGITS / 4
}

fn power_of_ten<T: Float>(d: u32) -> T {
    let mut p = T::ONE;
    for _ in 0..d {
        p = p * T::from_u32(10);
    }
    p
}

/// The geometric mean of two positive values.
fn geo<T: Float>(a: T, b: T) -> T {
    a.sqrt() * b.sqrt()
}

/// The smoothing spline whose weighted squared error is `target`.
///
/// The squared error `sum w_i (y_i - g_i)^2` grows with `lambda` from 0 (interpolation) to
/// that of the weighted least-squares line, so the `lambda` for a `target` is unique. It is
/// found by bisection of `log lambda` in time proportional to `n` (about 100 solves).
///
/// # Usage
///
/// - `target`: greater than 0 and less than the squared error of the least-squares line; it
///   must also be above the error at the lower end of the search range
///   (`lambda_0 10^-d`, see the module docs), else the error says to use [`smoothing_spline_lambda`]
///   with 0.
/// - The other arguments are those of [`smoothing_spline_lambda`] without `lambda`.
///
/// The result has the `lambda` found; its `sse` equals `target` to about 1e-9 relative (f64).
///
/// # Errors
///
/// Those of [`smoothing_spline_lambda`] and [`Error::InvalidInput`] for a `target` that is not
/// finite, not greater than 0, or outside the range that a `lambda` can reach.
///
/// # See also
///
/// - [`smoothing_spline_lambda`]: the fit for a given `lambda`.
/// - [`smoothing_spline_gcv`]: `lambda` by cross-validation.
///
/// # Examples
///
/// ```
/// use ricemath_interp::smoothing::{smoothing_spline_sse, smoothing_spline_work_len};
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
/// let y = [0.1, 0.9, 2.2, 2.9, 4.1];
/// let (mut fit, mut slopes) = ([0.0; 5], [0.0; 5]);
/// let mut work = vec![0.0; smoothing_spline_work_len(5)];
/// let r = smoothing_spline_sse(&x, &y, None, 0.01, &mut fit, &mut slopes, &mut work)?;
/// assert!((r.sse() - 0.01).abs() < 1e-8 && r.lambda() > 0.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
/// - source: `Smoothing spline: penalised least squares with the integral of the squared second derivative (derived from the definition; for example Reinsch 1967, Green and Silverman 1994)`
/// - locator: `missing`
/// - read: `none`
///
/// # References
///
/// - Method: `docs/methods/smoothing.md#smoothing_spline_sse`.
/// - Source: Reinsch (1967), Numerische Mathematik 10(3), 177-183, doi:10.1007/bf02162161. Role: formula. Locator: missing. Read: none, not read.
/// - Source: Green and Silverman (1994), Springer US, doi:10.1007/978-1-4899-4473-3. Role: formula. Locator: missing. Read: none, not read.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn smoothing_spline_sse<T: Float>(
    x: &[T],
    y: &[T],
    w: Option<&[T]>,
    target: T,
    fit: &mut [T],
    slopes: &mut [T],
    work: &mut [T],
) -> Result<SmoothingFit<T>, Error> {
    let c = check_all(x, y, w, fit, slopes, work)?;
    if !(target.is_finite() && target > T::ZERO) {
        return Err(bad("target", "must be finite and greater than 0"));
    }
    let span = power_of_ten::<T>(decades::<T>());
    let l0 = lambda_scale(x, w, c.m);
    let (mut lo, mut hi) = (l0 / span, l0 * span);
    if solve(x, y, w, lo, work, c.m)?.sse >= target {
        return Err(bad(
            "target",
            "below the error at the smallest lambda of the search: use lambda 0",
        ));
    }
    if solve(x, y, w, hi, work, c.m)?.sse <= target {
        return Err(bad(
            "target",
            "not below the squared error of the least-squares line",
        ));
    }
    for _ in 0..100 {
        let mid = geo(lo, hi);
        if solve(x, y, w, mid, work, c.m)?.sse < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let lambda = geo(lo, hi);
    let s = solve(x, y, w, lambda, work, c.m)?;
    emit(x, y, w, &s, work, fit, slopes)
}

/// The generalised cross-validation score `n sse / (n - edf)^2` at `lambda`.
fn gcv_score<T: Float>(
    x: &[T],
    y: &[T],
    w: Option<&[T]>,
    lambda: T,
    work: &mut [T],
    m: usize,
) -> Result<T, Error> {
    let s = solve(x, y, w, lambda, work, m)?;
    if s.dof_res > T::ZERO {
        let n = T::from_u32(u32::try_from(m + 2).unwrap_or(u32::MAX));
        Ok(n * s.sse / (s.dof_res * s.dof_res))
    } else {
        Ok(T::MAX)
    }
}

/// The smoothing spline whose `lambda` minimises the generalised cross-validation score
/// `V(lambda) = n sum w_i (y_i - g_i)^2 / (n - edf)^2`.
///
/// The score is scanned at two points per decade of `lambda` over the search range (module
/// docs), then the best interval is narrowed by 30 halvings (about 110 solves in all, time
/// proportional to `n`).
///
/// # Usage
///
/// The minimum is found to about 1e-8 relative in `lambda` (the score is
/// flat there). A score with several local minima gives the best on the scan. When the best
/// score is at an end of the range (the data look like a line, or like exact values) that end
/// `lambda` is returned.
///
/// The arguments are those of [`smoothing_spline_lambda`] without `lambda`. The result has the
/// `lambda` found. With `n` points, `n - edf` must be above 0: the score of an exactly
/// interpolated fit is not defined and is not chosen.
///
/// # Errors
///
/// Those of [`smoothing_spline_lambda`].
///
/// # See also
///
/// - [`smoothing_spline_lambda`]: the fit for a given `lambda`.
/// - [`smoothing_spline_sse`]: `lambda` from a squared-error target.
///
/// # Examples
///
/// ```
/// use ricemath_interp::smoothing::{smoothing_spline_gcv, smoothing_spline_work_len};
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
/// let y = [0.1, 0.8, 2.3, 2.9, 4.2, 4.9, 6.1];
/// let (mut fit, mut slopes) = ([0.0; 7], [0.0; 7]);
/// let mut work = vec![0.0; smoothing_spline_work_len(7)];
/// let r = smoothing_spline_gcv(&x, &y, None, &mut fit, &mut slopes, &mut work)?;
/// assert!(r.lambda() > 0.0 && r.edf() > 2.0 - 1e-6 && r.edf() < 7.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Citation
/// - source: `Generalised cross-validation for smoothing splines (Craven and Wahba, 1979), the score as defined; the equations of the fit are derived from the definition`
/// - locator: `missing`
/// - read: `none`
///
/// # References
///
/// - Method: `docs/methods/smoothing.md#smoothing_spline_gcv`.
/// - Source: Craven and Wahba (1978), Numerische Mathematik 31(4), 377-403, doi:10.1007/bf01404567. Role: formula. Locator: missing. Read: none, not read.
/// - Note: The spec and the code say Craven and Wahba, 1979; Crossref gives the year 1978 (Numerische Mathematik 31(4), 377-403). The work key keeps the spec year and the data are those of Crossref.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn smoothing_spline_gcv<T: Float>(
    x: &[T],
    y: &[T],
    w: Option<&[T]>,
    fit: &mut [T],
    slopes: &mut [T],
    work: &mut [T],
) -> Result<SmoothingFit<T>, Error> {
    let c = check_all(x, y, w, fit, slopes, work)?;
    let d = decades::<T>();
    let step = T::from_u32(10).sqrt();
    let l0 = lambda_scale(x, w, c.m);
    let lo = l0 / power_of_ten::<T>(d);
    let (mut best, mut best_v, mut last) = (lo, T::MAX, lo);
    let mut lam = lo;
    for k in 0..=4 * d {
        let v = gcv_score(x, y, w, lam, work, c.m)?;
        if v < best_v {
            best = lam;
            best_v = v;
        }
        last = lam;
        if k < 4 * d {
            lam = lam * step;
        }
    }
    // The bracket (a, b, c) holds the best score at b.
    let mut a = if best > lo { best / step } else { best };
    let mut cc = if best < last { best * step } else { best };
    let mut b = best;
    let mut vb = best_v;
    for _ in 0..30 {
        let l = geo(a, b);
        let r = geo(b, cc);
        let vl = gcv_score(x, y, w, l, work, c.m)?;
        let vr = gcv_score(x, y, w, r, work, c.m)?;
        if vl < vb && vl <= vr {
            cc = b;
            b = l;
            vb = vl;
        } else if vr < vb {
            a = b;
            b = r;
            vb = vr;
        } else {
            a = l;
            cc = r;
        }
    }
    let s = solve(x, y, w, b, work, c.m)?;
    emit(x, y, w, &s, work, fit, slopes)
}
