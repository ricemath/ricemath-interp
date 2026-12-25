//! Interpolation between scattered points in 1, 2 and 3 dimensions: radial basis functions
//! (RBF) and inverse-distance weighting (IDW).
//!
//! **Points.** `pts` holds `n` points in row-major order: point `i` is `pts[i * dim .. (i + 1) * dim]`,
//! with `dim` 1, 2 or 3. `y` holds the `n` values. The points need not be sorted or on a grid.
//! Two equal points give [`Error::DuplicatePoints`] with both indices. The crate allocates
//! nothing: the caller gives `work` and `coef`.
//!
//! **RBF model.** The interpolant is `s(p) = sum_i c_i phi(|p - x_i|) + q(p)`, where `q` is a
//! polynomial tail. The fit solves the symmetric system
//! `[A + lambda I, P; P^T, 0] [c; b] = [y; 0]` with `A_ij = phi(|x_i - x_j|)`, `P` the tail basis at
//! the points and `lambda` the smoothing value (0 gives an interpolant). The side conditions
//! `P^T c = 0` make the system solvable for the conditionally positive definite kernels.
//!
//! | [`Kernel`] | `phi(r)` | tail | needs |
//! |---|---|---|---|
//! | `ThinPlate` | `r^2 ln r` (0 at 0) | `1, x, y, z` (degree 1) | `shape` is not used |
//! | `Cubic` | `r^3` | `1, x, y, z` (degree 1) | `shape` is not used |
//! | `Gaussian` | `exp(-(e r)^2)` | none | `shape` `e > 0` |
//! | `Multiquadric` | `sqrt(1 + (e r)^2)` | `1` (degree 0) | `shape` `e > 0` |
//!
//! The tail has [`rbf_tail_len`] terms in the order constant, then one for each coordinate.
//! Thin-plate and cubic reproduce a linear function exactly (up to rounding): the tail holds it
//! and `c` is 0.
//!
//! **Fit and evaluation.** [`rbf_fit`] fills `coef` (length [`rbf_coef_len`]: the `n` weights `c`
//! then the tail) from a `work` slice of length [`rbf_work_len`]. [`rbf_value`] then costs
//! `O(n)` for one point and needs no work memory.
//!
//! **Memory and time.** With `N = n + tail`, the fit stores an `N x N` matrix: `8 N^2` bytes in
//! `f64` (`4 N^2` in `f32`) and does about `2 N^3 / 3` multiplications and additions (Gaussian
//! elimination with row pivoting). A sensible largest `n` is about 1000 (8 MB, about 0.7
//! seconds in `f64`); `n` up to 2000 works but takes 32 MB and several seconds. `f32` is
//! sensible up to about `n = 200`.
//!
//! **Condition.** [`rbf_fit`] returns an estimate of the condition number: the ratio of the
//! largest to the smallest absolute pivot. When this estimate times the unit roundoff is 0.01
//! or more, or a pivot is 0, it returns [`Error::IllConditioned`] and no coefficients are
//! valid. Scale the coordinates to about unit size and avoid a shape value so small (Gaussian,
//! multiquadric) that the kernel is nearly flat.
//!
//! **Units.** Points and `shape` (as 1 / length) share the unit of the coordinates; values and
//! results have the unit of `y`; `smoothing` has the unit of `y` per the kernel value, and
//! is the same number as added to the diagonal of `A`.
//!
//! **Uncertainty versions (`_u`).** The crate has no `_u` function, so none is added. A
//! first-order rule exists (the result is linear in `y`: `s(p) = w(p)^T y`, so
//! `var s = sum w_i^2 var y_i` for independent errors), but without the family of `_u`
//! functions in the crate it is left out.
//!
//! # Citation
//! Radial basis function interpolation, derived from the definition (a linear combination of
//! translated radial kernels that matches the data): see each function.

use crate::error::{all_finite, check_point};
use crate::grid::get;
use crate::{Error, Float};

/// The radial kernel of an RBF model.
///
/// # Citation
/// - source: `Radial basis function interpolation and inverse-distance weighting (derived from the definition; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kernel {
    /// `phi(r) = r^2 ln r`, with a degree 1 tail.
    ThinPlate,
    /// `phi(r) = r^3`, with a degree 1 tail.
    Cubic,
    /// `phi(r) = exp(-(e r)^2)`, no tail; needs the shape `e > 0`.
    Gaussian,
    /// `phi(r) = sqrt(1 + (e r)^2)`, with a constant tail; needs the shape `e > 0`.
    Multiquadric,
}

// The whole part of log10(v) for v >= 1; `u32::MAX` when v is infinite or NaN.
fn log10_floor(v: f64) -> u32 {
    if !v.is_finite() {
        return u32::MAX;
    }
    let mut k = 0_u32;
    let mut q = v;
    while q >= 10.0 {
        q /= 10.0;
        k += 1;
    }
    k
}

fn check_dim(dim: usize) -> Result<(), Error> {
    if (1..=3).contains(&dim) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "dim",
            reason: "the dimension must be 1, 2 or 3",
        })
    }
}

/// The number of tail terms of a kernel in `dim` dimensions: thin-plate and cubic `dim + 1`,
/// multiquadric 1, Gaussian 0.
///
/// # Usage
/// Use it to size the part of `coef` after the `n` weights. `dim` is 1, 2 or 3; any other
/// value gives `dim + 1` or `0` as the rule says and [`rbf_fit`] rejects it.
///
/// ```
/// use ricemath_interp::scattered::{Kernel, rbf_tail_len};
/// assert_eq!(rbf_tail_len(Kernel::ThinPlate, 2), 3);
/// assert_eq!(rbf_tail_len(Kernel::Gaussian, 2), 0);
/// ```
///
/// # Citation
/// - source: `Radial basis function interpolation and inverse-distance weighting (derived from the definition; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`rbf_coef_len`]: the length of `coef`.
///
/// # References
///
/// - Method: `docs/methods/scattered.md#rbf_tail_len`.
#[must_use]
pub fn rbf_tail_len(kernel: Kernel, dim: usize) -> usize {
    match kernel {
        Kernel::ThinPlate | Kernel::Cubic => dim + 1,
        Kernel::Multiquadric => 1,
        Kernel::Gaussian => 0,
    }
}

/// The length of `coef` for `n` points: `n + rbf_tail_len(kernel, dim)`.
///
/// # Usage
/// `n` is the number of points. The result is a count of numbers.
///
/// ```
/// use ricemath_interp::scattered::{Kernel, rbf_coef_len};
/// assert_eq!(rbf_coef_len(Kernel::Cubic, 3, 10), 14);
/// ```
///
/// # Citation
/// - source: `Radial basis function interpolation and inverse-distance weighting (derived from the definition; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`rbf_work_len`]: the length of `work`.
///
/// # References
///
/// - Method: `docs/methods/scattered.md#rbf_coef_len`.
#[must_use]
pub fn rbf_coef_len(kernel: Kernel, dim: usize, n: usize) -> usize {
    n.saturating_add(rbf_tail_len(kernel, dim))
}

/// The length of `work` for [`rbf_fit`]: `N * N` with `N = rbf_coef_len(kernel, dim, n)`.
///
/// # Usage
/// The result saturates at `usize::MAX` for a huge `n`; [`rbf_fit`] then reports an error.
///
/// ```
/// use ricemath_interp::scattered::{Kernel, rbf_work_len};
/// assert_eq!(rbf_work_len(Kernel::Gaussian, 2, 5), 25);
/// ```
///
/// # Citation
/// - source: `Radial basis function interpolation and inverse-distance weighting (derived from the definition; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`rbf_fit`]: the fit that uses `work`.
///
/// # References
///
/// - Method: `docs/methods/scattered.md#rbf_work_len`.
#[must_use]
pub fn rbf_work_len(kernel: Kernel, dim: usize, n: usize) -> usize {
    let m = rbf_coef_len(kernel, dim, n);
    m.saturating_mul(m)
}

fn dist2<T: Float>(a: &[T], b: &[T]) -> T {
    a.iter().zip(b).fold(T::ZERO, |acc, (&u, &v)| {
        let d = u - v;
        d.mul_add(d, acc)
    })
}

fn phi<T: Float>(kernel: Kernel, r2: T, shape: T) -> T {
    match kernel {
        Kernel::ThinPlate => {
            if r2 > T::ZERO {
                T::HALF * r2 * r2.ln()
            } else {
                T::ZERO
            }
        }
        Kernel::Cubic => r2 * r2.sqrt(),
        Kernel::Gaussian => (-(shape * shape * r2)).exp(),
        Kernel::Multiquadric => (shape * shape).mul_add(r2, T::ONE).sqrt(),
    }
}

// The tail basis term `k` at the point `q`: 1, q[0], q[1], ...
fn basis<T: Float>(q: &[T], k: usize) -> T {
    if k == 0 {
        T::ONE
    } else {
        q.get(k - 1).copied().unwrap_or(T::ZERO)
    }
}

// Checks the points and the values; returns n.
fn check_points<T: Float>(dim: usize, pts: &[T], y: &[T]) -> Result<usize, Error> {
    check_dim(dim)?;
    let n = y.len();
    if n == 0 {
        return Err(Error::TooFewPoints {
            name: "y",
            count: 0,
            needed: 1,
        });
    }
    let expected = n.checked_mul(dim).ok_or(Error::InvalidInput {
        name: "pts",
        reason: "the number of points is too large",
    })?;
    if pts.len() != expected {
        return Err(Error::LengthMismatch {
            name: "pts",
            expected,
            got: pts.len(),
        });
    }
    if let Some(index) = pts.iter().position(|v| !v.is_finite()) {
        return Err(Error::NotFinite { name: "pts", index });
    }
    if let Some(index) = y.iter().position(|v| !v.is_finite()) {
        return Err(Error::NotFinite { name: "y", index });
    }
    Ok(n)
}

fn check_no_duplicates<T: Float>(dim: usize, pts: &[T]) -> Result<(), Error> {
    for (i, a) in pts.chunks_exact(dim).enumerate() {
        for (k, b) in pts.chunks_exact(dim).enumerate().skip(i + 1) {
            if a.iter()
                .zip(b)
                .all(|(u, v)| matches!(u.partial_cmp(v), Some(core::cmp::Ordering::Equal)))
            {
                return Err(Error::DuplicatePoints {
                    first: i,
                    second: k,
                });
            }
        }
    }
    Ok(())
}

fn check_shape<T: Float>(kernel: Kernel, shape: T) -> Result<(), Error> {
    if matches!(kernel, Kernel::Gaussian | Kernel::Multiquadric)
        && !(shape.is_finite() && shape > T::ZERO)
    {
        return Err(Error::InvalidInput {
            name: "shape",
            reason: "must be finite and greater than 0",
        });
    }
    Ok(())
}

// Fills the N x N system matrix.
fn build<T: Float>(kernel: Kernel, dim: usize, pts: &[T], shape: T, smoothing: T, a: &mut [T]) {
    let n = pts.len() / dim;
    let m = rbf_tail_len(kernel, dim);
    let nn = n + m;
    for (i, row) in a.chunks_exact_mut(nn).enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = if i < n && j < n {
                let xi = pts.chunks_exact(dim).nth(i).unwrap_or(&[]);
                let xj = pts.chunks_exact(dim).nth(j).unwrap_or(&[]);
                let v = phi(kernel, dist2(xi, xj), shape);
                if i == j { v + smoothing } else { v }
            } else if i < n {
                let xi = pts.chunks_exact(dim).nth(i).unwrap_or(&[]);
                basis(xi, j - n)
            } else if j < n {
                let xj = pts.chunks_exact(dim).nth(j).unwrap_or(&[]);
                basis(xj, i - n)
            } else {
                T::ZERO
            };
        }
    }
}

// Solves a x = rhs in place by Gaussian elimination with row pivoting; the solution replaces
// `rhs`. Returns the ratio of the largest to the smallest absolute pivot (infinite for a zero
// pivot).
fn solve<T: Float>(a: &mut [T], rhs: &mut [T], nn: usize) -> Result<T, Error> {
    let mut big = T::ZERO;
    let mut small = T::MAX;
    for col in 0..nn {
        let mut best = col;
        let mut best_abs = T::ZERO;
        for (r, row) in a.chunks_exact(nn).enumerate().skip(col) {
            let v = get(row, col)?.abs();
            if v > best_abs {
                best_abs = v;
                best = r;
            }
        }
        if best_abs.is_nan() || best_abs <= T::ZERO {
            return Ok(T::MAX + T::MAX);
        }
        if best != col {
            for c in 0..nn {
                a.swap(col * nn + c, best * nn + c);
            }
            rhs.swap(col, best);
        }
        if best_abs > big {
            big = best_abs;
        }
        if best_abs < small {
            small = best_abs;
        }
        let (head, tail) = a.split_at_mut((col + 1) * nn);
        let prow = head
            .get(col * nn..)
            .ok_or(Error::OutOfRange { name: "work" })?;
        let (rh, rt) = rhs.split_at_mut(col + 1);
        let prhs = *rh.last().ok_or(Error::OutOfRange { name: "work" })?;
        let pivot = *get(prow, col)?;
        for (row, r) in tail.chunks_exact_mut(nn).zip(rt.iter_mut()) {
            let f = *get(row, col)? / pivot;
            for (cell, &pv) in row.iter_mut().zip(prow).skip(col) {
                *cell = (-f).mul_add(pv, *cell);
            }
            *r = (-f).mul_add(prhs, *r);
        }
    }
    for i in (0..nn).rev() {
        let row = a
            .get(i * nn..(i + 1) * nn)
            .ok_or(Error::OutOfRange { name: "work" })?;
        let (left, right) = rhs.split_at_mut(i + 1);
        let xi = left.last_mut().ok_or(Error::OutOfRange { name: "work" })?;
        let tailrow = row.get(i + 1..).ok_or(Error::OutOfRange { name: "work" })?;
        let s = tailrow
            .iter()
            .zip(right.iter())
            .fold(*xi, |acc, (&u, &v)| (-u).mul_add(v, acc));
        *xi = s / *get(row, i)?;
    }
    Ok(big / small)
}

/// Fits an RBF model to the scattered data and fills `coef`. Returns the condition number
/// estimate.
///
/// `dim` is 1, 2 or 3. `pts` has `n * dim` finite coordinates (the unit of the coordinates) and
/// `y` has the `n` finite values (any unit). `shape` (1 / length) is used by `Gaussian` and
/// `Multiquadric` and must be finite and greater than 0 for them; the other kernels ignore it.
/// `smoothing` is finite and 0 or more: 0 gives an interpolant, a larger value smooths the
/// surface (the value is added to the diagonal of the kernel matrix). `work` has at least
/// [`rbf_work_len`] values and is overwritten. `coef` has exactly [`rbf_coef_len`] values; on
/// success it holds the `n` weights and then the tail terms.
///
/// The thin-plate and cubic kernels need `n >= dim + 1` and the points not on one line (2-D,
/// 3-D) or plane (3-D); the multiquadric needs `n >= 1`. Otherwise the system is singular and
/// the function returns [`Error::IllConditioned`].
///
/// # Usage
///
/// The plain call is a thin-plate fit with no smoothing. After it, call [`rbf_value`].
///
/// ```
/// use ricemath_interp::scattered::{Kernel, rbf_coef_len, rbf_fit, rbf_value, rbf_work_len};
/// // Four points of the plane z = 1 + 2x + 3y.
/// let pts = [0.0_f64, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
/// let y = [1.0, 3.0, 4.0, 6.0];
/// let mut work = vec![0.0; rbf_work_len(Kernel::ThinPlate, 2, 4)];
/// let mut coef = vec![0.0; rbf_coef_len(Kernel::ThinPlate, 2, 4)];
/// rbf_fit(Kernel::ThinPlate, 2, &pts, &y, 1.0, 0.0, &mut work, &mut coef)?;
/// let v = rbf_value(Kernel::ThinPlate, 2, &pts, &coef, 1.0, &[0.5, 0.5])?;
/// assert!((v - 3.5).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// Options: a Gaussian kernel with the shape 2 and a smoothing value 0.01:
/// `rbf_fit(Kernel::Gaussian, 2, &pts, &y, 2.0, 0.01, &mut work, &mut coef)`.
///
/// # Errors
/// [`Error::InvalidInput`] (`dim`, `shape`, `smoothing`, or too many points),
/// [`Error::TooFewPoints`] (no point), [`Error::LengthMismatch`] (`pts`, `coef`),
/// [`Error::NotFinite`] (`pts`, `y`), [`Error::BufferTooShort`] (`work`),
/// [`Error::DuplicatePoints`] (two equal points, with both indices),
/// [`Error::IllConditioned`] (condition estimate too large or a zero pivot),
/// [`Error::OutOfRange`] (`coef`: a result is not finite).
///
/// # Citation
/// - source: `Radial basis function interpolation and inverse-distance weighting (derived from the definition; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`rbf_value`]: the evaluation after the fit.
///
/// # References
///
/// - Method: `docs/methods/scattered.md#rbf_fit`.
/// - Note: The system is the definition of the model; solvability for the kernels is a theorem of the literature that nobody read, and no work is registered for it.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn rbf_fit<T: Float>(
    kernel: Kernel,
    dim: usize,
    pts: &[T],
    y: &[T],
    shape: T,
    smoothing: T,
    work: &mut [T],
    coef: &mut [T],
) -> Result<T, Error> {
    let n = check_points(dim, pts, y)?;
    check_shape(kernel, shape)?;
    if !(smoothing.is_finite() && smoothing >= T::ZERO) {
        return Err(Error::InvalidInput {
            name: "smoothing",
            reason: "must be finite and 0 or more",
        });
    }
    let m = rbf_tail_len(kernel, dim);
    let nn = n.checked_add(m).ok_or(Error::InvalidInput {
        name: "pts",
        reason: "the number of points is too large",
    })?;
    let need = nn.checked_mul(nn).ok_or(Error::InvalidInput {
        name: "pts",
        reason: "the number of points is too large",
    })?;
    if coef.len() != nn {
        return Err(Error::LengthMismatch {
            name: "coef",
            expected: nn,
            got: coef.len(),
        });
    }
    if work.len() < need {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: need,
            got: work.len(),
        });
    }
    check_no_duplicates(dim, pts)?;
    let a = work
        .get_mut(..need)
        .ok_or(Error::OutOfRange { name: "work" })?;
    build(kernel, dim, pts, shape, smoothing, a);
    for (c, v) in coef
        .iter_mut()
        .zip(y.iter().copied().chain(core::iter::repeat(T::ZERO)))
    {
        *c = v;
    }
    let ratio = solve(a, coef, nn)?;
    if !(ratio.is_finite() && ratio * T::EPSILON < T::from_f64(0.01)) {
        return Err(Error::IllConditioned {
            log10_estimate: log10_floor(ratio.to_f64()),
        });
    }
    all_finite("coef", coef)?;
    Ok(ratio)
}

/// The value of a fitted RBF model at the point `p`.
///
/// `kernel`, `dim`, `pts` and `shape` are the arguments of [`rbf_fit`], and `coef` is the
/// slice that it filled (`n + tail` values, so `pts` has `(coef.len() - tail) * dim` values).
/// `p` has `dim` finite coordinates. The result has the unit of `y`. A point outside the
/// convex hull of the data is extrapolated by the model, which can be far from the truth.
/// The work is `O(n)`; it needs no work memory.
///
/// # Usage
///
/// ```
/// use ricemath_interp::scattered::{Kernel, rbf_fit, rbf_value};
/// let pts = [0.0_f64, 1.0, 2.0, 3.0];
/// let y = [0.0, 1.0, 4.0, 9.0];
/// let mut work = [0.0; 36];
/// let mut coef = [0.0; 6];
/// rbf_fit(Kernel::Cubic, 1, &pts, &y, 1.0, 0.0, &mut work, &mut coef)?;
/// let v = rbf_value(Kernel::Cubic, 1, &pts, &coef, 1.0, &[2.0])?;
/// assert!((v - 4.0).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
/// [`Error::InvalidInput`] (`dim`, `shape`, `p`, `coef`), [`Error::LengthMismatch`] (`p`, `pts`),
/// [`Error::NotFinite`] (`pts`), [`Error::OutOfRange`] (`value`).
///
/// # Citation
/// - source: `Radial basis function interpolation and inverse-distance weighting (derived from the definition; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`rbf_fit`]: the fit that fills `coef`.
///
/// # References
///
/// - Method: `docs/methods/scattered.md#rbf_value`.
pub fn rbf_value<T: Float>(
    kernel: Kernel,
    dim: usize,
    pts: &[T],
    coef: &[T],
    shape: T,
    p: &[T],
) -> Result<T, Error> {
    check_dim(dim)?;
    check_shape(kernel, shape)?;
    let m = rbf_tail_len(kernel, dim);
    let n = coef.len().saturating_sub(m);
    if n == 0 {
        return Err(Error::InvalidInput {
            name: "coef",
            reason: "too short for the kernel",
        });
    }
    if pts.len() != n * dim {
        return Err(Error::LengthMismatch {
            name: "pts",
            expected: n * dim,
            got: pts.len(),
        });
    }
    if p.len() != dim {
        return Err(Error::LengthMismatch {
            name: "p",
            expected: dim,
            got: p.len(),
        });
    }
    p.iter().try_for_each(|&t| check_point("p", t))?;
    let (w, tail) = coef.split_at(n);
    let mut s = T::ZERO;
    for (x, &c) in pts.chunks_exact(dim).zip(w) {
        s = c.mul_add(phi(kernel, dist2(p, x), shape), s);
    }
    for (k, &b) in tail.iter().enumerate() {
        s = b.mul_add(basis(p, k), s);
    }
    crate::error::finite("value", s)
}

/// Inverse-distance weighting (Shepard's method) at the point `p`.
///
/// The result is `sum_i w_i y_i / sum_i w_i` with `w_i = 1 / d_i^power`, where `d_i` is the
/// Euclidean distance from `p` to point `i`. At a data point it returns that value exactly. The
/// result is always between the smallest and the largest `y`: the method never overshoots and
/// has zero slope at the data points (for `power > 1`). `dim` is 1, 2 or 3, `pts` has `n * dim`
/// finite coordinates, `y` has `n` finite values, `power` is a whole number of 1 or more
/// (2 is the usual value) and `p` has `dim` finite coordinates. The work is `O(n)` and needs no
/// work memory.
///
/// # Usage
///
/// ```
/// use ricemath_interp::scattered::idw_value;
/// let pts = [0.0_f64, 1.0];
/// let y = [10.0, 20.0];
/// assert_eq!(idw_value(1, &pts, &y, 2, &[0.5])?, 15.0);
/// assert_eq!(idw_value(1, &pts, &y, 2, &[1.0])?, 20.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
/// [`Error::InvalidInput`] (`dim`, `power`, `p`), [`Error::TooFewPoints`], [`Error::LengthMismatch`]
/// (`pts`, `p`), [`Error::NotFinite`] (`pts`, `y`), [`Error::OutOfRange`] (`value`).
///
/// # Citation
/// - source: `Radial basis function interpolation and inverse-distance weighting (derived from the definition; no source or paper was read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`rbf_value`]: the smooth radial-basis alternative.
///
/// # References
///
/// - Method: `docs/methods/scattered.md#idw_value`.
pub fn idw_value<T: Float>(
    dim: usize,
    pts: &[T],
    y: &[T],
    power: u32,
    p: &[T],
) -> Result<T, Error> {
    check_points(dim, pts, y)?;
    if power == 0 {
        return Err(Error::InvalidInput {
            name: "power",
            reason: "must be 1 or more",
        });
    }
    if p.len() != dim {
        return Err(Error::LengthMismatch {
            name: "p",
            expected: dim,
            got: p.len(),
        });
    }
    p.iter().try_for_each(|&t| check_point("p", t))?;
    let mut dmin = T::MAX;
    let mut at = 0_usize;
    for (i, x) in pts.chunks_exact(dim).enumerate() {
        let d = dist2(p, x).sqrt();
        if !d.is_finite() {
            return Err(Error::OutOfRange { name: "value" });
        }
        if d < dmin {
            dmin = d;
            at = i;
        }
    }
    if dmin <= T::ZERO {
        return Ok(*get(y, at)?);
    }
    // Weights relative to the nearest point: (dmin / d)^power lies in (0, 1].
    let mut num = T::ZERO;
    let mut den = T::ZERO;
    for (x, &v) in pts.chunks_exact(dim).zip(y) {
        let ratio = dmin / dist2(p, x).sqrt();
        let mut w = T::ONE;
        for _ in 0..power {
            w = w * ratio;
        }
        num = w.mul_add(v, num);
        den += w;
    }
    crate::error::finite("value", num / den)
}
