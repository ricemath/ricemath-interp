//! Rational approximation of real data with the AAA method (adaptive Antoulas-Anderson).
//!
//! **Model.** The approximant is the barycentric form
//! `r(x) = (sum_j w_j f_j / (x - z_j)) / (sum_j w_j / (x - z_j))` with `m` support points
//! `z_j` taken from the samples, their values `f_j` and weights `w_j`. At a support point `r`
//! has the stored value `f_j`. `r` is a rational function of type `(m - 1, m - 1)`.
//!
//! **Fit.** [`aaa_fit`] starts with `r` equal to the mean of the data. Each step adds the
//! sample with the largest `|f_i - r(z_i)|` to the support points, forms the matrix
//! `A_ij = (f_i - f_j) / (z_i - z_j)` for the other samples `i` and the support points `j`,
//! and takes for `w` the right singular vector of the smallest singular value of `A`
//! (`|w| = 1`). It stops when the largest error at the other samples is at or below
//! `tolerance * max|f|`, or when `max_degree` support points exist (`max_degree` is at most
//! 60), or when only one sample is left over. The singular vector comes from a Householder
//! factorisation `A = Q R` and one-sided Jacobi rotations on the square triangular factor `R`
//! (the columns of `R V` become orthogonal; the column of smallest norm gives the vector).
//!
//! **Memory.** The crate allocates nothing. `out` holds `3 * max_degree` numbers (the result is
//! the first `3 * m`); `work` holds [`aaa_work_len`] numbers. The fit costs about `O(M m^3)`
//! operations for `M` samples and `m` support points at the end.
//!
//! **Result layout.** `out[..m]` are the support points, `out[m..2 m]` their values and
//! `out[2 m..3 m]` the weights. Pass `&out[..3 * m]` to [`aaa_eval`].
//!
//! **Noise.** A tolerance below the noise level of the data gives poles that mean nothing:
//! the fit then follows the noise with pairs of a pole and a nearly equal zero (false pole
//! pairs, Froissart doublets). This first version does not remove them. Use a tolerance
//! at or above the noise.
//!
//! **Left out.** `aaa_poles` (the finite eigenvalues of the pencil of the paper) is not written:
//! the crate has no eigenvalue code. Versions with uncertainties (`_u`, `_propagate`) are not
//! added: the crate has none for any function, and the weights come from a singular vector,
//! which has no useful first-order rule in the data. `_f32` versions are not needed:
//! every function is generic over `f32` and `f64`.
//!
//! The samples `z` are real and all different; the values `f` are real. Units are those of
//! the data; `z` and `f` may have different units.

use crate::error::Error;
use crate::float::Float;

/// The largest number of support points.
const MAX_DEGREE: usize = 60;
/// The largest number of Jacobi sweeps.
const MAX_SWEEPS: usize = 40;

/// The length of the `work` slice that [`aaa_fit`] needs for `n` samples and at most
/// `max_degree` support points: `n + n * D + 2 * D * D + D` with `D = max_degree`
/// (saturating).
///
/// # Usage
/// Allocate `work` with this length before [`aaa_fit`].
///
/// ```
/// use ricemath_interp::aaa::aaa_work_len;
/// assert_eq!(aaa_work_len(10, 3), 10 + 30 + 18 + 3);
/// ```
///
/// # Citation
/// - source: `Y. Nakatsukasa, O. Sete, L. N. Trefethen, The AAA algorithm for rational approximation, https://arxiv.org/abs/1612.00337 (copy: docs/sources/aaa-1612.00337.pdf)`
/// - locator: `Section 3 (Core AAA algorithm)`
/// - read: `via`
/// - via: the text that asked for this function; the source was not read
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`aaa_fit`]: the fit that uses `work`.
///
/// # References
///
/// - Method: `docs/methods/aaa.md#aaa_work_len`.
#[must_use]
pub fn aaa_work_len(n: usize, max_degree: usize) -> usize {
    n.saturating_add(n.saturating_mul(max_degree))
        .saturating_add(max_degree.saturating_mul(max_degree).saturating_mul(2))
        .saturating_add(max_degree)
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Reads `s[i]`; an index out of range reads 0 (the callers check every length first).
fn rd<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::ZERO)
}

/// Writes `s[i] = v`; an index out of range writes nothing.
fn wr<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(slot) = s.get_mut(i) {
        *slot = v;
    }
}

/// Dot product of `len` numbers of `a` from `ia` and of `b` from `ib`.
fn dot_at<T: Float>(a: &[T], ia: usize, b: &[T], ib: usize, len: usize) -> T {
    let mut s = T::ZERO;
    for t in 0..len {
        s = rd(a, ia + t).mul_add(rd(b, ib + t), s);
    }
    s
}

/// Householder factorisation of the `n x m` column-major matrix `a` (leading dimension `ld`)
/// into the `m x m` upper triangular `u` (column-major; rows beyond `n` are zero).
fn triangular<T: Float>(a: &mut [T], ld: usize, n: usize, m: usize, u: &mut [T]) {
    for k in 0..n.min(m) {
        let col = k * ld;
        let len = n - k;
        let norm = dot_at(a, col + k, a, col + k, len).sqrt();
        if norm == T::ZERO {
            continue;
        }
        let head = rd(a, col + k);
        let alpha = if head > T::ZERO { -norm } else { norm };
        wr(a, col + k, head - alpha);
        let vv = dot_at(a, col + k, a, col + k, len);
        if vv == T::ZERO {
            wr(a, col + k, alpha);
            continue;
        }
        for c in (k + 1)..m {
            let cc = c * ld;
            let s = T::TWO * dot_at(a, col + k, a, cc + k, len) / vv;
            for i in k..n {
                let vi = rd(a, col + i);
                wr(a, cc + i, rd(a, cc + i) - s * vi);
            }
        }
        wr(a, col + k, alpha);
        for i in (k + 1)..n {
            wr(a, col + i, T::ZERO);
        }
    }
    for j in 0..m {
        for i in 0..m {
            let x = if i <= j && i < n {
                rd(a, i + j * ld)
            } else {
                T::ZERO
            };
            wr(u, i + j * m, x);
        }
    }
}

/// Rotates the columns at offsets `cp` and `cq` (length `m`) of `u` and of `v` by `(c, s)`.
fn rotate<T: Float>(u: &mut [T], v: &mut [T], (cp, cq): (usize, usize), m: usize, (c, s): (T, T)) {
    for i in 0..m {
        let (a, b) = (rd(u, cp + i), rd(u, cq + i));
        wr(u, cp + i, c * a - s * b);
        wr(u, cq + i, s * a + c * b);
        let (a, b) = (rd(v, cp + i), rd(v, cq + i));
        wr(v, cp + i, c * a - s * b);
        wr(v, cq + i, s * a + c * b);
    }
}

/// One-sided Jacobi rotations on the columns of the `m x m` matrix `u`, with `v` starting at
/// the identity. Returns the index of the column of smallest norm; its column in `v` is the
/// right singular vector of the smallest singular value.
fn smallest_vector<T: Float>(u: &mut [T], v: &mut [T], m: usize) -> usize {
    for i in 0..m * m {
        wr(v, i, if i % (m + 1) == 0 { T::ONE } else { T::ZERO });
    }
    let eps = T::EPSILON;
    for _ in 0..MAX_SWEEPS {
        let mut rotated = false;
        for p in 0..m {
            for q in (p + 1)..m {
                let (cp, cq) = (p * m, q * m);
                let alpha = dot_at(u, cp, u, cp, m);
                let beta = dot_at(u, cq, u, cq, m);
                let gamma = dot_at(u, cp, u, cq, m);
                if gamma == T::ZERO || gamma.abs() <= eps * alpha.sqrt() * beta.sqrt() {
                    continue;
                }
                rotated = true;
                let zeta = (beta - alpha) / (T::TWO * gamma);
                let t0 = T::ONE / (zeta.abs() + (T::ONE + zeta * zeta).sqrt());
                let t = if zeta < T::ZERO { -t0 } else { t0 };
                let c = T::ONE / (T::ONE + t * t).sqrt();
                rotate(u, v, (cp, cq), m, (c, c * t));
            }
        }
        if !rotated {
            break;
        }
    }
    let mut best = 0;
    let mut best_norm = T::MAX;
    for j in 0..m {
        let nj = dot_at(u, j * m, u, j * m, m);
        if nj < best_norm {
            best_norm = nj;
            best = j;
        }
    }
    best
}

/// Tells whether sample `i` is one of the first `m` support indices.
fn is_support(idx: &[usize], m: usize, i: usize) -> bool {
    idx.iter().take(m).any(|&s| s == i)
}

/// The matrix `A_ij = (f_i - f_j)/(z_i - z_j)` of the other samples (column-major, leading
/// dimension `n`). Returns the number of rows.
fn build_a<T: Float>(z: &[T], f: &[T], idx: &[usize], m: usize, a: &mut [T]) -> usize {
    let n = z.len();
    let mut rows = 0;
    for i in 0..n {
        if is_support(idx, m, i) {
            continue;
        }
        for (j, &sj) in idx.iter().take(m).enumerate() {
            let x = (rd(f, i) - rd(f, sj)) / (rd(z, i) - rd(z, sj));
            wr(a, rows + j * n, x);
        }
        rows += 1;
    }
    rows
}

/// Sets `r` to the fit at every sample (the stored value at a support point) and returns the
/// largest error at the other samples.
fn update_r<T: Float>(
    (z, f): (&[T], &[T]),
    idx: &[usize],
    w: &[T],
    r: &mut [T],
) -> Result<T, Error> {
    let m = w.len();
    let mut err = T::ZERO;
    for i in 0..z.len() {
        if is_support(idx, m, i) {
            wr(r, i, rd(f, i));
            continue;
        }
        let (mut num, mut den) = (T::ZERO, T::ZERO);
        for (j, &sj) in idx.iter().take(m).enumerate() {
            let c = rd(w, j) / (rd(z, i) - rd(z, sj));
            num += c * rd(f, sj);
            den += c;
        }
        let value = num / den;
        if !value.is_finite() {
            return Err(Error::OutOfRange { name: "value" });
        }
        wr(r, i, value);
        let e = (rd(f, i) - value).abs();
        err = if e > err { e } else { err };
    }
    Ok(err)
}

/// The index of the sample with the largest `|f_i - r_i|`.
fn worst_index<T: Float>(f: &[T], r: &[T]) -> usize {
    let mut pick = 0;
    let mut worst = -T::ONE;
    for i in 0..f.len() {
        let e = (rd(f, i) - rd(r, i)).abs();
        if e > worst {
            worst = e;
            pick = i;
        }
    }
    pick
}

/// Checks every argument of `aaa_fit`.
fn check_fit<T: Float>(
    (z, f): (&[T], &[T]),
    tolerance: T,
    max_degree: usize,
    (out_len, work_len): (usize, usize),
) -> Result<(), Error> {
    let n = z.len();
    if f.len() != n {
        return Err(Error::LengthMismatch {
            name: "f",
            expected: n,
            got: f.len(),
        });
    }
    if n < 2 {
        return Err(Error::TooFewPoints {
            name: "z",
            count: n,
            needed: 2,
        });
    }
    if let Some(index) = z.iter().position(|v| !v.is_finite()) {
        return Err(Error::NotFinite { name: "z", index });
    }
    if let Some(index) = f.iter().position(|v| !v.is_finite()) {
        return Err(Error::NotFinite { name: "f", index });
    }
    if !tolerance.is_finite() || tolerance < T::ZERO {
        return Err(invalid("tolerance", "must be finite and 0 or more"));
    }
    if max_degree == 0 || max_degree > MAX_DEGREE {
        return Err(invalid("max_degree", "must be 1 to 60"));
    }
    if out_len < 3 * max_degree {
        return Err(Error::BufferTooShort {
            name: "out",
            needed: 3 * max_degree,
            got: out_len,
        });
    }
    let need = aaa_work_len(n, max_degree);
    if work_len < need {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: need,
            got: work_len,
        });
    }
    for (i, x) in z.iter().enumerate() {
        if z.iter().take(i).any(|p| p == x) {
            return Err(invalid("z", "sample points must be all different"));
        }
    }
    Ok(())
}

/// Fits a rational approximation to the samples `(z_i, f_i)` and returns the number `m` of
/// support points.
///
/// - `z`: the sample points, finite and all different, at least 2.
/// - `f`: the values, finite, same length as `z`.
/// - `tolerance`: finite, 0 or more. The fit stops when the largest error at the samples is at
///   or below `tolerance * max|f|`.
/// - `max_degree`: 1 to 60: the largest number of support points. A value of `n` or more is
///   cut to `n - 1`.
/// - `out`: at least `3 * max_degree` numbers; the result is the first `3 * m` (support points,
///   values, weights).
/// - `work`: at least [`aaa_work_len`]`(z.len(), max_degree)` numbers.
///
/// # Usage
/// Call once, then pass `&out[..3 * m]` to [`aaa_eval`].
///
/// ```
/// use ricemath_interp::aaa::{aaa_eval, aaa_fit, aaa_work_len};
/// // f(x) = 1 / (x + 2) at 20 points of [-1, 1].
/// let z: Vec<f64> = (0..20).map(|i| -1.0 + i as f64 / 9.5).collect();
/// let f: Vec<f64> = z.iter().map(|x| 1.0 / (x + 2.0)).collect();
/// let mut out = [0.0; 12];
/// let mut work = vec![0.0; aaa_work_len(20, 4)];
/// let m = aaa_fit(&z, &f, 1e-13, 4, &mut out, &mut work)?;
/// let v = aaa_eval(&out[..3 * m], 0.25)?;
/// assert!((v - 1.0 / 2.25).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
/// [`Error::LengthMismatch`] (`f` or `z` length), [`Error::TooFewPoints`] (fewer than 2
/// samples), [`Error::NotFinite`], [`Error::InvalidInput`] (equal sample points, `tolerance`
/// negative or not finite, `max_degree` 0 or above 60), [`Error::BufferTooShort`] (`out` or
/// `work`), [`Error::OutOfRange`] (a fitted value is not finite: a pole at a sample).
///
/// # Citation
/// - source: `Y. Nakatsukasa, O. Sete, L. N. Trefethen, The AAA algorithm for rational approximation, https://arxiv.org/abs/1612.00337 (copy: docs/sources/aaa-1612.00337.pdf)`
/// - locator: `Section 3 (Core AAA algorithm)`
/// - read: `via`
/// - via: the text that asked for this function; the source was not read
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`aaa_eval`]: the value of the fit.
/// - [`aaa_work_len`]: the length of `work`.
///
/// # References
///
/// - Method: `docs/methods/aaa.md#aaa_fit`.
/// - Note: The spec cites Nakatsukasa, Sete and Trefethen (arXiv 1612.00337) with read via the task text; nobody read the work, so no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn aaa_fit<T: Float>(
    z: &[T],
    f: &[T],
    tolerance: T,
    max_degree: usize,
    out: &mut [T],
    work: &mut [T],
) -> Result<usize, Error> {
    check_fit((z, f), tolerance, max_degree, (out.len(), work.len()))?;
    let n = z.len();
    let dmax = max_degree.min(n - 1);
    let (r, rest) = work.split_at_mut(n);
    let (a, rest) = rest.split_at_mut(n * max_degree);
    let (u, rest) = rest.split_at_mut(max_degree * max_degree);
    let (v, rest) = rest.split_at_mut(max_degree * max_degree);
    let (w_all, _) = rest.split_at_mut(max_degree);

    let mut fmax = T::ZERO;
    let mut mean = T::ZERO;
    for &x in f {
        fmax = if x.abs() > fmax { x.abs() } else { fmax };
        mean += x;
    }
    mean = mean / T::from_f64(f64::from(u32::try_from(n).unwrap_or(u32::MAX)));
    r.fill(mean);
    let threshold = tolerance * fmax;

    let mut idx = [0usize; MAX_DEGREE];
    let mut m = 0usize;
    loop {
        if let Some(slot) = idx.get_mut(m) {
            *slot = worst_index(f, r);
        }
        m += 1;
        let rows = build_a(z, f, &idx, m, a);
        triangular(a, n, rows, m, u);
        let best = smallest_vector(u, v, m);
        let (w, _) = w_all.split_at_mut(m);
        for (j, slot) in w.iter_mut().enumerate() {
            *slot = rd(v, best * m + j);
        }
        let err = update_r((z, f), &idx, w, r)?;
        if err <= threshold || m >= dmax {
            break;
        }
    }
    for (j, &sj) in idx.iter().take(m).enumerate() {
        wr(out, j, rd(z, sj));
        wr(out, m + j, rd(f, sj));
        wr(out, 2 * m + j, rd(w_all, j));
    }
    Ok(m)
}

/// Evaluates the barycentric form at `x`. `out` is the result of [`aaa_fit`] cut to `3 * m`
/// numbers: the support points, the values, the weights. At a support point the stored value
/// is returned.
///
/// # Usage
/// Cut `out` of [`aaa_fit`] to `3 * m` numbers.
///
/// ```
/// use ricemath_interp::aaa::aaa_eval;
/// // One support point (z = 1, f = 5, w = 1): the constant 5.
/// assert_eq!(aaa_eval(&[1.0_f64, 5.0, 1.0], 3.0)?, 5.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
/// [`Error::InvalidInput`] when `out` is empty or its length is not a multiple of 3, or `x` is
/// not finite; [`Error::OutOfRange`] when the value is not finite (`x` is at a pole).
///
/// # Citation
/// - source: `Y. Nakatsukasa, O. Sete, L. N. Trefethen, The AAA algorithm for rational approximation, https://arxiv.org/abs/1612.00337 (copy: docs/sources/aaa-1612.00337.pdf)`
/// - locator: `Section 3 (Core AAA algorithm)`
/// - read: `via`
/// - via: the text that asked for this function; the source was not read
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`aaa_fit`]: makes `out`.
///
/// # References
///
/// - Method: `docs/methods/aaa.md#aaa_eval`.
/// - Note: The spec cites Nakatsukasa, Sete and Trefethen (arXiv 1612.00337) with read via the task text; nobody read the work, so no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn aaa_eval<T: Float>(out: &[T], x: T) -> Result<T, Error> {
    if out.is_empty() || out.len() % 3 != 0 {
        return Err(invalid("out", "length must be 3 * m with m at least 1"));
    }
    if !x.is_finite() {
        return Err(Error::NotFinite {
            name: "x",
            index: 0,
        });
    }
    let m = out.len() / 3;
    let (zs, rest) = out.split_at(m);
    let (fs, ws) = rest.split_at(m);
    let (mut num, mut den) = (T::ZERO, T::ZERO);
    for j in 0..m {
        let zj = rd(zs, j);
        if x == zj {
            return Ok(rd(fs, j));
        }
        let c = rd(ws, j) / (x - zj);
        num += c * rd(fs, j);
        den += c;
    }
    let value = num / den;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::OutOfRange { name: "value" })
    }
}
