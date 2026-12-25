//! B-splines of degree 0 to 7: basis functions and their derivatives, evaluation, derivative,
//! integral, knot insertion, interpolation and least squares, without allocation.
//!
//! A spline of degree `k` with `n` coefficients `c` has a knot vector `t` of `n + k + 1`
//! values that never decrease. The spline is `s(x) = sum_j c_j B_(j,k)(x)` on
//! `[t_k, t_n]`. A knot may repeat up to `k + 1` times. Units: `t` and `x` share one unit,
//! `c` and `y` share another; a derivative of order `r` is in `y` per `x^r`.
//!
//! The basis `B_(j,k)` follows the Cox-de Boor recurrence: `B_(j,0)` is 1 on
//! `[t_j, t_(j+1))` and 0 elsewhere, and
//! `B_(j,p) = (x - t_j)/(t_(j+p) - t_j) B_(j,p-1) + (t_(j+p+1) - x)/(t_(j+p+1) - t_(j+1)) B_(j+1,p-1)`,
//! where a term with a zero
//! denominator is 0. The last interval of the domain is closed on the right.
//!
//! The solver for interpolation and least squares is a banded Gauss elimination with row
//! pivoting. The caller gives the work slice; [`bspline_work_len`] gives its length.
//!
//! Uncertainty versions (`_u`): the crate has none for any function, so none is added here.
//! A first-order rule exists (the spline is linear in `c`), but without `_u` functions
//! elsewhere the crate has no convention for it; see `docs/expansion/b-splines-rs.md`.

use crate::error::all_finite;
use crate::grid::{check_grid, check_values, get, get_mut};
use crate::{Error, Extrapolate, Float};

const MAX_DEGREE: usize = 7;
const LOCAL: usize = MAX_DEGREE + 2;

/// The end condition of an interpolating B-spline.
///
/// # Citation
/// - source: `Textbook numerical analysis of B-splines (for example de Boor, A Practical Guide to Splines)`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum BsplineEnd<'a, T> {
    /// The knots are data points (odd degree) or midpoints of data points (even degree) and
    /// leave out the first and last ones that the degree allows.
    NotAKnot,
    /// Odd degree only: the derivatives of order `(k+1)/2` to `k-1` are 0 at both ends.
    Natural,
    /// Odd degree only: the derivatives of order 1 to `(k-1)/2` are given at both ends
    /// (`left[r-1]` is the derivative of order `r` at the first point).
    Clamped {
        /// The derivatives at the first data point, of order 1 upward.
        left: &'a [T],
        /// The derivatives at the last data point, of order 1 upward.
        right: &'a [T],
    },
}

/// A short array of the local values; an index out of range reads 0 and writes nothing.
#[derive(Clone, Copy)]
struct Loc<T>([T; LOCAL]);

impl<T: Float> Loc<T> {
    fn zero() -> Self {
        Self([T::ZERO; LOCAL])
    }
    fn g(&self, i: usize) -> T {
        self.0.get(i).copied().unwrap_or(T::ZERO)
    }
    fn set(&mut self, i: usize, v: T) {
        if let Some(slot) = self.0.get_mut(i) {
            *slot = v;
        }
    }
}

fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn at<T: Float>(v: &[T], i: usize) -> Result<T, Error> {
    get(v, i).copied()
}

fn put<T: Float>(v: &mut [T], i: usize, x: T) -> Result<(), Error> {
    *get_mut(v, i)? = x;
    Ok(())
}

/// Checks `k` and the knots; returns the number of coefficients.
fn check_knots<T: Float>(t: &[T], k: usize) -> Result<usize, Error> {
    if k > MAX_DEGREE {
        return Err(bad("k", "degree must be 0 to 7"));
    }
    if t.len() < 2 * k + 2 {
        return Err(Error::TooFewPoints {
            name: "t",
            count: t.len(),
            needed: 2 * k + 2,
        });
    }
    for (index, w) in t.windows(2).enumerate() {
        if !w.iter().all(|v| v.is_finite()) {
            return Err(Error::NotFinite { name: "t", index });
        }
        if at(w, 1)? < at(w, 0)? {
            return Err(Error::NotIncreasing {
                name: "t",
                index: index + 1,
            });
        }
    }
    all_finite("t", t)?;
    let n = t.len() - k - 1;
    if at(t, k)? >= at(t, n)? {
        return Err(bad("t", "the domain t_k to t_n is empty"));
    }
    Ok(n)
}

fn check_coef<T: Float>(c: &[T], n: usize) -> Result<(), Error> {
    if c.len() != n {
        return Err(Error::LengthMismatch {
            name: "c",
            expected: n,
            got: c.len(),
        });
    }
    if c.iter().any(|v| !v.is_finite()) {
        return Err(Error::NotFinite {
            name: "c",
            index: c.iter().position(|v| !v.is_finite()).unwrap_or(0),
        });
    }
    Ok(())
}

/// The span `i` in `k..n` with `t_i <= x < t_(i+1)` and `t_i < t_(i+1)`; outside the domain,
/// the first or last non-empty span.
fn span<T: Float>(t: &[T], k: usize, n: usize, x: T) -> Result<usize, Error> {
    let (mut lo, mut hi) = (k, n);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if at(t, mid)? <= x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if x < at(t, k)? {
        while lo + 1 < n && at(t, lo)? == at(t, lo + 1)? {
            lo += 1;
        }
    } else if x >= at(t, n)? {
        lo = n - 1;
        while lo > k && at(t, lo)? == at(t, lo + 1)? {
            lo -= 1;
        }
    }
    Ok(lo)
}

fn locate<T: Float>(t: &[T], k: usize, x: T, ext: Extrapolate) -> Result<(usize, usize), Error> {
    let n = check_knots(t, k)?;
    if !x.is_finite() {
        return Err(bad("x", "must be finite"));
    }
    if ext == Extrapolate::Error && (x < at(t, k)? || x > at(t, n)?) {
        return Err(Error::OutsideGrid);
    }
    Ok((n, span(t, k, n, x)?))
}

/// The `p + 1` basis values of degree `p` that are not 0 on span `i`: entry `m` is
/// `B_(i-p+m, p)(x)`.
fn basis_local<T: Float>(t: &[T], p: usize, i: usize, x: T) -> Result<Loc<T>, Error> {
    let mut out = Loc::zero();
    let mut left = Loc::zero();
    let mut right = Loc::zero();
    out.set(0, T::ONE);
    for j in 1..=p {
        left.set(j, x - at(t, i + 1 - j)?);
        right.set(j, at(t, i + j)? - x);
        let mut saved = T::ZERO;
        for r in 0..j {
            let temp = out.g(r) / (right.g(r + 1) + left.g(j - r));
            out.set(r, saved + right.g(r + 1) * temp);
            saved = left.g(j - r) * temp;
        }
        out.set(j, saved);
    }
    Ok(out)
}

/// The derivative of order `r` of the local spline with coefficients `c` (entry `q` belongs
/// to `B_(i-k+q, k)`) at `x` in span `i`.
fn deriv_local<T: Float>(
    t: &[T],
    k: usize,
    i: usize,
    x: T,
    r: usize,
    c: Loc<T>,
) -> Result<T, Error> {
    if r > k {
        return Ok(T::ZERO);
    }
    let mut cur = c;
    for s in 1..=r {
        let p = k - s + 1;
        let factor = T::from_u32(u32::try_from(p).unwrap_or(0));
        for q in (s..=k).rev() {
            let j = i - k + q;
            let den = at(t, j + p)? - at(t, j)?;
            cur.set(q, factor * (cur.g(q) - cur.g(q - 1)) / den);
        }
    }
    let basis = basis_local(t, k - r, i, x)?;
    let mut sum = T::ZERO;
    for m in 0..=(k - r) {
        sum += basis.g(m) * cur.g(r + m);
    }
    Ok(sum)
}

/// The length of the work slice of [`bspline_interpolate`], [`bspline_interpolate_end`],
/// [`bspline_interpolate_knots`] and [`bspline_least_squares`] for `n_coef` coefficients and
/// degree `k`: `n_coef * (3k + 2)`.
///
/// # Usage
///
/// Call it to size the work slice. `n_coef` is a count and `k` the degree (0 to 7).
/// For not-a-knot interpolation of `n` points `n_coef = n`; for natural or clamped ends
/// `n_coef = n + k - 1`.
///
/// # Citation
/// - source: `no formula: the size of the banded storage of this module`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::bspline_work_len;
/// assert_eq!(bspline_work_len(10, 3), 110);
/// ```
///
/// # See also
///
/// - [`bspline_interpolate`]: the plain interpolation call.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_work_len`.
#[must_use]
pub fn bspline_work_len(n_coef: usize, k: usize) -> usize {
    n_coef * (3 * k + 2)
}

/// Computes the `k + 1` basis functions of degree `k` that are not 0 at `x`.
///
/// Entry `m` of `out` is `B_(i-k+m,k)(x)` and the returned span is `i`, with
/// `t_i <= x < t_(i+1)` (the last interval of the domain includes its right end). The
/// values are not negative and their sum is 1.
///
/// # Usage
///
/// `t`: knots, never decreasing, at least `2k + 2`; `k`: degree 0 to 7; `x`: a finite point
/// in `[t_k, t_n]`; `out`: at least `k + 1` values. Same unit for `t` and `x`; the values
/// have no unit. To continue outside the domain use [`bspline_derivative`].
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `k > 7` (name `"k"`), `x` not finite (name `"x"`), empty domain.
/// - [`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::NotIncreasing`]: bad `t`.
/// - [`Error::OutsideGrid`]: `x` outside `[t_k, t_n]`.
/// - [`Error::BufferTooShort`] (name `"out"`): `out.len() < k + 1`.
///
/// # Citation
/// - source: `Cox-de Boor recurrence for B-spline basis functions (de Boor, A Practical Guide to Splines; Cox 1972; de Boor 1972)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::bspline_basis;
/// let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
/// let mut out = [0.0; 3];
/// let span = bspline_basis(&t, 2, 0.5, &mut out)?;
/// assert_eq!((span, out), (2, [0.25, 0.5, 0.25]));
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_basis_derivs`]: the derivatives of the basis.
/// - [`bspline_value`]: the spline from the coefficients.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_basis`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_basis<T: Float>(t: &[T], k: usize, x: T, out: &mut [T]) -> Result<usize, Error> {
    let (_, i) = locate(t, k, x, Extrapolate::Error)?;
    if out.len() < k + 1 {
        return Err(Error::BufferTooShort {
            name: "out",
            needed: k + 1,
            got: out.len(),
        });
    }
    let b = basis_local(t, k, i, x)?;
    for m in 0..=k {
        put(out, m, b.g(m))?;
    }
    Ok(i)
}

/// Computes the derivatives of order 0 to `order` of the `k + 1` basis functions that are
/// not 0 at `x`.
///
/// `out[r * (k + 1) + m]` is the derivative of order `r` of `B_(i-k+m,k)` at `x`; the
/// returned span is `i`. At a knot the right-hand derivative is given (at the right end of
/// the domain, the left-hand one).
///
/// # Usage
///
/// Arguments as for [`bspline_basis`]; `order` is 0 to `k`; `out` needs
/// `(order + 1) * (k + 1)` values. A derivative of order `r` is in 1 per `x^r`.
///
/// # Errors
///
/// As [`bspline_basis`], and [`Error::InvalidInput`] (name `"order"`) for `order > k`;
/// [`Error::BufferTooShort`] when `out` is shorter than `(order + 1) * (k + 1)`.
///
/// # Citation
/// - source: `Derivative of the Cox-de Boor basis, derived from the definition (coefficient differencing); de Boor, A Practical Guide to Splines`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::bspline_basis_derivs;
/// let t = [0.0_f64, 0.0, 1.0, 1.0];
/// let mut out = [0.0; 4];
/// bspline_basis_derivs(&t, 1, 0.25, 1, &mut out)?;
/// assert_eq!(out, [0.75, 0.25, -1.0, 1.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_basis`]: the values only.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_basis_derivs`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_basis_derivs<T: Float>(
    t: &[T],
    k: usize,
    x: T,
    order: usize,
    out: &mut [T],
) -> Result<usize, Error> {
    let (_, i) = locate(t, k, x, Extrapolate::Error)?;
    if order > k {
        return Err(bad("order", "must be at most the degree"));
    }
    let needed = (order + 1) * (k + 1);
    if out.len() < needed {
        return Err(Error::BufferTooShort {
            name: "out",
            needed,
            got: out.len(),
        });
    }
    for r in 0..=order {
        for m in 0..=k {
            let mut unit = Loc::zero();
            unit.set(m, T::ONE);
            put(out, r * (k + 1) + m, deriv_local(t, k, i, x, r, unit)?)?;
        }
    }
    Ok(i)
}

fn local_coef<T: Float>(c: &[T], k: usize, i: usize) -> Result<Loc<T>, Error> {
    let mut local = Loc::zero();
    for q in 0..=k {
        local.set(q, at(c, i - k + q)?);
    }
    Ok(local)
}

/// Evaluates the spline `sum_j c_j B_(j,k)(x)` at a point in the domain.
///
/// # Usage
///
/// `t`: knots (`n + k + 1` values, never decreasing); `c`: `n` finite coefficients;
/// `k`: degree 0 to 7; `x`: a finite point in `[t_k, t_n]`. The result is in the unit of
/// `c`. For a point outside the domain, or a derivative, use [`bspline_derivative`].
///
/// # Errors
///
/// As [`bspline_basis`] for `t`, `k` and `x`; [`Error::LengthMismatch`] (name `"c"`) when
/// `c.len() != t.len() - k - 1`; [`Error::NotFinite`] for a coefficient;
/// [`Error::OutOfRange`] (name `"value"`) when the result is not finite.
///
/// # Citation
/// - source: `Cox-de Boor recurrence for B-spline basis functions (de Boor, A Practical Guide to Splines)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::bspline_value;
/// // The parabola x^2 on [0, 1] in the Bernstein form: coefficients 0, 0, 1.
/// let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
/// assert_eq!(bspline_value(&t, &[0.0, 0.0, 1.0], 2, 0.5)?, 0.25);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_derivative`]: derivatives and extrapolation.
/// - [`bspline_integral`]: the definite integral.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_value`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_value<T: Float>(t: &[T], c: &[T], k: usize, x: T) -> Result<T, Error> {
    bspline_derivative(t, c, k, x, 0, Extrapolate::Error)
}

/// Evaluates the derivative of order `order` of a spline (order 0 is the value).
///
/// With [`Extrapolate::EndPiece`] a point outside `[t_k, t_n]` continues the polynomial of
/// the first or last non-empty interval.
///
/// # Usage
///
/// Arguments as for [`bspline_value`]; `order` is any value, and a derivative above the
/// degree is 0. The result is in `c` per `x^order`. Plain call first: `Extrapolate::Error`.
///
/// # Errors
///
/// As [`bspline_value`]; [`Error::OutsideGrid`] only with `Extrapolate::Error`.
///
/// # Citation
/// - source: `Derivative of a B-spline by coefficient differencing, derived from the definition (de Boor, A Practical Guide to Splines)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::{Extrapolate, bspline::bspline_derivative};
/// let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
/// let c = [0.0, 0.0, 1.0];
/// assert_eq!(bspline_derivative(&t, &c, 2, 0.5, 1, Extrapolate::Error)?, 1.0);
/// assert_eq!(bspline_derivative(&t, &c, 2, 2.0, 0, Extrapolate::EndPiece)?, 4.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_value`]: the plain value.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_derivative`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_derivative<T: Float>(
    t: &[T],
    c: &[T],
    k: usize,
    x: T,
    order: usize,
    ext: Extrapolate,
) -> Result<T, Error> {
    let (n, i) = locate(t, k, x, ext)?;
    check_coef(c, n)?;
    let v = deriv_local(t, k, i, x, order, local_coef(c, k, i)?)?;
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::OutOfRange { name: "value" })
    }
}

/// The antiderivative of the spline at `x`, counted from `t_0` (the constant cancels in a
/// difference). `S_j(x) = sum_(m >= j) B_(m,k+1)(x)` has the derivative
/// `(k+1) B_(j,k)/(t_(j+k+1) - t_j)`, so `F = sum_j c_j (t_(j+k+1) - t_j)/(k+1) S_j`.
fn antiderivative<T: Float>(t: &[T], c: &[T], k: usize, n: usize, x: T) -> Result<T, Error> {
    let i = span(t, k, n, x)?;
    let p = k + 1;
    let basis = basis_local(t, p, i, x)?;
    let denom = T::from_u32(u32::try_from(p).unwrap_or(1));
    // s[j] for j = 0..n, summed from the right: only m in i-p..=i are not 0.
    let mut total = T::ZERO;
    let mut suffix = T::ZERO;
    for j in (0..n).rev() {
        if j <= i && j + p >= i {
            suffix += basis.g(j + p - i);
        }
        let w = (at(t, j + k + 1)? - at(t, j)?) / denom;
        total += at(c, j)? * w * if j + p < i { T::ONE } else { suffix };
    }
    Ok(total)
}

/// Computes the definite integral of the spline from `a` to `b`.
///
/// The antiderivative is built from the basis of degree `k + 1`, with
/// `d/dx sum_(m >= j) B_(m,k+1) = (k+1) B_(j,k)/(t_(j+k+1) - t_j)`. The result is `F(b) - F(a)`;
/// it changes sign when `a > b`.
///
/// # Usage
///
/// Arguments as for [`bspline_value`]; `a` and `b` finite and in `[t_k, t_n]`. The result is
/// in `c` times `x`. Cost: `O(n)` per call. The error is about `n` eps times the largest
/// `|c_j|` times the length of the domain.
///
/// # Errors
///
/// As [`bspline_value`] (names `"a"`, `"b"` for the points); [`Error::OutsideGrid`].
///
/// # Citation
/// - source: `Integral of a B-spline from the derivative identity of the Cox-de Boor basis, derived from the definition`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::bspline_integral;
/// let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
/// let v = bspline_integral(&t, &[0.0, 0.0, 1.0], 2, 0.0, 1.0)?;
/// assert!((v - 1.0 / 3.0).abs() < 1e-15);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_value`]: the value.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_integral`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_integral<T: Float>(t: &[T], c: &[T], k: usize, a: T, b: T) -> Result<T, Error> {
    let n = check_knots(t, k)?;
    check_coef(c, n)?;
    for (name, v) in [("a", a), ("b", b)] {
        if !v.is_finite() {
            return Err(bad(name, "must be finite"));
        }
        if v < at(t, k)? || v > at(t, n)? {
            return Err(Error::OutsideGrid);
        }
    }
    let r = antiderivative(t, c, k, n, b)? - antiderivative(t, c, k, n, a)?;
    if r.is_finite() {
        Ok(r)
    } else {
        Err(Error::OutOfRange { name: "value" })
    }
}

/// Inserts the knot `x` once. The spline does not change; `t_out` gets one more knot and
/// `c_out` one more coefficient.
///
/// For `t_i <= x < t_(i+1)`: `c'_j = c_j` for `j <= i-k`, `c'_j = a_j c_j + (1 - a_j) c_(j-1)`
/// with `a_j = (x - t_j)/(t_(j+k) - t_j)` for `i-k < j <= i`, and `c'_j = c_(j-1)` after.
///
/// # Usage
///
/// `t`, `c`, `k` as for [`bspline_value`]; `x` finite in `[t_k, t_n]`, and `x` may occur in `t`
/// at most `k` times already. `t_out.len() == t.len() + 1`, `c_out.len() == c.len() + 1`.
///
/// # Errors
///
/// As [`bspline_value`]; [`Error::InvalidInput`] (name `"x"`) for a knot that occurs `k + 1`
/// times; [`Error::LengthMismatch`] (names `"t_out"`, `"c_out"`).
///
/// # Citation
/// - source: `Knot insertion (Boehm 1980), derived from the definition of the basis; de Boor, A Practical Guide to Splines`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::{bspline_insert_knot, bspline_value};
/// let t = [0.0_f64, 0.0, 1.0, 1.0];
/// let c = [1.0, 3.0];
/// let (mut t2, mut c2) = ([0.0; 5], [0.0; 3]);
/// bspline_insert_knot(&t, &c, 1, 0.5, &mut t2, &mut c2)?;
/// assert_eq!((t2, c2), ([0.0, 0.0, 0.5, 1.0, 1.0], [1.0, 2.0, 3.0]));
/// assert_eq!(bspline_value(&t2, &c2, 1, 0.25)?, 1.5);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_value`]: evaluates either curve.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_insert_knot`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_insert_knot<T: Float>(
    t: &[T],
    c: &[T],
    k: usize,
    x: T,
    t_out: &mut [T],
    c_out: &mut [T],
) -> Result<(), Error> {
    let (n, i) = locate(t, k, x, Extrapolate::Error)?;
    check_coef(c, n)?;
    if t_out.len() != t.len() + 1 {
        return Err(Error::LengthMismatch {
            name: "t_out",
            expected: t.len() + 1,
            got: t_out.len(),
        });
    }
    if c_out.len() != n + 1 {
        return Err(Error::LengthMismatch {
            name: "c_out",
            expected: n + 1,
            got: c_out.len(),
        });
    }
    if t.iter().filter(|&&v| v == x).count() > k {
        return Err(bad("x", "the knot already occurs k + 1 times"));
    }
    for (m, v) in t_out.iter_mut().enumerate() {
        *v = if m <= i {
            at(t, m)?
        } else if m == i + 1 {
            x
        } else {
            at(t, m - 1)?
        };
    }
    for j in 0..=n {
        let v = if j + k <= i {
            at(c, j)?
        } else if j > i {
            at(c, j - 1)?
        } else {
            let a = (x - at(t, j)?) / (at(t, j + k)? - at(t, j)?);
            a * at(c, j)? + (T::ONE - a) * at(c, j - 1)?
        };
        put(c_out, j, v)?;
    }
    Ok(())
}

/// Checks the Schoenberg-Whitney conditions with a greedy match of data points to
/// coefficients: `B_j` needs a point `x_m` with `t_j < x_m < t_(j+k+1)` (the ends of the
/// domain may be hit).
fn schoenberg_whitney<T: Float>(t: &[T], x: &[T], k: usize, n: usize) -> Result<(), Error> {
    let mut m = 0;
    for j in 0..n {
        let lo = at(t, j)?;
        let hi = at(t, j + k + 1)?;
        let mut found = false;
        while m < x.len() {
            let v = at(x, m)?;
            m += 1;
            let above = v > lo || (v == lo && (j == 0 || lo == at(t, j + k)?));
            if above && (v < hi || (j + 1 == n && v == hi)) {
                found = true;
                break;
            }
            if v >= hi {
                break;
            }
        }
        if !found {
            return Err(bad("x", "the Schoenberg-Whitney conditions fail"));
        }
    }
    Ok(())
}

/// The window position of entry `(r, col)` in the banded storage (`3k + 1` per row).
fn pos(r: usize, col: usize, k: usize) -> Result<usize, Error> {
    (col + k)
        .checked_sub(r)
        .map(|o| r * (3 * k + 1) + o)
        .ok_or(bad("work", "entry outside the band"))
}

/// Solves the banded system stored in `work` (`n * (3k + 1)` matrix entries, then `n` right
/// sides) and leaves the solution in the last `n` entries.
fn solve_banded<T: Float>(work: &mut [T], n: usize, k: usize) -> Result<(), Error> {
    let w = 3 * k + 1;
    let (a, rhs) = work.split_at_mut(n * w);
    for c in 0..n {
        let last = (c + k).min(n - 1);
        let end = (c + 2 * k).min(n - 1);
        let mut p = c;
        let mut best = at(a, pos(c, c, k)?)?.abs();
        for r in c + 1..=last {
            let v = at(a, pos(r, c, k)?)?.abs();
            if v > best {
                best = v;
                p = r;
            }
        }
        if best.is_nan() || best <= T::ZERO {
            return Err(bad("x", "the system is singular"));
        }
        if p != c {
            for col in c..=end {
                let (i, j) = (pos(c, col, k)?, pos(p, col, k)?);
                let tmp = at(a, i)?;
                put(a, i, at(a, j)?)?;
                put(a, j, tmp)?;
            }
            let tmp = at(rhs, c)?;
            put(rhs, c, at(rhs, p)?)?;
            put(rhs, p, tmp)?;
        }
        let pivot = at(a, pos(c, c, k)?)?;
        for r in c + 1..=last {
            let f = at(a, pos(r, c, k)?)? / pivot;
            if f != T::ZERO {
                for col in c..=end {
                    let v = at(a, pos(r, col, k)?)? - f * at(a, pos(c, col, k)?)?;
                    put(a, pos(r, col, k)?, v)?;
                }
                let v = at(rhs, r)? - f * at(rhs, c)?;
                put(rhs, r, v)?;
            }
        }
    }
    for c in (0..n).rev() {
        let mut s = at(rhs, c)?;
        for col in c + 1..=(c + 2 * k).min(n - 1) {
            s -= at(a, pos(c, col, k)?)? * at(rhs, col)?;
        }
        put(rhs, c, s / at(a, pos(c, c, k)?)?)?;
    }
    Ok(())
}

fn check_work<T: Float>(work: &[T], n: usize, k: usize) -> Result<(), Error> {
    let needed = bspline_work_len(n, k);
    if work.len() < needed {
        return Err(Error::BufferTooShort {
            name: "work",
            needed,
            got: work.len(),
        });
    }
    Ok(())
}

/// The data and derivative rows of an interpolation system and the solve.
fn interpolate_core<T: Float>(
    t: &[T],
    x: &[T],
    y: &[T],
    k: usize,
    ends: Option<(&[T], &[T], usize)>,
    c: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let n = check_knots(t, k)?;
    if c.len() != n {
        return Err(Error::LengthMismatch {
            name: "c",
            expected: n,
            got: c.len(),
        });
    }
    check_work(work, n, k)?;
    let work = get_mut(work, ..bspline_work_len(n, k))?;
    work.fill(T::ZERO);
    let h = (n - x.len()) / 2;
    let w = 3 * k + 1;
    let rhs0 = n * w;
    let (first, last) = (at(t, k)?, at(t, n)?);
    for side in 0..2 {
        let (xe, i) = if side == 0 { (first, k) } else { (last, n - 1) };
        for q in 0..h {
            let (row, order, value) = match ends {
                Some((l, r, 0)) => {
                    let v = at(if side == 0 { l } else { r }, q)?;
                    (if side == 0 { q } else { n - h + q }, q + 1, v)
                }
                _ => (
                    if side == 0 { q } else { n - h + q },
                    (k + 1).div_ceil(2) + q,
                    T::ZERO,
                ),
            };
            for m in 0..=k {
                let mut unit = Loc::zero();
                unit.set(m, T::ONE);
                let v = deriv_local(t, k, i, xe, order, unit)?;
                put(work, pos(row, i - k + m, k)?, v)?;
            }
            put(work, rhs0 + row, value)?;
        }
    }
    for (j, (&xj, &yj)) in x.iter().zip(y.iter()).enumerate() {
        let i = span(t, k, n, xj)?;
        let b = basis_local(t, k, i, xj)?;
        for m in 0..=k {
            put(work, pos(h + j, i - k + m, k)?, b.g(m))?;
        }
        put(work, rhs0 + h + j, yj)?;
    }
    solve_banded(work, n, k)?;
    for (j, v) in c.iter_mut().enumerate() {
        *v = at(work, rhs0 + j)?;
    }
    all_finite("c", c)
}

/// Computes the coefficients of the interpolating spline of degree `k` for given knots.
///
/// The spline `s` has `s(x_j) = y_j` for every `j`. `t` has `n + k + 1` knots for `n` points.
///
/// # Usage
///
/// `t`: knots; `x`: `n` points, strictly increasing, in `[t_k, t_n]`; `y`: `n` values;
/// `k`: degree 0 to 7; `c`: `n` coefficients (output); `work`: [`bspline_work_len`]`(n, k)`
/// values. The data must satisfy the Schoenberg-Whitney conditions
/// `t_j < x_j < t_(j+k+1)` (a point may touch the ends of the domain).
///
/// # Errors
///
/// As [`bspline_value`] for `t`; [`Error::TooFewPoints`], [`Error::NotIncreasing`] for `x`;
/// [`Error::LengthMismatch`] (`"y"`, `"c"`, also `x` when `x.len() != t.len() - k - 1`);
/// [`Error::BufferTooShort`] (`"work"`); [`Error::InvalidInput`] (name `"x"`) when the
/// Schoenberg-Whitney conditions fail or the system is singular.
///
/// # Citation
/// - source: `Spline interpolation by a banded linear system (de Boor, A Practical Guide to Splines); Schoenberg-Whitney theorem`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::bspline_interpolate_knots;
/// let t = [0.0_f64, 0.0, 1.0, 2.0, 2.0];
/// let (mut c, mut work) = ([0.0; 3], [0.0; 24]);
/// bspline_interpolate_knots(&t, &[0.0, 1.0, 2.0], &[1.0, 3.0, 2.0], 1, &mut c, &mut work)?;
/// assert_eq!(c, [1.0, 3.0, 2.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_interpolate`]: builds the knots too.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_interpolate_knots`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_interpolate_knots<T: Float>(
    t: &[T],
    x: &[T],
    y: &[T],
    k: usize,
    c: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let n = check_knots(t, k)?;
    check_grid("x", x, 1)?;
    check_values("x", x, n)?;
    check_values("y", y, n)?;
    if at(x, 0)? < at(t, k)? || at(x, n - 1)? > at(t, n)? {
        return Err(Error::OutsideGrid);
    }
    schoenberg_whitney(t, x, k, n)?;
    interpolate_core(t, x, y, k, None, c, work)
}

/// Computes the knots and coefficients of the interpolating spline of degree `k` with
/// not-a-knot ends. Plain call: `n` points give `n` coefficients and `n + k + 1` knots.
///
/// # Usage
///
/// `x`: `n >= k + 1` points (at least 2), strictly increasing; `y`: `n` values; `k`: degree
/// 0 to 7; `t`: `n + k + 1` values (output); `c`: `n` values (output); `work`:
/// [`bspline_work_len`]`(n, k)` values. With `k = 3` the curve equals the
/// not-a-knot cubic spline of [`cubic_spline_slopes`](crate::cubic_spline_slopes).
/// For other ends use [`bspline_interpolate_end`].
///
/// # Errors
///
/// [`Error::InvalidInput`] (`"k"`); [`Error::TooFewPoints`], [`Error::NotFinite`],
/// [`Error::NotIncreasing`] for `x`; [`Error::LengthMismatch`] (`"y"`, `"t"`, `"c"`);
/// [`Error::BufferTooShort`] (`"work"`); [`Error::InvalidInput`] (`"x"`) for a singular system.
///
/// # Citation
/// - source: `Not-a-knot spline interpolation by a banded linear system (de Boor, A Practical Guide to Splines)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::{bspline_interpolate, bspline_value};
/// let x = [0.0_f64, 1.0, 2.0, 3.0];
/// let y = [0.0, 1.0, 8.0, 27.0];
/// let (mut t, mut c, mut work) = ([0.0; 8], [0.0; 4], [0.0; 44]);
/// bspline_interpolate(&x, &y, 3, &mut t, &mut c, &mut work)?;
/// assert!((bspline_value(&t, &c, 3, 1.5)? - 3.375).abs() < 1e-13);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_interpolate_end`]: natural and clamped ends.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_interpolate`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_interpolate<T: Float>(
    x: &[T],
    y: &[T],
    k: usize,
    t: &mut [T],
    c: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    bspline_interpolate_end(x, y, k, BsplineEnd::NotAKnot, t, c, work)
}

/// Computes the knots and coefficients of the interpolating spline with the end condition
/// `end`.
///
/// Not-a-knot: `n` coefficients, `n + k + 1` knots. Natural and clamped (odd `k` only):
/// `n + k - 1` coefficients, `n + 2k` knots, the first and last knot with multiplicity
/// `k + 1`, and `(k-1)/2` extra conditions at each end.
///
/// # Usage
///
/// As [`bspline_interpolate`], with the lengths above. `Clamped` needs `(k-1)/2` finite
/// values at each end. Periodic ends and even degree with natural or clamped ends are not
/// available (see `docs/expansion/b-splines-rs.md`).
///
/// # Errors
///
/// As [`bspline_interpolate`]; [`Error::InvalidInput`] (name `"end"`) for natural or clamped
/// ends with even `k`; [`Error::LengthMismatch`] (`"left"`, `"right"`) for the wrong number
/// of end values.
///
/// # Citation
/// - source: `Spline interpolation with end conditions by a banded linear system (de Boor, A Practical Guide to Splines)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::{BsplineEnd, bspline_derivative, bspline_interpolate_end};
/// use ricemath_interp::Extrapolate;
/// let x = [0.0_f64, 1.0, 2.0];
/// let y = [0.0, 1.0, 0.0];
/// let (mut t, mut c, mut work) = ([0.0; 9], [0.0; 5], [0.0; 55]);
/// bspline_interpolate_end(&x, &y, 3, BsplineEnd::Natural, &mut t, &mut c, &mut work)?;
/// let d2 = bspline_derivative(&t, &c, 3, 0.0, 2, Extrapolate::Error)?;
/// assert!(d2.abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_interpolate`]: the plain call.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_interpolate_end`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_interpolate_end<T: Float>(
    x: &[T],
    y: &[T],
    k: usize,
    end: BsplineEnd<'_, T>,
    t: &mut [T],
    c: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    if k > MAX_DEGREE {
        return Err(bad("k", "degree must be 0 to 7"));
    }
    let n = x.len();
    let plain = matches!(end, BsplineEnd::NotAKnot);
    if !plain && k % 2 == 0 {
        return Err(bad("end", "natural and clamped ends need an odd degree"));
    }
    check_grid("x", x, if plain { k + 1 } else { 2 })?;
    check_values("y", y, n)?;
    let h = if plain { 0 } else { (k - 1) / 2 };
    let n_coef = n + 2 * h;
    let n_knots = n_coef + k + 1;
    if t.len() != n_knots {
        return Err(Error::LengthMismatch {
            name: "t",
            expected: n_knots,
            got: t.len(),
        });
    }
    if c.len() != n_coef {
        return Err(Error::LengthMismatch {
            name: "c",
            expected: n_coef,
            got: c.len(),
        });
    }
    let (left, right, nat) = match end {
        BsplineEnd::Clamped { left, right } => {
            for (name, v) in [("left", left), ("right", right)] {
                if v.len() != h {
                    return Err(Error::LengthMismatch {
                        name,
                        expected: h,
                        got: v.len(),
                    });
                }
                all_finite(name, v)?;
            }
            (left, right, 0)
        }
        _ => (&[][..], &[][..], 1),
    };
    let (first, last) = (at(x, 0)?, at(x, n - 1)?);
    for (m, v) in t.iter_mut().enumerate() {
        *v = if m <= k {
            first
        } else if m >= n_coef {
            last
        } else if plain && k % 2 == 1 {
            at(x, (k + 1).div_ceil(2) + m - k - 1)?
        } else if plain {
            let j = k / 2 + m - k - 1;
            (at(x, j)? + at(x, j + 1)?) * T::HALF
        } else {
            at(x, m - k)?
        };
    }
    let ends = if plain {
        None
    } else {
        Some((left, right, nat))
    };
    interpolate_core(t, x, y, k, ends, c, work)
}

/// Computes the coefficients of the least-squares spline for given knots: the `c` that
/// minimise `sum_m (s(x_m) - y_m)^2`.
///
/// The normal equations form a banded symmetric system of width `k`; the same banded solver
/// as for interpolation solves it. Their condition number is the square of that of the
/// design matrix: for ill-conditioned data prefer a lower degree.
///
/// # Usage
///
/// `t`: knots (`n + k + 1`); `x`: `m >= n` points, increasing (ties allowed), in `[t_k, t_n]`;
/// `y`: `m` values; `k`: degree 0 to 7; `c`: `n` values (output); `work`:
/// [`bspline_work_len`]`(n, k)` values. The data must satisfy the Schoenberg-Whitney
/// conditions. With `m == n` the result is the interpolating spline.
///
/// # Errors
///
/// As [`bspline_interpolate_knots`]; [`Error::TooFewPoints`] for `m < n`;
/// [`Error::NotIncreasing`] when `x` decreases.
///
/// # Citation
/// - source: `Least-squares spline fitting by normal equations (de Boor, A Practical Guide to Splines)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::bspline::bspline_least_squares;
/// let t = [0.0_f64, 0.0, 2.0, 2.0];
/// let (mut c, mut work) = ([0.0; 2], [0.0; 16]);
/// let (x, y) = ([0.0, 1.0, 2.0], [0.0, 1.0, 2.0]);
/// bspline_least_squares(&t, &x, &y, 1, &mut c, &mut work)?;
/// assert!((c[0]).abs() < 1e-14 && (c[1] - 2.0).abs() < 1e-14);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`bspline_interpolate_knots`]: the exact fit.
///
/// # References
///
/// - Method: `docs/methods/bspline.md#bspline_least_squares`.
/// - Note: The spec cites de Boor, A Practical Guide to Splines, read none; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn bspline_least_squares<T: Float>(
    t: &[T],
    x: &[T],
    y: &[T],
    k: usize,
    c: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let n = check_knots(t, k)?;
    if x.len() < n {
        return Err(Error::TooFewPoints {
            name: "x",
            count: x.len(),
            needed: n,
        });
    }
    check_values("x", x, x.len())?;
    check_values("y", y, x.len())?;
    for (index, w) in x.windows(2).enumerate() {
        if at(w, 1)? < at(w, 0)? {
            return Err(Error::NotIncreasing {
                name: "x",
                index: index + 1,
            });
        }
    }
    if at(x, 0)? < at(t, k)? || at(x, x.len() - 1)? > at(t, n)? {
        return Err(Error::OutsideGrid);
    }
    if c.len() != n {
        return Err(Error::LengthMismatch {
            name: "c",
            expected: n,
            got: c.len(),
        });
    }
    check_work(work, n, k)?;
    schoenberg_whitney(t, x, k, n)?;
    let work = get_mut(work, ..bspline_work_len(n, k))?;
    work.fill(T::ZERO);
    let rhs0 = n * (3 * k + 1);
    for (&xm, &ym) in x.iter().zip(y.iter()) {
        let i = span(t, k, n, xm)?;
        let b = basis_local(t, k, i, xm)?;
        for p in 0..=k {
            for q in 0..=k {
                let idx = pos(i - k + p, i - k + q, k)?;
                let v = at(work, idx)? + b.g(p) * b.g(q);
                put(work, idx, v)?;
            }
            let v = at(work, rhs0 + i - k + p)? + b.g(p) * ym;
            put(work, rhs0 + i - k + p, v)?;
        }
    }
    solve_banded(work, n, k)?;
    for (j, v) in c.iter_mut().enumerate() {
        *v = at(work, rhs0 + j)?;
    }
    all_finite("c", c)
}
